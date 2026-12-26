mod common;

use common::TestWorld;
use glam::{IVec3, Vec3};
use shared::raycast::{find_first_solid_block, BlockFace};

#[test]
fn ray_intersecting_block_within_reach_returns_correct_position_and_blockface() {
    let camera_position = Vec3::new(10.5, 1.5, 0.5);
    let look_direction = Vec3::new(1.0, 0.0, 0.0);
    let world = TestWorld::walled();
    let reach = 6.0;
    let expected_results = Some((IVec3::new(16, 1, 0), BlockFace::NegativeX));
    assert_eq!(find_first_solid_block(camera_position, look_direction, reach, &world), expected_results)
}

#[test]
fn ray_intersecting_block_outside_reach_returns_none() {
    let camera_position = Vec3::new(10.5, 1.5, 0.5);
    let look_direction = Vec3::new(1.0, 0.0, 0.0);
    let world = TestWorld::walled();
    let reach = 5.0;
    assert_eq!(find_first_solid_block(camera_position, look_direction, reach, &world), None)
}

#[test]
fn diagonal_ray_intersecting_within_reach_returns_correct_positions_and_face() {
    let camera_position = Vec3::new(10.5, 1.5, 0.5);
    let look_direction = Vec3::new(1.0, 0.0, 1.0);
    let world = TestWorld::walled();
    let reach = 10.0;
    let expected_results = Some((IVec3::new(16, 1, 5), BlockFace::NegativeX));
    assert_eq!(find_first_solid_block(camera_position, look_direction, reach, &world), expected_results)
}

#[test]
fn looking_down_returns_block_underneath_with_correct_face() {
    let camera_position = Vec3::new(0.5, 1.5, 0.5);
    let look_direction = Vec3::new(0.0, -1.0, 0.0);
    let world = TestWorld::flat();
    let reach = 5.0;
    let expected_results = Some((IVec3::new(0, -1, 0), BlockFace::PositiveY));
    assert_eq!(find_first_solid_block(camera_position, look_direction, reach, &world), expected_results)
}

#[test]
fn looking_forward_inside_a_block_returns_none() {
    let camera_position = Vec3::new(0.5, -0.5, 0.5);
    let look_direction = Vec3::new(1.0, 0.0, 0.0);
    let world = TestWorld::flat();
    let reach = 5.0;
    assert_eq!(find_first_solid_block(camera_position, look_direction, reach, &world), None)
}
