use shared::{
    chunk::{Chunk, ChunkLookup},
    block::BlockType,
    grid::{world_to_chunk_local, ChunkPos},
};
use std::collections::HashMap;
use std::sync::Arc;
use glam::IVec3;

/// The client's replica of server-sent chunks
pub struct WorldReplica {
    chunks: HashMap<ChunkPos, Arc<Chunk>>,
}

impl WorldReplica {
    pub fn new() -> WorldReplica {
        Self { chunks: HashMap::new() }
    }
    pub fn load_chunk(&mut self, position: ChunkPos, chunk: Arc<Chunk>) {
        self.chunks.insert(position, chunk);
    }
    pub fn unload_chunks(&mut self, positions: &[ChunkPos]) {
        for position in positions {
            self.chunks.remove(position);
        }
    }
    pub fn set_block_at(&mut self, position: IVec3, block_type: BlockType) -> Option<ChunkPos> {
        let (chunk_pos, local_x, local_y, local_z) = world_to_chunk_local(position.as_dvec3());
        if let Some(chunk) = self.chunks.get_mut(&chunk_pos) {
            Arc::make_mut(chunk).set_block_at(local_x, local_y, local_z, block_type);
            return Some(chunk_pos);
        }
        None
    }
}

impl Default for WorldReplica {
    fn default() -> Self {
        Self::new()
    }
}

impl ChunkLookup for WorldReplica {
    fn get_chunk_at(&self, position: &ChunkPos) -> Option<&Chunk> {
        self.chunks.get(position).map(Arc::as_ref)
    }
}
