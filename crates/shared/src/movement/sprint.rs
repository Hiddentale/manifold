use super::horizontal_vector::HorizontalVector;
use super::input::MovementInput;
use super::physics::HorizontalMove;
use super::state::MovementState;

pub const SPRINT_MULTIPLIER: f32 = 1.3;
const FLY_SPRINT_MULTIPLIER: f32 = 2.0;
const MIN_COSINE_FOR_MINOR_COLLISION: f32 = 0.9902681;
const MIN_PLAYER_INTENT_LENGTH: f32 = 0.003162;
const MIN_COLLISION_STEP: f32 = 0.001054;

pub(super) fn update_sprint(state: &mut MovementState, input: &MovementInput) {
    let forward_held = input.forward > 0.0;
    update_double_tap(state, input, forward_held);
    if input.sprint && forward_held && !state.crouching {
        state.sprinting = true;
    }
    if !forward_held || state.head_on_collision {
        state.sprinting = false;
    }
}

fn update_double_tap(state: &mut MovementState, input: &MovementInput, forward_held: bool) {
    let newly_pressed = state.forward_tap_window.update_held(forward_held);
    if input.forward < 0.0 || input.sneak {
        state.forward_tap_window.close();
    }
    if state.sprinting || state.crouching || !newly_pressed {
        return;
    }
    if state.forward_tap_window.update_press() {
        state.sprinting = true;
    }
}

pub(super) fn compute_speed_multiplier(state: &MovementState) -> f32 {
    match (state.sprinting, state.flying) {
        (true, true) => FLY_SPRINT_MULTIPLIER,
        (true, false) => SPRINT_MULTIPLIER,
        (false, _) => 1.0,
    }
}

pub(super) fn is_head_on_collision(intent: HorizontalVector, horizontal_move: &HorizontalMove) -> bool {
    let collided = horizontal_move.moved != horizontal_move.planned;
    collided && !is_minor_collision(intent, horizontal_move.moved)
}

fn is_minor_collision(intent: HorizontalVector, moved: HorizontalVector) -> bool {
    if intent.length() < MIN_PLAYER_INTENT_LENGTH || moved.length() < MIN_COLLISION_STEP {
        return false;
    }
    intent.normalize().dot(moved.normalize()) > MIN_COSINE_FOR_MINOR_COLLISION
}
