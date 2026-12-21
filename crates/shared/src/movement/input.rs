#[derive(Clone, Copy, Debug, Default)]
pub struct MovementInput {
    pub forward: f32,
    pub strafe: f32,
    pub jump: bool,
    pub sprint: bool,
    pub sneak: bool,
    pub yaw: f32,
}
