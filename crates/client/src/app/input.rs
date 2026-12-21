use crate::session::player::LocalPlayer;
use shared::movement::MovementInput;
use std::collections::HashSet;
use std::mem::take;
use winit::{event::MouseButton, keyboard::KeyCode};

const MOUSE_SENSITIVITY: f32 = 0.003;

const JUMP_KEY: KeyCode = KeyCode::Space;
const FORWARD_KEY: KeyCode = KeyCode::KeyW;
const BACKWARD_KEY: KeyCode = KeyCode::KeyS;
const LEFT_KEY: KeyCode = KeyCode::KeyA;
const RIGHT_KEY: KeyCode = KeyCode::KeyD;
const SPRINT_KEY: KeyCode = KeyCode::ControlLeft;
const SNEAK_KEY: KeyCode = KeyCode::ShiftLeft;

pub struct InputState {
    pressed_keys: HashSet<KeyCode>,
    mouse_delta: (f64, f64),
    left_click: bool,
    right_click: bool,
    jump_pressed_since_last_tick: bool,
}

impl InputState {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            pressed_keys: HashSet::new(),
            mouse_delta: (0.0, 0.0),
            left_click: false,
            right_click: false,
            jump_pressed_since_last_tick: false,
        }
    }

    pub fn key_pressed(&mut self, key: KeyCode) {
        self.pressed_keys.insert(key);
        if key == JUMP_KEY {
            self.jump_pressed_since_last_tick = true;
        }
    }

    pub fn key_released(&mut self, key: KeyCode) {
        self.pressed_keys.remove(&key);
    }

    pub fn accumulate_mouse_delta(&mut self, dx: f64, dy: f64) {
        self.mouse_delta.0 += dx;
        self.mouse_delta.1 += dy;
    }

    /// Records a mouse button press as a one-shot event (consumed on read).
    pub fn mouse_pressed(&mut self, button: MouseButton) {
        match button {
            MouseButton::Left => self.left_click = true,
            MouseButton::Right => self.right_click = true,
            _ => {}
        }
    }

    /// Returns and clears the left-click flag.
    pub fn take_left_click(&mut self) -> bool {
        std::mem::take(&mut self.left_click)
    }

    /// Returns and clears the right-click flag.
    pub fn take_right_click(&mut self) -> bool {
        std::mem::take(&mut self.right_click)
    }

    pub fn is_pressed(&self, key: KeyCode) -> bool {
        self.pressed_keys.contains(&key)
    }

    pub fn take_movement_input(&mut self, yaw: f32) -> MovementInput {
        let jump_pressed = take(&mut self.jump_pressed_since_last_tick);
        MovementInput {
            forward: self.compute_axis(FORWARD_KEY, BACKWARD_KEY),
            strafe: self.compute_axis(RIGHT_KEY, LEFT_KEY),
            jump: jump_pressed || self.is_pressed(JUMP_KEY),
            sprint: self.is_pressed(SPRINT_KEY),
            sneak: self.is_pressed(SNEAK_KEY),
            yaw,
        }
    }

    fn compute_axis(&self, positive: KeyCode, negative: KeyCode) -> f32 {
        match (self.is_pressed(positive), self.is_pressed(negative)) {
            (true, false) => 1.0,
            (false, true) => -1.0,
            _ => 0.0,
        }
    }

    /// Mouse look, call every render frame for smoothness.
    pub fn apply_camera_rotation(&mut self, player: &mut LocalPlayer) {
        let (dx, dy) = self.mouse_delta;
        self.mouse_delta = (0.0, 0.0);
        player.orientation.rotate_yaw(&mut player.body, -dx as f32 * MOUSE_SENSITIVITY);
        player.orientation.rotate_pitch(&mut player.body, -dy as f32 * MOUSE_SENSITIVITY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holding_sprint_key_while_walking_requests_sprint() {
        let mut input = InputState::new();
        input.key_pressed(FORWARD_KEY);
        input.key_pressed(SPRINT_KEY);
        assert!(input.take_movement_input(0.0).sprint);
    }

    #[test]
    fn jump_pressed_and_released_between_ticks_is_not_lost() {
        let mut input = InputState::new();
        input.key_pressed(JUMP_KEY);
        input.key_released(JUMP_KEY);
        assert!(input.take_movement_input(0.0).jump);
    }
}
