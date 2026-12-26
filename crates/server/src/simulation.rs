use super::world::calculate_render_area;
use super::world::World;
use glam::DVec3;
use shared::grid::ChunkPos;
use shared::player_collision::Body;
use shared::protocol::{ClientIntent, JoinReply, JoinRequest, ServerConnection, ServerEvent};
use shared::TICK_RATE;
use std::collections::HashSet;
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::thread::{Builder, JoinHandle};
use std::time::{Duration, Instant};

const MAX_PLAYERS: usize = 64;
const NANOSECONDS_PER_SECOND: u64 = 1_000_000_000;
const MAX_JOINS_PER_TICK: u32 = 100;
const MAX_INTENTS_PER_TICK: u32 = 100;

struct Simulation {
    current_world: World,
    players: Vec<PlayerInfo>,
    tick_count: u64,
}

pub struct PlayerInfo {
    pub connection: ClientConnection,
    pub body: Body,
    pub streamed_chunks: HashSet<ChunkPos>,
    pub render_area: HashSet<ChunkPos>,
}

pub struct ClientConnection {
    pub event_sender: Sender<ServerEvent>,
    pub intent_receiver: Receiver<ClientIntent>,
}

pub struct ServerHandle {
    pub join_handle: JoinHandle<()>,
    pub join_requester: Sender<JoinRequest>,
}

#[must_use]
enum TickOutcome {
    Continue,
    Shutdown,
    Disconnected,
}

pub fn start_server(seed: u32) -> anyhow::Result<ServerHandle> {
    let mut simulation = Simulation {
        current_world: World::new(seed),
        players: Vec::new(),
        tick_count: 0,
    };

    let (join_requester, join_receiver) = channel::<JoinRequest>();
    let thread_builder = Builder::new().name("server".into());
    let join_handle = thread_builder.spawn(move || loop_server(join_receiver, &mut simulation))?;

    Ok(ServerHandle { join_handle, join_requester })
}

fn loop_server(join_receiver: Receiver<JoinRequest>, simulation: &mut Simulation) {
    let start = Instant::now();
    'server: loop {
        if matches!(process_joins(&join_receiver, &mut simulation.players), TickOutcome::Disconnected) {
            break;
        }
        let mut disconnected = Vec::new();
        for (index, player_info) in simulation.players.iter_mut().enumerate() {
            match process_intents(player_info) {
                TickOutcome::Continue => (),
                TickOutcome::Disconnected => disconnected.push(index),
                TickOutcome::Shutdown => break 'server, // Anyone can shut down server atm, instead of just host
            }
        }
        disconnect_players(disconnected, simulation);
        let render_area = recalculate_total_render_area(simulation);
        simulation.current_world.update(&render_area);
        send_server_chunk_events(simulation);
        sleep_loop(start, simulation);
    }
}

fn send_server_chunk_events(simulation: &mut Simulation) {
    for player_info in simulation.players.iter_mut() {
        let unloaded_chunks: Vec<ChunkPos> = player_info.streamed_chunks.difference(&player_info.render_area).copied().collect();
        if !unloaded_chunks.is_empty()
            && player_info
                .connection
                .event_sender
                .send(ServerEvent::ChunksUnloaded {
                    positions: unloaded_chunks.clone(),
                })
                .is_ok()
        {
            for chunk_pos in unloaded_chunks {
                player_info.streamed_chunks.remove(&chunk_pos);
            }
        };
        let loaded_chunks = player_info.render_area.difference(&player_info.streamed_chunks);
        let mut chunks_sent_this_tick: Vec<ChunkPos> = Vec::new();
        for chunk_pos in loaded_chunks {
            if let Some(chunk) = simulation.current_world.get_chunk_at(chunk_pos) {
                if player_info
                    .connection
                    .event_sender
                    .send(ServerEvent::ChunkLoaded { position: *chunk_pos, chunk })
                    .is_ok()
                {
                    chunks_sent_this_tick.push(*chunk_pos);
                }
            };
        }
        player_info.streamed_chunks.extend(chunks_sent_this_tick.iter());
    }
}

fn recalculate_total_render_area(simulation: &mut Simulation) -> HashSet<ChunkPos> {
    let mut render_area: HashSet<ChunkPos> = HashSet::new();
    for player_info in simulation.players.iter_mut() {
        let player_position = DVec3::new(player_info.body.x as f64, player_info.body.y as f64, player_info.body.z as f64);
        let player_render_area: HashSet<ChunkPos> = calculate_render_area(player_position);
        render_area.extend(&player_render_area);
        player_info.render_area = player_render_area;
    }
    render_area
}

fn disconnect_players(disconnected: Vec<usize>, simulation: &mut Simulation) {
    for index in disconnected.into_iter().rev() {
        simulation.players.remove(index);
    }
}

fn sleep_loop(start: Instant, simulation: &mut Simulation) {
    // What if the server stalls?
    let next_tick = start + compute_tick_offset(simulation.tick_count + 1);
    let time_left = next_tick.saturating_duration_since(Instant::now());
    std::thread::sleep(time_left);
    simulation.tick_count += 1;
}

