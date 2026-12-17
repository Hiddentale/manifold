use super::player::LocalPlayer;
use super::world_replica::WorldReplica;
use crate::session::chunk_changes::ClientChunkChanges;
use shared::protocol::{ClientIntent, ServerEvent};
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
const MAX_EVENTS_PER_FRAME: u32 = 10000;

pub struct NetworkingHandle {
    pub outgoing: Sender<ClientIntent>,
    pub incoming: Receiver<ServerEvent>,
}

#[derive(Debug)]
pub struct ConnectionLost;

pub struct Session {
    pub local_player: LocalPlayer,
    pub physics_accumulator: f32,
    pub world_replica: WorldReplica,
    pub networking_handle: NetworkingHandle,
}

impl Session {
    pub fn new(sender: Sender<ClientIntent>, receiver: Receiver<ServerEvent>) -> Self {
        Session {
            local_player: LocalPlayer::new(),
            physics_accumulator: 0.0,
            world_replica: WorldReplica::new(),
            networking_handle: NetworkingHandle {
                outgoing: sender,
                incoming: receiver,
            },
        }
    }
    pub fn process_events(&mut self) -> Result<ClientChunkChanges, ConnectionLost> {
        let mut chunk_changes = ClientChunkChanges {
            loaded_chunks: Vec::new(),
            unloaded_chunks: Vec::new(),
        };
        for _ in 0..MAX_EVENTS_PER_FRAME {
            match self.networking_handle.incoming.try_recv() {
                Ok(ServerEvent::ChunkLoaded { position, chunk }) => {
                    chunk_changes.loaded_chunks.push(position);
                    self.world_replica.load_chunk(position, chunk);
                }
                Ok(ServerEvent::ChunksUnloaded { positions }) => {
                    self.world_replica.unload_chunks(&positions);
                    chunk_changes.unloaded_chunks.extend(positions);
                }
                Ok(ServerEvent::MovePlayer { position }) => {
                    self.local_player.body.x = position.x;
                    self.local_player.body.y = position.y;
                    self.local_player.body.z = position.z;
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Err(ConnectionLost),
            }
        }
        Ok(chunk_changes)
    }
}
