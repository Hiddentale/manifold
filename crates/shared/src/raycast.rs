use super::chunk::ChunkLookup;
use glam::Vec3;

enum BlockFace {
    PositiveX,
    NegativeX,
    PositiveY,
    NegativeY,
    PositiveZ,
    NegativeZ,
}

// pub fn raycast(camera_position: Vec3, look_direction: Vec3, reach: i32, world: &impl ChunkLookup) -> Option<((i32, i32, i32), Option<BlockFace>)>{
//     if world.block_solid_at(camera_position.x as i32, camera_position.y as i32, camera_position.z as i32) {
//         return None;
//     }
//     let voxel_x = camera_position.x.floor() as i32;
//     let voxel_y = camera_position.y.floor() as i32;
//     let voxel_z = camera_position.z.floor() as i32;
//     let t_max_x = calculate_time_to_voxel_border(camera_position.x, look_direction.x);
//     let t_max_y = calculate_time_to_voxel_border(camera_position.y, look_direction.y);
//     let t_max_z = calculate_time_to_voxel_border(camera_position.z, look_direction.z);

//     let t_delta_x = 1.0 / look_direction.x.abs();
//     let t_delta_y = 1.0 / look_direction.y.abs();
//     let t_delta_z = 1.0  / look_direction.z.abs();

//     let x_step = look_direction.x.signum() as i32;
//     let y_step = look_direction.y.signum() as i32;
//     let z_step = look_direction.z.signum() as i32;

//     let last_face_traversed = None;
//     while voxel_x < reach || voxel_y < reach || voxel_z < reach {
//         if world.block_solid_at(voxel_x, voxel_y, voxel_z){
//             return Some(((voxel_x, voxel_y, voxel_z), last_face_traversed));
//         }
//         if t_max_x < t_max_y && t_max_x < t_max_z {
//             t_max_x += t_delta_x;
//             voxel_x += x_step;
//             last_face_traversed = match x_step {
//                 1 => Some(BlockFace::PositiveX),
//                -1 => Some(BlockFace::NegativeX)
//             }
//         }
//         else if t_max_y < t_max_x && t_max_y < t_max_z {
//             t_max_y += t_delta_y;
//             voxel_y += y_step;
//             last_face_traversed = match y_step {
//                 1 => Some(BlockFace::PositiveY),
//                -1 => Some(BlockFace::NegativeY)
//             }
//         }
//         else if t_max_z < t_max_x && t_max_z < t_max_y {
//             t_max_z += t_delta_z;
//             voxel_z += z_step;
//             last_face_traversed = match z_step {
//                 1 => Some(BlockFace::PositiveZ),
//                -1 => Some(BlockFace::NegativeZ)
//             }
//         }
//     }
//     None
// }

fn compute_time_to_voxel_border(position: f32, velocity: f32) -> f32 {
    if velocity < 0.0 {
        (position.floor() - position).abs() / velocity.abs()
    } else {
        ((position.floor() + 1.0) - position) / velocity.abs()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn moving_positive_returns_time_to_upper_voxel() {
        assert_eq!(compute_time_to_voxel_border(0.3, 0.5), 1.4)
    }
    #[test]
    fn moving_negative_returns_time_to_lower_voxel() {
        assert_eq!(compute_time_to_voxel_border(0.3, -0.5), 0.6)
    }
    #[test]
    fn moving_positive_from_negative_returns_time_to_upper_voxel() {
        assert_eq!(compute_time_to_voxel_border(-0.3, 0.5), 0.6)
    }
    #[test]
    fn moving_negative_from_negative_returns_time_to_lower_voxel() {
        assert_eq!(compute_time_to_voxel_border(-0.3, -0.5), 1.4)
    }
    #[test]
    fn moving_positive_from_voxel_edge_returns_time_for_full_voxel() {
        assert_eq!(compute_time_to_voxel_border(3.0, 0.5), 2.0)
    }
    #[test]
    fn moving_negative_from_voxel_edge_return_zero() {
        assert_eq!(compute_time_to_voxel_border(3.0, -0.5), 0.0)
    }
    #[test]
    fn zero_velocity_returns_infinity() {
        assert_eq!(compute_time_to_voxel_border(3.0, 0.0), f32::INFINITY)
    }
    #[test]
    fn negative_zero_velocity_returns_infinity() {
        assert_eq!(compute_time_to_voxel_border(3.0, -0.0), f32::INFINITY)
    }
}
