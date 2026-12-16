use anyhow::Context;
use client::app::world_access::WorldAccess;
use server::simulation::start_server;
use server::simulation::ServerHandle;
use shared::protocol::JoinReply;
use shared::protocol::JoinRequest;
use shared::protocol::ServerConnection;
use std::sync::mpsc::channel;
use std::time::Duration;

const SEED: u32 = 1234;
const JOIN_TIMEOUT: Duration = Duration::from_secs(10);

pub struct LocalWorld {
    server_handle: Option<ServerHandle>,
}

impl LocalWorld {
    pub fn new() -> LocalWorld {
        LocalWorld { server_handle: None }
    }
}

impl WorldAccess for LocalWorld {
    fn enter_world(&mut self) -> anyhow::Result<ServerConnection> {
        if self.server_handle.is_some() {
            anyhow::bail!("Can't enter a world while another one is still running");
        }
        let server_handle = start_server(SEED)?;
        let (temporary_sender, temporary_receiver) = channel::<JoinReply>();
        server_handle
            .join_requester
            .send(JoinRequest { temporary_sender })
            .context("Server stopped before the join request was sent")?;
        let join_reply = temporary_receiver.recv_timeout(JOIN_TIMEOUT).context("Couldn't connect to server")?;
        match join_reply {
            JoinReply::Accepted { server_connection } => {
                self.server_handle = Some(server_handle);
                Ok(server_connection)
            }
            JoinReply::Denied => anyhow::bail!("Join request denied"),
        }
    }
    fn exit_world(&mut self) {
        if let Some(server_handle) = self.server_handle.take() {
            drop(server_handle.join_requester);
            if server_handle.join_handle.join().is_err() {
                log::error!("The server thread panicked");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    use shared::protocol::ClientIntent;
    use shared::protocol::ServerEvent;
    const RECEIVE_TIMEOUT: Duration = Duration::from_secs(10);

    fn create_world_and_server_connection() -> (LocalWorld, ServerConnection) {
        let mut local_world = LocalWorld::new();
        let server_connection = local_world.enter_world().unwrap();
        (local_world, server_connection)
    }

    #[test]
    fn enter_world_gives_working_connection() {
        let (mut local_world, server_connection) = create_world_and_server_connection();
        let event = server_connection.event_receiver.recv_timeout(RECEIVE_TIMEOUT).unwrap();
        assert!(matches!(event, ServerEvent::ChunkLoaded { .. }));
        local_world.exit_world();
    }

    #[test]
    fn exiting_stops_server() {
        let (mut local_world, server_connection) = create_world_and_server_connection();
        local_world.exit_world();
        assert!(server_connection
            .intent_sender
            .send(ClientIntent::MovePlayer {
                position: Vec3::new(0.0, 0.0, 0.0)
            })
            .is_err())
    }

    #[test]
    fn entering_server_twice_fails() {
        let (mut local_world, _) = create_world_and_server_connection();
        assert!(local_world.enter_world().is_err());
        local_world.exit_world();
    }
}