fn compute_tick_offset(tick: u64) -> Duration {
    let whole_seconds = tick / TICK_RATE;
    let remaining_ticks = tick % TICK_RATE;
    let nanoseconds = remaining_ticks * NANOSECONDS_PER_SECOND / TICK_RATE;
    Duration::new(whole_seconds, nanoseconds as u32)
}

fn process_joins(join_receiver: &Receiver<JoinRequest>, player_infos: &mut Vec<PlayerInfo>) -> TickOutcome {
    for _ in 0..MAX_JOINS_PER_TICK {
        match join_receiver.try_recv() {
            Ok(request) => {
                if player_infos.len() < MAX_PLAYERS {
                    let (intent_sender, intent_receiver) = channel::<ClientIntent>();
                    let (event_sender, event_receiver) = channel::<ServerEvent>();
                    let server_connection = ServerConnection {
                        intent_sender,
                        event_receiver,
                    };
                    if request.temporary_sender.send(JoinReply::Accepted { server_connection }).is_ok() {
                        let client_connection = ClientConnection {
                            intent_receiver,
                            event_sender,
                        };
                        player_infos.push(PlayerInfo {
                            // No persistence yet
                            connection: client_connection,
                            body: Body::new(),
                            streamed_chunks: HashSet::new(),
                            render_area: HashSet::new(),
                        });
                        // What happens to returning player? I take that player needs an id that we can
                        // look in storage and see where player is?
                    };
                } else {
                    let _ = request.temporary_sender.send(JoinReply::Denied); // Can only error if connection is lost anyway
                }
            }
            Err(TryRecvError::Empty) => break,
            Err(TryRecvError::Disconnected) => return TickOutcome::Disconnected,
        }
    }
    TickOutcome::Continue
}

fn process_intents(player_info: &mut PlayerInfo) -> TickOutcome {
    for _ in 0..MAX_INTENTS_PER_TICK {
        match player_info.connection.intent_receiver.try_recv() {
            Ok(ClientIntent::MovePlayer { position }) => {
                // if move is illegal {
                // recalculate position and send ServerEvent with correct position
                //}
                player_info.body.x = position.x;
                player_info.body.y = position.y;
                player_info.body.z = position.z;
            }
            Ok(ClientIntent::BreakBlock { position: _ }) => {
                // if break block is illegal {
                // Send ServerEvent with denied
                //}
            }
            Ok(ClientIntent::PlaceBlock { position: _, block_type: _ }) => {
                // if place block is illegal {
                // Send ServerEvent with denied
                //}
            }
            Ok(ClientIntent::Shutdown) => return TickOutcome::Shutdown,
            Err(TryRecvError::Empty) => break,
            Err(TryRecvError::Disconnected) => return TickOutcome::Disconnected,
        }
    }
    TickOutcome::Continue
}

#[cfg(test)]
mod tests {
    use std::thread::sleep;

    use super::*;
    const SEED: u32 = 123456;
    const POLL_INTERVAL: Duration = Duration::from_millis(2);
    const REPLY_TIMEOUT: Duration = Duration::from_secs(1);
    const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(1);

    fn join_within(handle: JoinHandle<()>, limit: Duration) -> Option<std::thread::Result<()>> {
        let deadline = Instant::now() + limit;
        while Instant::now() < deadline {
            if handle.is_finished() {
                return Some(handle.join());
            }
            sleep(POLL_INTERVAL);
        }
        None
    }

    fn connect_to_server(server_handle: &ServerHandle) -> ServerConnection {
        let (temporary_sender, temporary_receiver) = channel::<JoinReply>();
        let join_request = JoinRequest { temporary_sender };
        server_handle.join_requester.send(join_request).unwrap();
        let reply = temporary_receiver.recv_timeout(REPLY_TIMEOUT).unwrap();
        let JoinReply::Accepted { server_connection } = reply else {
            panic!("expected JoinReply::Accepted");
        };
        server_connection
    }

    #[test]
    fn tick_offset_after_one_hour_is_exactly_one_hour() {
        let ticks_per_hour = TICK_RATE * 3600;
        assert_eq!(compute_tick_offset(ticks_per_hour), Duration::from_secs(3600));
    }

    #[test]
    fn invalid_player_move_is_rejected() {}

    #[test]
    fn shutdown_intent_stops_server_thread() {
        let server_handle = start_server(SEED).unwrap();
        let server_connection = connect_to_server(&server_handle);
        server_connection.intent_sender.send(ClientIntent::Shutdown).unwrap();
        assert!(
            matches!(join_within(server_handle.join_handle, SHUTDOWN_TIMEOUT), Some(Ok(_))),
            "Server thread did not exit cleanly within {:?}",
            SHUTDOWN_TIMEOUT
        );
    }

    #[test]
    fn disconnected_player_keeps_valid_player_list() {
        // three player, remove middle one, see if anything bugs
    }

    #[test]
    fn dropping_join_channel_shuts_down_server_thread() {
        let server_handle = start_server(SEED).unwrap();
        let _server_connection = connect_to_server(&server_handle);
        drop(server_handle.join_requester);
        assert!(
            matches!(join_within(server_handle.join_handle, SHUTDOWN_TIMEOUT), Some(Ok(_))),
            "Server thread did not exit cleanly within {:?}",
            SHUTDOWN_TIMEOUT
        );
    }
}
