use shared::{
    chunk::{Chunk, ChunkLookup},
    grid::{world_to_chunk_local, ChunkPos},
};
use std::collections::HashMap;
use std::sync::Arc;
use glam::DVec3;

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
    pub fn set_block_at(&mut self, position: DVec3) {
        let (chunk_pos, _, _, _) = world_to_chunk_local(position);
        if let Some(chunk) = self.get_chunk_at(&chunk_pos) {
            let mut_chunk = Arc::make_mut(&mut chunk);
        }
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
