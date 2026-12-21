use super::horizontal_vector::HorizontalVector;
use crate::chunk::ChunkLookup;
use crate::player_collision::{Axis, Body};

const REST_SPEED: f32 = 0.06;
const JUMP_VELOCITY: f32 = 8.4;
pub(super) const AIR_DRAG: f32 = 0.96905211;

pub(super) struct PhysicsParameters {
    pub(super) drag: f32,
    pub(super) velocity_to_step: f32,
    pub(super) acceleration: f32,
    pub(super) step: f32,
}

pub(super) struct HorizontalMove {
    pub(super) planned: HorizontalVector,
    pub(super) moved: HorizontalVector,
}

pub(super) fn update_horizontal_rest(body: &mut Body) {
    if HorizontalVector::of(body.velocity).length_squared() < REST_SPEED * REST_SPEED {
        body.velocity.x = 0.0;
        body.velocity.z = 0.0;
    }
}

pub(super) fn update_vertical_rest(body: &mut Body) {
    if body.velocity.y.abs() < REST_SPEED {
        body.velocity.y = 0.0;
    }
}

pub(super) fn update_jump_velocity(body: &mut Body) {
    body.velocity.y = body.velocity.y.max(JUMP_VELOCITY);
}

pub(super) fn compute_planned_step(body: &Body, intent: HorizontalVector, physics_parameters: &PhysicsParameters) -> HorizontalVector {
    HorizontalVector::of(body.velocity) * physics_parameters.velocity_to_step + intent * physics_parameters.step
}

pub(super) fn update_vertical_position(body: &mut Body, planned: f32, world: &impl ChunkLookup) {
    let moved = update_axis_position(body, Axis::Y, planned, world);
    body.on_ground = planned < 0.0 && moved > planned;
}

pub(super) fn update_horizontal_position(body: &mut Body, planned: HorizontalVector, world: &impl ChunkLookup) -> HorizontalMove {
    let moved = if planned.x.abs() >= planned.z.abs() {
        let moved_x = update_axis_position(body, Axis::X, planned.x, world);
        HorizontalVector::new(moved_x, update_axis_position(body, Axis::Z, planned.z, world))
    } else {
        let moved_z = update_axis_position(body, Axis::Z, planned.z, world);
        HorizontalVector::new(update_axis_position(body, Axis::X, planned.x, world), moved_z)
    };
    HorizontalMove { planned, moved }
}

pub(super) fn update_horizontal_velocity(body: &mut Body, intent: HorizontalVector, physics_parameters: &PhysicsParameters) {
    let horizontal = HorizontalVector::of(body.velocity) * physics_parameters.drag + intent * physics_parameters.acceleration;
    body.velocity = horizontal.extend(body.velocity.y);
}

fn update_axis_position(body: &mut Body, axis: Axis, planned: f32, world: &impl ChunkLookup) -> f32 {
    let moved = body.compute_clipped_distance(axis, planned, world);
    body.move_along(axis, moved);
    if moved != planned {
        body.velocity[axis.index()] = 0.0;
    }
    moved
}
