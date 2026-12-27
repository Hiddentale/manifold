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

impl BlockFace {
    pub fn convert_to_offset(&self) -> IVec3 {
        match self {
            Self::PositiveX => IVec3::new(1, 0, 0),
            Self::NegativeX => IVec3::new(-1, 0, 0),
            Self::PositiveY => IVec3::new(0, 1, 0),
            Self::NegativeY => IVec3::new(0, -1, 0),
            Self::PositiveZ => IVec3::new(0, 0, 1),
            Self::NegativeZ => IVec3::new(0, 0, -1),
        }
    }
}
/// Finds a solid block given a position, look direction and reach of the player. Used for player block placement/removal.
/// Implements the DDA algorithm from http://www.cse.yorku.ca/~amana/research/grid.pdf
pub fn find_first_solid_block(camera_position: Vec3, look_direction: Vec3, reach: f32, world: &impl ChunkLookup) -> Option<(IVec3, BlockFace)> {
    let mut voxel = camera_position.floor().as_ivec3();
    if world.block_solid_at(voxel.x, voxel.y, voxel.z) {
        return None;
    }
    let look_direction = look_direction.normalize();
    let mut t_max = Vec3::new(
        compute_time_to_voxel_border(camera_position.x, look_direction.x),
        compute_time_to_voxel_border(camera_position.y, look_direction.y),
        compute_time_to_voxel_border(camera_position.z, look_direction.z),
    );
    let t_delta = 1.0 / look_direction.abs();
    let step = look_direction.signum().as_ivec3();

    let x_face = if step.x > 0 { BlockFace::NegativeX } else { BlockFace::PositiveX };
    let y_face = if step.y > 0 { BlockFace::NegativeY } else { BlockFace::PositiveY };
    let z_face = if step.z > 0 { BlockFace::NegativeZ } else { BlockFace::PositiveZ };

    while t_max.x < reach || t_max.y < reach || t_max.z < reach {
        let last_face_traversed = if t_max.x <= t_max.y && t_max.x <= t_max.z {
            t_max.x += t_delta.x;
            voxel.x += step.x;
            x_face
        } else if t_max.y <= t_max.x && t_max.y <= t_max.z {
            t_max.y += t_delta.y;
            voxel.y += step.y;
            y_face
        } else {
            t_max.z += t_delta.z;
            voxel.z += step.z;
            z_face
        };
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
