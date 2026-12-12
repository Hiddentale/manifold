use super::chunk_changes::ClientChunkChanges;
use shared::protocol::ServerEvent;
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
    pub fn apply(&mut self, event: ServerEvent, chunk_changes: &mut ClientChunkChanges) {
        match event {
            ServerEvent::ChunkLoaded { chunk_pos, chunk } => {
                self.chunks.insert(chunk_pos, chunk);
                chunk_changes.loaded_chunks.push(chunk_pos);
            }
            ServerEvent::ChunksUnloaded { chunks_positions } => {
                for chunk in chunks_positions {
                    self.chunks.remove(&chunk);
                    chunk_changes.unloaded_chunks.push(chunk);
                }
            }
        }
    }
}

impl ChunkLookup for WorldReplica {
    fn get_chunk_at(&self, position: &ChunkPos) -> Option<&Chunk> {
        self.chunks.get(&position).map(Arc::as_ref)
    }
}
