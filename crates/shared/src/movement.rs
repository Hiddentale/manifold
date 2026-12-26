use super::chunk::ChunkLookup;
use super::player_collision::Body;
use glam::Vec3;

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

enum Axis {
    None,
    X,
    Y,
    Z
}

pub fn raycast(camera_position: Vec3, look_direction: Vec3, reach: i32, world: &impl ChunkLookup) -> Option<(Vec3, Axis)>{
    if world.block_solid_at(camera_position.x as i32, camera_position.y as i32, camera_position.z as i32) {
        return None;
    }
    let voxel_x = camera_position.x.floor() as i32;
    let voxel_y = camera_position.y.floor() as i32;
    let voxel_z = camera_position.z.floor() as i32;
    let t_max_x = 1.0 - camera_position.x.fract();
    let t_max_y = 1.0 - camera_position.y.fract();
    let t_max_z = 1.0 - camera_position.z.fract();
    let last_axis_traversed = Axis::None;
    while voxel_x < reach || voxel_y < reach || voxel_z < reach {
        if world.block_solid_at(voxel_x, voxel_y, voxel_z){
            return Some((Vec3::new(voxel_x, voxel_y, voxel_z), last_axis_traversed));
        }
        if t_max_x < t_max_y && t_max_x < t_max_z {
            t_max_x += t_delta_x;
            voxel_x += 1;
            last_axis_traversed = Axis::X;
        }
        else if t_max_y < t_max_x && t_max_y < t_max_z {
            t_max_y += t_delta_y;
            voxel_y += 1;
            last_axis_traversed = Axis::Y;
        }
        else if t_max_z < t_max_x && t_max_z < t_max_y {
            t_max_z += t_delta_z;
            voxel_z += 1;
            last_axis_traversed = Axis::Z;
        }
    }
    None
}
