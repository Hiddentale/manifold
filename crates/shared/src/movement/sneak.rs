use super::horizontal_vector::HorizontalVector;
use super::input::MovementInput;
use super::state::MovementState;
use crate::chunk::ChunkLookup;
use crate::player_collision::{Body, CROUCHING_HEIGHT, STANDING_HEIGHT};

const SNEAK_SPEED_FACTOR: f32 = 0.3;
const EDGE_BACK_OFF_STEP: f32 = 0.05;
const MAX_EDGE_DROP: f32 = 0.6;

pub(super) fn update_crouch(body: &mut Body, state: &mut MovementState, input: &MovementInput) {
    state.crouching = input.sneak && !state.flying;
    body.height = if state.crouching { CROUCHING_HEIGHT } else { STANDING_HEIGHT };
}

pub(super) fn compute_sneak_factor(crouching: bool) -> f32 {
    if crouching {
        SNEAK_SPEED_FACTOR
    } else {
        1.0
    }
}

pub(super) fn compute_edge_back_off(
    body: &Body,
    state: &MovementState,
    planned: HorizontalVector,
    world: &impl ChunkLookup,
) -> HorizontalVector {
    if !(state.crouching && body.on_ground) {
        return planned;
    }
    let would_drop = |offset_x: f32, offset_z: f32| body.has_drop_below(offset_x, offset_z, MAX_EDGE_DROP, world);
    let mut backed_off_x = planned.x;
    while backed_off_x != 0.0 && would_drop(backed_off_x, 0.0) {
        backed_off_x = compute_step_toward_zero(backed_off_x);
    }
    let mut backed_off_z = planned.z;
    while backed_off_z != 0.0 && would_drop(0.0, backed_off_z) {
        backed_off_z = compute_step_toward_zero(backed_off_z);
    }
    while backed_off_x != 0.0 && backed_off_z != 0.0 && would_drop(backed_off_x, backed_off_z) {
        backed_off_x = compute_step_toward_zero(backed_off_x);
        backed_off_z = compute_step_toward_zero(backed_off_z);
    }
    HorizontalVector::new(backed_off_x, backed_off_z)
}

fn compute_step_toward_zero(distance: f32) -> f32 {
    if distance.abs() <= EDGE_BACK_OFF_STEP {
        0.0
    } else {
        distance - EDGE_BACK_OFF_STEP * distance.signum()
    }
}
