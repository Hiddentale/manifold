//! What could ever be visible for the player
use crate::session::chunk_changes::ClientChunkChanges;
use shared::chunk::ChunkLookup;
use shared::grid::{ChunkPos, FACE_NEIGHBOR_OFFSETS};
use std::collections::{HashMap, HashSet};

pub(crate) struct VoxelPoolChanges {
    pub(crate) upload: HashSet<ChunkPos>,
    pub(crate) remove: HashSet<ChunkPos>,
}

pub(crate) fn compute_pool_changes(
    world: &impl ChunkLookup,
    chunk_changes: &ClientChunkChanges,
    pool_chunks: &HashMap<ChunkPos, u32>,
) -> VoxelPoolChanges {
    let mut changes = VoxelPoolChanges {
        upload: HashSet::new(),
        remove: HashSet::new(),
    };
    let affected_chunks = compute_relevant_chunks(chunk_changes);
    for chunk_pos in affected_chunks {
        let drawable = is_drawable(world, chunk_pos);
        let chunk_exists = pool_chunks.contains_key(&chunk_pos);

        if !chunk_exists && drawable {
            changes.upload.insert(chunk_pos);
        }
        if chunk_exists && !drawable {
            changes.remove.insert(chunk_pos);
        }
    }
    changes
}

fn compute_relevant_chunks(chunk_changes: &ClientChunkChanges) -> HashSet<ChunkPos> {
    let mut affected_chunks = HashSet::new();
    affected_chunks.extend(chunk_changes.loaded_chunks.iter().copied());
    affected_chunks.extend(chunk_changes.unloaded_chunks.iter().copied());
    let mut neighbor_chunks = Vec::new();
    for chunk_pos in &affected_chunks {
        let neighbors = FACE_NEIGHBOR_OFFSETS.into_iter().map(|offset| offset + *chunk_pos);
        neighbor_chunks.extend(neighbors);
    }
    affected_chunks.extend(neighbor_chunks);
    affected_chunks
}

fn is_drawable(world: &impl ChunkLookup, chunk_pos: ChunkPos) -> bool {
    match world.get_chunk_at(&chunk_pos) {
        Some(chunk) => {
            if chunk.contains_only_air() || neighbors_all_fully_opaque(world, chunk_pos) {
                false
            } else {
                true
            }
        }
        None => false,
    }
}

fn neighbors_all_fully_opaque(world: &impl ChunkLookup, chunk_pos: ChunkPos) -> bool {
    FACE_NEIGHBOR_OFFSETS
        .into_iter()
        .map(|offset| offset + chunk_pos)
        .all(|position| is_chunk_opaque(world, position))
}

fn is_chunk_opaque(world: &impl ChunkLookup, chunk_pos: ChunkPos) -> bool {
    // Neighbors can arrive in any order, so if we assume missing means solid we could leave permanent holes,
    // hence missing chunks are treated as not opaque
    // Liquids are currently seen as solid
    world.get_chunk_at(&chunk_pos).is_some_and(|chunk| chunk.contains_no_air())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::world_replica::WorldReplica;
    use shared::block::BlockType;
    use shared::chunk::{Chunk, CHUNK_SIZE};
    use std::sync::Arc;

    const CENTER_CHUNK: ChunkPos = ChunkPos { x: 5, y: -3, z: 7 };

    fn chunk_with_one_air_block() -> Chunk {
        let mut chunk = Chunk::new(BlockType::Stone);
        chunk.set_block_at(CHUNK_SIZE - 1, CHUNK_SIZE - 1, CHUNK_SIZE - 1, BlockType::Air);
        chunk
    }

    fn world_with_opaque_neighbors() -> WorldReplica {
        let mut world = WorldReplica::new();
        world.load_chunk(CENTER_CHUNK, Arc::new(Chunk::new(BlockType::Air)));
        for offset in FACE_NEIGHBOR_OFFSETS {
            world.load_chunk(CENTER_CHUNK + offset, Arc::new(Chunk::new(BlockType::Stone)));
        }
        world
    }

    #[test]
    fn missing_chunk_is_not_opaque() {
        let world = WorldReplica::new();
        assert!(!is_chunk_opaque(&world, CENTER_CHUNK))
    }

    #[test]
    fn chunk_with_air_is_not_opaque() {
        let mut world = WorldReplica::new();
        let chunk = chunk_with_one_air_block();
        world.load_chunk(CENTER_CHUNK, Arc::new(chunk));
        assert!(!is_chunk_opaque(&world, CENTER_CHUNK))
    }

    #[test]
    fn fully_solid_is_opaque() {
        let mut world = WorldReplica::new();
        world.load_chunk(CENTER_CHUNK, Arc::new(Chunk::new(BlockType::Stone)));
        assert!(is_chunk_opaque(&world, CENTER_CHUNK))
    }

    #[test]
    fn all_six_neighbors_opaque_returns_true() {
        let world = world_with_opaque_neighbors();
        assert!(neighbors_all_fully_opaque(&world, CENTER_CHUNK))
    }

    #[test]
    fn one_neighbor_missing_returns_false() {
        for offset in FACE_NEIGHBOR_OFFSETS {
            let mut world = world_with_opaque_neighbors();
            world.unload_chunks(&[CENTER_CHUNK + offset]);
            assert!(!neighbors_all_fully_opaque(&world, CENTER_CHUNK), "offset {:?}", offset)
        }
    }

    #[test]
    fn one_neighbor_mixed_returns_false() {
        let chunk = chunk_with_one_air_block();
        let mut world = world_with_opaque_neighbors();
        world.load_chunk(CENTER_CHUNK + FACE_NEIGHBOR_OFFSETS[0], Arc::new(chunk));
        assert!(!neighbors_all_fully_opaque(&world, CENTER_CHUNK))
    }
}
