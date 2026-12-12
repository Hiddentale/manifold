use super::{chunk::Chunk, grid::ChunkPos};
use glam::Vec3;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;

pub enum ClientIntent {
    MovePlayer { position: Vec3 },
    BreakBlock { position: Vec3 },
    PlaceBlock { position: Vec3 },
    Shutdown,
}

pub enum ServerEvent {
    ChunkLoaded { position: ChunkPos, chunk: Arc<Chunk> },
    ChunksUnloaded { positions: Vec<ChunkPos> },
    MovePlayer { position: Vec3 },
}

pub struct ServerConnection {
    pub intent_sender: Sender<ClientIntent>,
    pub event_receiver: Receiver<ServerEvent>,
}

pub struct JoinRequest {
    pub temporary_sender: Sender<JoinReply>,
}

pub enum JoinReply {
    Accepted { server_connection: ServerConnection },
    Denied,
}
