use shared::protocol::ServerConnection;

pub trait WorldAccess {
    fn enter_world(&mut self) -> anyhow::Result<ServerConnection>;
    fn exit_world(&mut self);
}
