use super::double_tap::DoubleTapWindow;

const STANDING_EYE_HEIGHT: f32 = 1.62;
const CROUCHING_EYE_HEIGHT: f32 = 1.27;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MovementState {
    pub fly_mode: bool,
    pub flying: bool,
    pub sprinting: bool,
    pub crouching: bool,
    pub(super) head_on_collision: bool,
    pub(super) jump_tap_window: DoubleTapWindow,
    pub(super) forward_tap_window: DoubleTapWindow,
    pub(super) timers: MovementTimers,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct MovementTimers {
    pub(super) jump_cooldown_ticks: u32,
    pub(super) takeoff_ticks: u32,
}

impl MovementState {
    pub fn toggle_fly_mode(&mut self) {
        self.fly_mode = !self.fly_mode;
        self.flying = self.flying && self.fly_mode;
    }

    pub fn compute_eye_height(&self) -> f32 {
        if self.crouching {
            CROUCHING_EYE_HEIGHT
        } else {
            STANDING_EYE_HEIGHT
        }
    }
}
