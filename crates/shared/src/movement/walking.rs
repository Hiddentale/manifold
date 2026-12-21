use super::input::MovementInput;
use super::physics::AIR_DRAG;
use super::physics::{self, PhysicsParameters};
use super::state::MovementState;
use super::{intent, sneak, sprint};
use crate::chunk::ChunkLookup;
use crate::player_collision::Body;

const GRAVITY: f32 = 0.52619035;
const VERTICAL_DRAG: f32 = 0.9932884;
const VERTICAL_VELOCITY_TO_STEP: f32 = 0.01677903;
const VERTICAL_STEP: f32 = 0.00880921;
const JUMP_COOLDOWN_TICKS: u32 = 30;
const SPRINT_JUMP_BOOST: f32 = 4.0;
const TAKEOFF_GROUND_TICKS: u32 = 3;

const GROUND: PhysicsParameters = PhysicsParameters {
    drag: 0.8173302,
    velocity_to_step: 0.02011782,
    acceleration: 0.43937317,
    step: 0.02503232,
};

const AIR: PhysicsParameters = PhysicsParameters {
    drag: AIR_DRAG,
    velocity_to_step: 0.01719327,
    acceleration: 0.12516703,
    step: 0.00453684,
};

pub(super) fn update_walking(body: &mut Body, state: &mut MovementState, input: &MovementInput, world: &impl ChunkLookup) {
    update_jump(body, state, input);
    let physics_parameters = compute_physics_parameters(body, state);
    update_takeoff(state);
    let player_intent = intent::compute_horizontal(input, state.crouching) * sprint::compute_speed_multiplier(state);
    physics::update_vertical_position(body, compute_vertical_step(body), world);
    let planned = physics::compute_planned_step(body, player_intent, physics_parameters);
    let planned = sneak::compute_edge_back_off(body, state, planned, world);
    let horizontal_move = physics::update_horizontal_position(body, planned, world);
    state.head_on_collision = sprint::is_head_on_collision(player_intent, &horizontal_move);
    physics::update_horizontal_velocity(body, player_intent, physics_parameters);
    update_vertical_velocity(body);
}

fn update_jump(body: &mut Body, state: &mut MovementState, input: &MovementInput) {
    let timers = &mut state.timers;
    timers.jump_cooldown_ticks = timers.jump_cooldown_ticks.saturating_sub(1);
    if !input.jump {
        timers.jump_cooldown_ticks = 0;
    } else if body.on_ground && timers.jump_cooldown_ticks == 0 {
        physics::update_jump_velocity(body);
        timers.jump_cooldown_ticks = JUMP_COOLDOWN_TICKS;
        timers.takeoff_ticks = TAKEOFF_GROUND_TICKS;
        if state.sprinting {
            body.velocity += (intent::compute_yaw_forward(input.yaw) * SPRINT_JUMP_BOOST).extend(0.0);
        }
    }
}

fn update_takeoff(state: &mut MovementState) {
    state.timers.takeoff_ticks = state.timers.takeoff_ticks.saturating_sub(1);
}

fn compute_physics_parameters(body: &Body, state: &MovementState) -> &'static PhysicsParameters {
    if body.on_ground || state.timers.takeoff_ticks > 0 {
        &GROUND
    } else {
        &AIR
    }
}

fn compute_vertical_step(body: &Body) -> f32 {
    VERTICAL_VELOCITY_TO_STEP * body.velocity.y + VERTICAL_STEP
}

fn update_vertical_velocity(body: &mut Body) {
    body.velocity.y = VERTICAL_DRAG * body.velocity.y - GRAVITY;
}
