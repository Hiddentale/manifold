use shared::{
    chunk::{Chunk, ChunkLookup},
    grid::ChunkPos,
};
use std::collections::HashMap;
use std::sync::Arc;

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
