use shared::chunk::ChunkLookup;
use shared::grid::{ChunkPos, FACE_NEIGHBOR_OFFSETS};

pub(crate) fn neighbors_all_fully_opaque(world: &impl ChunkLookup, chunk_pos: ChunkPos) -> bool {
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

    const OFFSETS: [ChunkPos; 6] = [
        ChunkPos { x: 1, y: 0, z: 0 },
        ChunkPos { x: -1, y: 0, z: 0 },
        ChunkPos { x: 0, y: 1, z: 0 },
        ChunkPos { x: 0, y: -1, z: 0 },
        ChunkPos { x: 0, y: 0, z: 1 },
        ChunkPos { x: 0, y: 0, z: -1 },
    ];

    fn chunk_with_one_air_block() -> Chunk {
        let mut chunk = Chunk::new(BlockType::Stone);
        chunk.set_block_at(CHUNK_SIZE - 1, CHUNK_SIZE - 1, CHUNK_SIZE - 1, BlockType::Air);
        chunk
    }

    fn world_with_opaque_neighbors() -> WorldReplica {
        let mut world = WorldReplica::new();
        world.load_chunk(CENTER_CHUNK, Arc::new(Chunk::new(BlockType::Air)));
        for offset in OFFSETS {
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
        for offset in OFFSETS {
            let mut world = world_with_opaque_neighbors();
            world.unload_chunks(&[CENTER_CHUNK + offset]);
            assert!(!neighbors_all_fully_opaque(&world, CENTER_CHUNK), "offset {:?}", offset)
        }
    }

    #[test]
    fn one_neighbor_mixed_returns_false() {
        let chunk = chunk_with_one_air_block();
        let mut world = world_with_opaque_neighbors();
        world.load_chunk(CENTER_CHUNK + OFFSETS[0], Arc::new(chunk));
        assert!(!neighbors_all_fully_opaque(&world, CENTER_CHUNK))
    }
}
