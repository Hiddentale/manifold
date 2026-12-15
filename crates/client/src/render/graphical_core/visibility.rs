//! What could ever be visible for the player
use crate::render::graphical_core::voxel_pool::VoxelPool;
use crate::session::{chunk_changes::ClientChunkChanges, world_replica::WorldReplica};
use shared::{
    chunk::{Chunk, ChunkLookup},
    grid::{ChunkPos, FACE_NEIGHBOR_OFFSETS},
};
use std::collections::HashSet;

pub(crate) struct VoxelPoolChanges {
    pub(crate) upload: Vec<(ChunkPos, Chunk)>,
    pub(crate) remove: HashSet<ChunkPos>,
}

pub(crate) unsafe fn compute_and_apply_pool_changes(voxel_pool: &mut VoxelPool, world: &WorldReplica, chunk_changes: &ClientChunkChanges) {
    let changes = compute_pool_changes(world, chunk_changes, |chunk_pos| voxel_pool.has_chunk(chunk_pos));
    for chunk_pos in changes.remove {
        unsafe {
            voxel_pool.remove_chunk(&chunk_pos);
        }
    }
    for &chunk_pos in chunk_changes.loaded_chunks.iter() {
        invalidate_neighbor_boundaries(voxel_pool, chunk_pos, world);
    }
    for &chunk_pos in chunk_changes.unloaded_chunks.iter() {
        invalidate_neighbor_boundaries(voxel_pool, chunk_pos, world);
    }
    for (chunk_pos, chunk) in changes.upload {
        unsafe {
            voxel_pool.upload_chunk(chunk_pos, &chunk, world);
        }
    }
}

/// Updates boundary data for a chunk's neighbors
unsafe fn invalidate_neighbor_boundaries(voxel_pool: &mut VoxelPool, chunk_pos: ChunkPos, world: &WorldReplica) {
    for neighbor_pos in FACE_NEIGHBOR_OFFSETS.map(|offset| offset + chunk_pos).into_iter() {
        voxel_pool.refresh_edge_layers(neighbor_pos, world);
    }
}

