use super::player::LocalPlayer;
use super::world_replica::WorldReplica;
use crate::session::chunk_changes::ClientChunkChanges;
use glam::Vec3;
use shared::grid::world_to_chunk_local;
use shared::block::BlockType;
use shared::protocol::{ClientIntent, ServerEvent};
use shared::raycast::find_first_solid_block;
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
const MAX_EVENTS_PER_FRAME: u32 = 10000;
const MIN_SENT_MOVE: f32 = 2e-4;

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
    chunk_changes: ClientChunkChanges,
    last_sent_position: Option<Vec3>,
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
            chunk_changes: ClientChunkChanges::default(),
            last_sent_position: None,
        }
    }

    pub fn send_position_if_moved(&mut self) {
        let position = self.local_player.body.world_position();
        if self
            .last_sent_position
            .is_some_and(|last_sent| last_sent.distance_squared(position) < MIN_SENT_MOVE * MIN_SENT_MOVE)
        {
            return;
        }
        let _ = self // If server is gone, we'll already error out of it on the next frame
            .networking_handle
            .outgoing
            .send(ClientIntent::MovePlayer { position });
        self.last_sent_position = Some(position);
    }

    pub fn place_targeted_block(&mut self, block_type: BlockType, progress_from_previous_to_current_tick: f32) {
        let camera_position = self.local_player.camera_position(progress_from_previous_to_current_tick);
        let look_direction = self.local_player.body.forward;
        let reach = self.local_player.body.reach;
        let world = &mut self.world_replica;
        if let Some((block_position, face)) = find_first_solid_block(camera_position, look_direction, reach, world) {
            let player_coordinates = world_to_chunk_local(self.local_player.body.world_position().as_dvec3());
            if world
            let position = block_position + face.convert_to_offset();
            let Some(chunk_pos) = world.set_block_at(position, block_type) else {
                return;
            };
            let _ = self // If server is gone, we'll already error out of it on the next frame
                .networking_handle
                .outgoing
                .send(ClientIntent::PlaceBlock { position, block_type });
            self.chunk_changes.loaded_chunks.push(chunk_pos);
        }
    }

    pub fn process_events(&mut self) -> Result<ClientChunkChanges, ConnectionLost> {
        for _ in 0..MAX_EVENTS_PER_FRAME {
            match self.networking_handle.incoming.try_recv() {
                Ok(ServerEvent::ChunkLoaded { position, chunk }) => {
                    self.chunk_changes.loaded_chunks.push(position);
                    self.world_replica.load_chunk(position, chunk);
                }
                Ok(ServerEvent::ChunksUnloaded { positions }) => {
                    self.world_replica.unload_chunks(&positions);
                    self.chunk_changes.unloaded_chunks.extend(positions);
                }
                Ok(ServerEvent::MovePlayer { position }) => {
                    self.local_player.teleport_to(position);
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Err(ConnectionLost),
            }
        }
        Ok(std::mem::take(&mut self.chunk_changes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    const WALK_STEP: f32 = 0.07;

    fn create_session() -> (Session, Receiver<ClientIntent>) {
        let (intent_sender, intent_receiver) = channel::<ClientIntent>();
        let (_event_sender, event_receiver) = channel::<ServerEvent>();
        (Session::new(intent_sender, event_receiver), intent_receiver)
    }

    #[test]
    fn standing_still_sends_position_only_once() {
        let (mut session, intents) = create_session();
        session.send_position_if_moved();
        session.send_position_if_moved();
        assert_eq!(intents.try_iter().count(), 1);
    }

    #[test]
    fn moving_sends_the_new_position() {
        let (mut session, intents) = create_session();
        session.send_position_if_moved();
        session.local_player.body.x += WALK_STEP;
        session.send_position_if_moved();
        assert_eq!(intents.try_iter().count(), 2);
    }
}
