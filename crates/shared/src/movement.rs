use super::chunk::ChunkLookup;
use super::player_collision::Body;

#[derive(Clone, Copy, Debug, Default)]
pub struct MovementInput {
    pub forward: f32,
    pub strafe: f32,
    pub jump: bool,
    pub sprint: bool,
    pub yaw: f32,
}

pub fn update(_body: &mut Body, _input: &MovementInput, _world: &impl ChunkLookup) {}
