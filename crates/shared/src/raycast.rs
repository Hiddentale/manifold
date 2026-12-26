use super::chunk::ChunkLookup;
use glam::{IVec3, Vec3};

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum BlockFace {
    PositiveX,
    NegativeX,
    PositiveY,
    NegativeY,
    PositiveZ,
    NegativeZ,
}

pub fn find_first_solid_block(camera_position: Vec3, look_direction: Vec3, reach: f32, world: &impl ChunkLookup) -> Option<(IVec3, BlockFace)> {
    let mut voxel = camera_position.floor().as_ivec3();
    if world.block_solid_at(voxel.x, voxel.y, voxel.z) {
        return None;
    }
    let look_direction = look_direction.normalize();
    let mut t_max_x = compute_time_to_voxel_border(camera_position.x, look_direction.x);
    let mut t_max_y = compute_time_to_voxel_border(camera_position.y, look_direction.y);
    let mut t_max_z = compute_time_to_voxel_border(camera_position.z, look_direction.z);

    let t_delta_x = 1.0 / look_direction.x.abs();
    let t_delta_y = 1.0 / look_direction.y.abs();
    let t_delta_z = 1.0 / look_direction.z.abs();

    let x_step = look_direction.x.signum() as i32;
    let x_face = if x_step > 0 { BlockFace::NegativeX } else { BlockFace::PositiveX };
    let y_step = look_direction.y.signum() as i32;
    let y_face = if y_step > 0 { BlockFace::NegativeY } else { BlockFace::PositiveY };
    let z_step = look_direction.z.signum() as i32;
    let z_face = if z_step > 0 { BlockFace::NegativeZ } else { BlockFace::PositiveZ };

    while t_max_x < reach || t_max_y < reach || t_max_z < reach {
        let last_face_traversed;
        if t_max_x <= t_max_y && t_max_x <= t_max_z {
            t_max_x += t_delta_x;
            voxel.x += x_step;
            last_face_traversed = x_face;
        } else if t_max_y <= t_max_x && t_max_y <= t_max_z {
            t_max_y += t_delta_y;
            voxel.y += y_step;
            last_face_traversed = y_face;
        } else {
            t_max_z += t_delta_z;
            voxel.z += z_step;
            last_face_traversed = z_face;
        }
        if world.block_solid_at(voxel.x, voxel.y, voxel.z) {
            return Some((voxel, last_face_traversed));
        }
    }
    None
}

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
