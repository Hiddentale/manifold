use crate::session::{player::LocalPlayer, world_replica::WorldReplica};
use shared::metric;
use shared::movement::MovementInput;
use std::collections::HashSet;
use winit::{event::MouseButton, keyboard::KeyCode};

const MOVE_SPEED: f32 = 15.0;
const SPRINT_MULTIPLIER: f32 = 10.0;
const MOUSE_SENSITIVITY: f32 = 0.003;

pub struct InputState {
    pressed_keys: HashSet<KeyCode>,
    mouse_delta: (f64, f64),
    left_click: bool,
    right_click: bool,
}

impl InputState {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            pressed_keys: HashSet::new(),
            mouse_delta: (0.0, 0.0),
            left_click: false,
            right_click: false,
        }
    }

    pub fn key_pressed(&mut self, key: KeyCode) {
        self.pressed_keys.insert(key);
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
        MovementInput { yaw, ..Default::default() }
    }

    /// Mouse look, call every render frame for smoothness.
    pub fn apply_camera_rotation(&mut self, player: &mut LocalPlayer) {
        let (dx, dy) = self.mouse_delta;
        self.mouse_delta = (0.0, 0.0);
        player.orientation.rotate_yaw(&mut player.body, -dx as f32 * MOUSE_SENSITIVITY);
        player.orientation.rotate_pitch(&mut player.body, -dy as f32 * MOUSE_SENSITIVITY);
    }

    /// Per-physics-tick movement step. Reads pressed keys and
    /// applies one fixed-dt move + physics integration.
    pub fn tick_movement(&self, player: &mut LocalPlayer, world: &WorldReplica, tick_length: f32, minkowski_exponent: f32) {
        if player.body.fly_mode {
            self.apply_fly_movement(player, tick_length, minkowski_exponent);
        } else {
            self.apply_walk_movement(player, world, tick_length, minkowski_exponent);
        }
        player.body.apply_physics(tick_length, world);
    }

    fn apply_fly_movement(&self, player: &mut LocalPlayer, tick_length: f32, minkowski_exponent: f32) {
        let multiplier = if self.is_pressed(KeyCode::ShiftLeft) { SPRINT_MULTIPLIER } else { 1.0 };
        let speed = MOVE_SPEED * multiplier * tick_length;
        let front = player.body.forward;
        let right = player.right_vector();
        let up = right.cross(front).normalize_or(player.up());

        let mut move_dir = glam::Vec3::ZERO;
        if self.is_pressed(KeyCode::KeyW) {
            move_dir += front;
        }
        if self.is_pressed(KeyCode::KeyS) {
            move_dir -= front;
        }
        if self.is_pressed(KeyCode::KeyD) {
            move_dir += right;
        }
        if self.is_pressed(KeyCode::KeyA) {
            move_dir -= right;
        }
        if self.is_pressed(KeyCode::KeyE) {
            move_dir += up;
        }
        if self.is_pressed(KeyCode::KeyQ) {
            move_dir -= up;
        }

        if move_dir != glam::Vec3::ZERO {
            let scale = metric::metric_speed_scale(move_dir, minkowski_exponent);
            player.body.fly_move(move_dir.normalize() * speed * scale);
        }
    }

    /// Walk movement: WASD moves in the local tangent plane (ignoring pitch).
    fn apply_walk_movement(&self, player: &mut LocalPlayer, world: &WorldReplica, tick_length: f32, minkowski_exponent: f32) {
        let speed = MOVE_SPEED * tick_length;
        let up = player.up();
        let front = player.body.forward;
        let forward = (front - up * front.dot(up)).normalize_or(player.right_vector());
        let right = forward.cross(up).normalize_or(player.right_vector());

        let mut move_dir = glam::Vec3::ZERO;
        if self.is_pressed(KeyCode::KeyW) {
            move_dir += forward;
        }
        if self.is_pressed(KeyCode::KeyS) {
            move_dir -= forward;
        }
        if self.is_pressed(KeyCode::KeyD) {
            move_dir += right;
        }
        if self.is_pressed(KeyCode::KeyA) {
            move_dir -= right;
        }

        if move_dir != glam::Vec3::ZERO {
            let scale = metric::metric_speed_scale(move_dir, minkowski_exponent);
            player.body.walk(move_dir.normalize() * speed * scale, world);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const JUMP_KEY: KeyCode = KeyCode::Space;

    #[test]
    fn jump_pressed_and_released_between_ticks_is_not_lost() {
        let mut input = InputState::new();
        input.key_pressed(JUMP_KEY);
        input.key_released(JUMP_KEY);
        assert!(input.take_movement_input(0.0).jump);
    }
}