fn compute_pool_changes(
    world: &impl ChunkLookup,
    chunk_changes: &ClientChunkChanges,
    contains_chunk: impl Fn(&ChunkPos) -> bool,
) -> VoxelPoolChanges {
    let mut changes = VoxelPoolChanges {
        upload: Vec::new(),
        remove: HashSet::new(),
    };
    let affected_chunks = compute_relevant_chunks(chunk_changes);
    for chunk_pos in affected_chunks {
        let chunk_exists = contains_chunk(&chunk_pos);
        match get_if_drawable(world, chunk_pos) {
            Some(chunk) => {
                if !chunk_exists || chunk_changes.loaded_chunks.contains(&chunk_pos) {
                    changes.upload.push((chunk_pos, chunk.clone()));
                }
            }
            None => {
                if chunk_exists {
                    changes.remove.insert(chunk_pos);
                }
            }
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

fn get_if_drawable(world: &impl ChunkLookup, chunk_pos: ChunkPos) -> Option<&Chunk> {
    match world.get_chunk_at(&chunk_pos) {
        Some(chunk) => {
            if chunk.contains_only_air() || neighbors_all_fully_opaque(world, chunk_pos) {
                None
            } else {
                Some(chunk)
            }
        }
        None => None,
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

    const CENTER_CHUNK_POS: ChunkPos = ChunkPos::new(5, -3, 7);

    fn chunk_with_one_air_block() -> Chunk {
        let mut chunk = Chunk::new(BlockType::Stone);
        chunk.set_block_at(CHUNK_SIZE - 1, CHUNK_SIZE - 1, CHUNK_SIZE - 1, BlockType::Air);
        chunk
    }

    fn world_with_center_chunk_that_is_not_all_air() -> WorldReplica {
        let mut world = world_with_opaque_neighbors();
        let mut chunk = Chunk::new(BlockType::Air);
        chunk.set_block_at(0, 0, 0, BlockType::Stone);
        let center_chunk = Arc::new(chunk);
        world.load_chunk(CENTER_CHUNK_POS, center_chunk);
        world
    }

    fn world_with_opaque_neighbors() -> WorldReplica {
        let mut world = WorldReplica::new();
        world.load_chunk(CENTER_CHUNK_POS, Arc::new(Chunk::new(BlockType::Air)));
        for offset in FACE_NEIGHBOR_OFFSETS {
            world.load_chunk(CENTER_CHUNK_POS + offset, Arc::new(Chunk::new(BlockType::Stone)));
        }
        world
    }

    #[test]
    fn already_pooled_chunk_is_loaded_again() {
        let world = world_with_opaque_neighbors();
        let chunk_pos = CENTER_CHUNK_POS + FACE_NEIGHBOR_OFFSETS[0];
        let chunk_changes = ClientChunkChanges {
            loaded_chunks: vec![chunk_pos],
            unloaded_chunks: Vec::new(),
        };
        let changes = compute_pool_changes(&world, &chunk_changes, |_| true);
        assert!(changes.upload.iter().any(|(pos, _)| *pos == chunk_pos))
    }

    #[test]
    fn already_pooled_chunk_is_removed_when_buried() {
        let world = world_with_center_chunk_that_is_not_all_air();
        let incoming_chunk_pos = CENTER_CHUNK_POS + FACE_NEIGHBOR_OFFSETS[0];

        let chunk_changes = ClientChunkChanges {
            loaded_chunks: vec![incoming_chunk_pos],
            unloaded_chunks: Vec::new(),
        };

        let changes = compute_pool_changes(&world, &chunk_changes, |_| true);
        assert!(changes.remove.contains(&CENTER_CHUNK_POS))
    }

    #[test]
    fn buried_neighbor_is_uploaded_when_exposed() {
        let mut world = world_with_center_chunk_that_is_not_all_air();
        let outgoing_chunk_pos = CENTER_CHUNK_POS + FACE_NEIGHBOR_OFFSETS[0];
        world.unload_chunks(&[outgoing_chunk_pos]);

        let chunk_changes = ClientChunkChanges {
            loaded_chunks: Vec::new(),
            unloaded_chunks: vec![outgoing_chunk_pos],
        };

        let changes = compute_pool_changes(&world, &chunk_changes, |_| false);
        assert!(changes.upload.iter().any(|(pos, _)| *pos == CENTER_CHUNK_POS))
    }

    #[test]
    fn all_air_chunk_is_not_uploaded() {
        let mut world = WorldReplica::new();
        let incoming_chunk_pos = CENTER_CHUNK_POS + FACE_NEIGHBOR_OFFSETS[0];
        world.load_chunk(incoming_chunk_pos, Arc::new(Chunk::new(BlockType::Air)));

        let chunk_changes = ClientChunkChanges {
            loaded_chunks: vec![incoming_chunk_pos],
            unloaded_chunks: Vec::new(),
        };
        let changes = compute_pool_changes(&world, &chunk_changes, |_| false);
        assert!(changes.upload.is_empty())
    }

    #[test]
    fn missing_chunk_is_not_opaque() {
        let world = WorldReplica::new();
        assert!(!is_chunk_opaque(&world, CENTER_CHUNK_POS))
    }

    #[test]
    fn chunk_with_air_is_not_opaque() {
        let mut world = WorldReplica::new();
        let chunk = chunk_with_one_air_block();
        world.load_chunk(CENTER_CHUNK_POS, Arc::new(chunk));
        assert!(!is_chunk_opaque(&world, CENTER_CHUNK_POS))
    }

    #[test]
    fn fully_solid_is_opaque() {
        let mut world = WorldReplica::new();
        world.load_chunk(CENTER_CHUNK_POS, Arc::new(Chunk::new(BlockType::Stone)));
        assert!(is_chunk_opaque(&world, CENTER_CHUNK_POS))
    }

    #[test]
    fn all_six_neighbors_opaque_returns_true() {
        let world = world_with_opaque_neighbors();
        assert!(neighbors_all_fully_opaque(&world, CENTER_CHUNK_POS))
    }

    #[test]
    fn one_neighbor_missing_returns_false() {
        for offset in FACE_NEIGHBOR_OFFSETS {
            let mut world = world_with_opaque_neighbors();
            world.unload_chunks(&[CENTER_CHUNK_POS + offset]);
            assert!(!neighbors_all_fully_opaque(&world, CENTER_CHUNK_POS), "offset {:?}", offset)
        }
    }

    #[test]
    fn one_neighbor_mixed_returns_false() {
        let chunk = chunk_with_one_air_block();
        let mut world = world_with_opaque_neighbors();
        world.load_chunk(CENTER_CHUNK_POS + FACE_NEIGHBOR_OFFSETS[0], Arc::new(chunk));
        assert!(!neighbors_all_fully_opaque(&world, CENTER_CHUNK_POS))
    }
}
