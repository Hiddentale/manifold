use super::chunk::ChunkLookup;
use super::player_collision::Body;

mod double_tap;
mod flight;
mod horizontal_vector;
mod input;
mod intent;
mod physics;
mod sneak;
mod sprint;
mod state;
mod walking;

pub use input::MovementInput;
pub use sprint::SPRINT_MULTIPLIER;
pub use state::MovementState;

pub fn update_movement(body: &mut Body, state: &mut MovementState, input: &MovementInput, world: &impl ChunkLookup) {
    sneak::update_crouch(body, state, input);
    sprint::update_sprint(state, input);
    flight::update_flying_toggle(body, state, input);
    physics::update_horizontal_rest(body);
    if state.flying {
        flight::update_flight(body, state, input, world);
    } else {
        walking::update_walking(body, state, input, world);
    }
    flight::update_landing(body, state);
}
