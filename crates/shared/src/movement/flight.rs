use super::input::MovementInput;
use super::physics::AIR_DRAG;
use super::physics::{self, PhysicsParameters};
use super::state::MovementState;
use super::{intent, sprint};
use crate::chunk::ChunkLookup;
use crate::player_collision::Body;

const FLY_HORIZONTAL: PhysicsParameters = PhysicsParameters {
    drag: AIR_DRAG,
    velocity_to_step: 0.01719327,
    acceleration: 0.31291757,
    step: 0.01134209,
};

const FLY_VERTICAL: PhysicsParameters = PhysicsParameters {
    drag: 0.84343267,
    velocity_to_step: 0.01957092,
    acceleration: 0.704553,
    step: 0.03693087,
};

pub(super) fn update_flying_toggle(body: &mut Body, state: &mut MovementState, input: &MovementInput) {
    let newly_pressed = state.jump_tap_window.update_held(input.jump);
    if !state.fly_mode || !newly_pressed {
        return;
    }
    if state.jump_tap_window.update_press() {
        state.jump_tap_window.close();
        switch_flying(body, state);
    }
}

fn switch_flying(body: &mut Body, state: &mut MovementState) {
    state.flying = !state.flying;
    if state.flying && body.on_ground {
        physics::update_jump_velocity(body);
    }
}

pub(super) fn update_landing(body: &Body, state: &mut MovementState) {
    if state.flying && body.on_ground {
        state.flying = false;
    }
}

pub(super) fn update_flight(body: &mut Body, state: &mut MovementState, input: &MovementInput, world: &impl ChunkLookup) {
    physics::update_vertical_rest(body);
    let player_intent = intent::compute_horizontal(input, false) * sprint::compute_speed_multiplier(state);
    let player_vertical_intent = compute_vertical_intent(input);
    physics::update_vertical_position(body, compute_vertical_step(body, player_vertical_intent), world);
    let planned = physics::compute_planned_step(body, player_intent, &FLY_HORIZONTAL);
    let horizontal_move = physics::update_horizontal_position(body, planned, world);
    state.head_on_collision = sprint::is_head_on_collision(player_intent, &horizontal_move);
    physics::update_horizontal_velocity(body, player_intent, &FLY_HORIZONTAL);
    update_vertical_velocity(body, player_vertical_intent);
}

fn compute_vertical_intent(input: &MovementInput) -> f32 {
    match (input.jump, input.sneak) {
        (true, false) => 1.0,
        (false, true) => -1.0,
        _ => 0.0,
    }
}

fn compute_vertical_step(body: &Body, vertical_intent: f32) -> f32 {
    FLY_VERTICAL.velocity_to_step * body.velocity.y + FLY_VERTICAL.step * vertical_intent
}

fn update_vertical_velocity(body: &mut Body, vertical_intent: f32) {
    body.velocity.y = FLY_VERTICAL.drag * body.velocity.y + FLY_VERTICAL.acceleration * vertical_intent;
}
