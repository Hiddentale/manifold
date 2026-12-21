//! Local player state.
use glam::Vec3;
use shared::chunk::ChunkLookup;
use shared::movement::{update_movement, MovementInput, MovementState, SPRINT_MULTIPLIER};
use shared::player_collision::{Body, Orientation};
use shared::CAMERA_FORWARD_OFFSET;

use super::view_bob::ViewBob;

const HALVING_EASING_PER_TICK: f32 = 0.2062995;
const FLYING_FOV_MULTIPLIER: f32 = 1.1;

pub struct LocalPlayer {
    pub body: Body,
    pub movement: MovementState,
    pub orientation: Orientation,
    previous_position: Vec3,
    fov_multiplier: f32,
    previous_fov_multiplier: f32,
    eye_height: f32,
    previous_eye_height: f32,
    pub view_bob: ViewBob,
}

impl LocalPlayer {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let mut player = Self {
            body: Body::new(),
            movement: MovementState::default(),
            orientation: Orientation { yaw: 0.0, pitch: 0.0 },
            previous_position: Vec3::ZERO,
            fov_multiplier: 1.0,
            previous_fov_multiplier: 1.0,
            eye_height: 0.0,
            previous_eye_height: 0.0,
            view_bob: ViewBob::default(),
        };
        player.eye_height = player.movement.compute_eye_height();
        player.previous_eye_height = player.eye_height;
        player.previous_position = player.body.world_position();
        player.orientation.update_look_vectors(&mut player.body);
        player
    }

    /// Cartesian eye position.
    pub fn camera_position(&self, progress_from_previous_to_current_tick: f32) -> Vec3 {
        let eye_height = self.compute_interpolated_eye_height(progress_from_previous_to_current_tick);
        self.compute_interpolated_position(progress_from_previous_to_current_tick)
            + Vec3::new(0.0, eye_height, 0.0)
            + self.body.forward * CAMERA_FORWARD_OFFSET
    }

    pub fn update_tick(&mut self, input: &MovementInput, world: &impl ChunkLookup) {
        self.store_tick_start_position();
        update_movement(&mut self.body, &mut self.movement, input, world);
        self.update_view_effects();
    }

    fn store_tick_start_position(&mut self) {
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

    fn update_view_effects(&mut self) {
        self.update_fov_multiplier();
        self.update_eye_height();
        self.update_view_bob();
    }

    fn update_fov_multiplier(&mut self) {
        self.previous_fov_multiplier = self.fov_multiplier;
        let target = compute_target_fov_multiplier(self.movement.sprinting, self.movement.flying);
        self.fov_multiplier += (target - self.fov_multiplier) * HALVING_EASING_PER_TICK;
    }

    fn update_eye_height(&mut self) {
        self.previous_eye_height = self.eye_height;
        self.eye_height += (self.movement.compute_eye_height() - self.eye_height) * HALVING_EASING_PER_TICK;
    }

    fn update_view_bob(&mut self) {
        let step = self.body.world_position() - self.previous_position;
        let horizontal_step = step.x.hypot(step.z);
        let horizontal_speed = self.body.velocity.x.hypot(self.body.velocity.z);
        self.view_bob.update(horizontal_step, horizontal_speed, self.body.on_ground);
    }

    fn compute_interpolated_eye_height(&self, progress_from_previous_to_current_tick: f32) -> f32 {
        self.previous_eye_height + (self.eye_height - self.previous_eye_height) * progress_from_previous_to_current_tick
    }

    pub fn compute_interpolated_fov_multiplier(&self, progress_from_previous_to_current_tick: f32) -> f32 {
        self.previous_fov_multiplier + (self.fov_multiplier - self.previous_fov_multiplier) * progress_from_previous_to_current_tick
    }
}

fn compute_target_fov_multiplier(sprinting: bool, flying: bool) -> f32 {
    let flight_factor = if flying { FLYING_FOV_MULTIPLIER } else { 1.0 };
    let speed_ratio = if sprinting { SPRINT_MULTIPLIER } else { 1.0 };
    flight_factor * (speed_ratio + 1.0) / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::block::BlockType;
    use shared::chunk::Chunk;
    use shared::grid::ChunkPos;

    const TICKS_PER_REFERENCE_TICK: usize = 3;
    const FOV_AFTER_ONE_REFERENCE_TICK_OF_SPRINT: f32 = 1.075;
    const EASING_TOLERANCE: f32 = 1e-5;
    const EYE_HEIGHT_AFTER_ONE_REFERENCE_TICK_OF_CROUCH: f32 = 1.445;
    const FLYING_SPRINT_FOV_TARGET: f32 = 1.265;

    fn update_eye_height_ticks(player: &mut LocalPlayer, ticks: usize) {
        for _ in 0..ticks {
            player.update_eye_height();
        }
    }

    fn update_fov_ticks(player: &mut LocalPlayer, ticks: usize) {
        for _ in 0..ticks {
            player.update_fov_multiplier();
        }
    }

    #[test]
    fn flying_widens_fov_target() {
        assert!((compute_target_fov_multiplier(false, true) - FLYING_FOV_MULTIPLIER).abs() <= EASING_TOLERANCE);
    }

    #[test]
    fn flying_and_sprinting_fov_targets_multiply() {
        assert!((compute_target_fov_multiplier(true, true) - FLYING_SPRINT_FOV_TARGET).abs() <= EASING_TOLERANCE);
    }

    #[test]
    fn one_reference_tick_of_crouching_closes_half_the_eye_height_gap() {
        let mut player = LocalPlayer::new();
        player.movement.crouching = true;
        update_eye_height_ticks(&mut player, TICKS_PER_REFERENCE_TICK);
        assert!((player.eye_height - EYE_HEIGHT_AFTER_ONE_REFERENCE_TICK_OF_CROUCH).abs() <= EASING_TOLERANCE);
    }

    #[test]
    fn one_reference_tick_of_sprint_closes_half_the_fov_gap() {
        let mut player = LocalPlayer::new();
        player.movement.sprinting = true;
        update_fov_ticks(&mut player, TICKS_PER_REFERENCE_TICK);
        assert!((player.fov_multiplier - FOV_AFTER_ONE_REFERENCE_TICK_OF_SPRINT).abs() <= EASING_TOLERANCE);
    }

    const TELEPORT_TARGET: Vec3 = Vec3::new(100.0, 50.0, -30.0);
    const START_OF_TICK: f32 = 0.0;

    struct OpenAir(Chunk);

    impl ChunkLookup for OpenAir {
        fn get_chunk_at(&self, _position: &ChunkPos) -> Option<&Chunk> {
            Some(&self.0)
        }
    }

    #[test]
    fn tick_interpolates_from_position_before_the_tick() {
        let world = OpenAir(Chunk::new(BlockType::Air));
        let mut player = LocalPlayer::new();
        let before_tick = player.body.world_position();
        player.update_tick(&MovementInput::default(), &world);
        assert_ne!(player.body.world_position(), before_tick, "body never moved, so the snapshot is untested");
        assert_eq!(player.compute_interpolated_position(START_OF_TICK), before_tick);
    }

    #[test]
    fn teleport_leaves_no_interpolation_streak() {
        let mut player = LocalPlayer::new();
        player.teleport_to(TELEPORT_TARGET);
        assert_eq!(player.compute_interpolated_position(START_OF_TICK), TELEPORT_TARGET);
    }
}
