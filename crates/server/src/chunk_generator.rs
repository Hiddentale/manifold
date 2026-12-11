use super::terrain::generate_chunk;
use super::terrain::WorldNoises;
use crossbeam_channel::{Receiver, Sender};
use shared::chunk::Chunk;
use shared::grid::ChunkPos;
use std::collections::HashSet;
use std::thread;

const WORKER_COUNT: usize = 4;

pub struct GeneratedChunk {
    pub chunk_pos: ChunkPos,
    pub chunk: Chunk,
}

/// Manages background threads that generate chunks.
/// Main thread sends requests, workers generate, main thread receives results.
pub struct ChunkGenerator {
    request_sender: Sender<ChunkPos>,
    result_receiver: Receiver<GeneratedChunk>,
    pending: HashSet<ChunkPos>,
    _workers: Vec<thread::JoinHandle<()>>,
}

impl ChunkGenerator {
    pub fn new(seed: u32) -> Self {
        let (request_sender, request_receiver) = crossbeam_channel::unbounded::<ChunkPos>();
        let (result_sender, result_receiver) = crossbeam_channel::unbounded::<GeneratedChunk>();

        let mut workers = Vec::with_capacity(WORKER_COUNT);
        for _ in 0..WORKER_COUNT {
            let request = request_receiver.clone();
            let result = result_sender.clone();
            let noises = WorldNoises::new(seed);
            workers.push(thread::spawn(move || {
                while let Ok(chunk_pos) = request.recv() {
                    let chunk = generate_chunk(chunk_pos, &noises);
                    if result.send(GeneratedChunk { chunk_pos, chunk }).is_err() {
                        break;
                    }
                }
            }));
        }

        Self {
            request_sender,
            result_receiver,
            pending: HashSet::new(),
            _workers: workers,
        }
    }

    /// Requests generation of a chunk if not already pending.
    pub fn request(&mut self, chunk_pos: &ChunkPos) {
        if self.pending.insert(*chunk_pos) {
            let _ = self.request_sender.send(*chunk_pos);
        }
    }

    /// Drains all completed chunks (non-blocking). Returns them for the caller to insert.
    pub fn receive(&mut self) -> Vec<GeneratedChunk> {
        let mut results = Vec::new();
        while let Ok(generated_chunk) = self.result_receiver.try_recv() {
            self.pending.remove(&ChunkPos {
                x: generated_chunk.chunk_pos.x,
                y: generated_chunk.chunk_pos.y,
                z: generated_chunk.chunk_pos.z,
            });
            results.push(generated_chunk);
        }
        results
    }

    /// Returns true if a chunk is currently queued or being generated.
    pub fn is_pending(&self, chunk_pos: ChunkPos) -> bool {
        self.pending.contains(&chunk_pos)
    }
}

impl Drop for ChunkGenerator {
    fn drop(&mut self) {
        let (dummy_sender, _) = crossbeam_channel::unbounded();
        let sender = std::mem::replace(&mut self.request_sender, dummy_sender);
        drop(sender);

        for worker in self._workers.drain(..) {
            if let Err(panic) = worker.join() {
                log::error!("Chunk generator worker panicked: {panic:?}");
            }
        }
    }
}
