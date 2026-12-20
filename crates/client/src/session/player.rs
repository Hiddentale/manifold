//! Local player state.
use glam::Vec3;
use shared::player_collision::{Body, Orientation};
use shared::CAMERA_FORWARD_OFFSET;
use shared::WORLD_UP_VECTOR;

pub struct LocalPlayer {
    pub body: Body,
    pub orientation: Orientation,
    previous_position: Vec3,
}

impl LocalPlayer {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let mut player = Self {
            body: Body {
                x: 0.0,
                y: 90.0,
                z: 0.0,
                height: 1.7,
                half_width: 0.3,
                forward: Vec3::ZERO,
                right: Vec3::ZERO,
                velocity: Vec3::ZERO,
                on_ground: true,
                fly_mode: false,
            },
            orientation: Orientation { yaw: 0.0, pitch: 0.0 },
            previous_position: Vec3::ZERO,
        };
        player.previous_position = player.body.world_position();
        player.orientation.update_look_vectors(&mut player.body);
        player
    }

    /// Cartesian eye position.
    pub fn camera_position(&self, progress_from_previous_to_current_tick: f32) -> Vec3 {
        const EYE_HEIGHT: f32 = 1.6; // Make this depend on height in future
        self.compute_interpolated_position(progress_from_previous_to_current_tick)
            + Vec3::new(0.0, EYE_HEIGHT, 0.0)
            + self.body.forward * CAMERA_FORWARD_OFFSET
    }

    pub fn store_tick_start_position(&mut self) {
        self.previous_position = self.body.world_position();
    }

    pub fn teleport_to(&mut self, position: Vec3) {
        self.body.x = position.x;
        self.body.y = position.y;
        self.body.z = position.z;
        self.previous_position = position;
    }

    pub fn compute_interpolated_position(&self, progress_from_previous_to_current_tick: f32) -> Vec3 {
        self.previous_position
            .lerp(self.body.world_position(), progress_from_previous_to_current_tick)
    }

    /// Cartesian right direction relative to player.
    pub fn right_vector(&self) -> Vec3 {
        self.body.right
    }

    /// Cartesian unit vector in the up direction.
    pub fn up(&self) -> Vec3 {
        WORLD_UP_VECTOR
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TELEPORT_TARGET: Vec3 = Vec3::new(100.0, 50.0, -30.0);
    const START_OF_TICK: f32 = 0.0;

    #[test]
    fn teleport_leaves_no_interpolation_streak() {
        let mut player = LocalPlayer::new();
        player.teleport_to(TELEPORT_TARGET);
        assert_eq!(player.compute_interpolated_position(START_OF_TICK), TELEPORT_TARGET);
    }
}
