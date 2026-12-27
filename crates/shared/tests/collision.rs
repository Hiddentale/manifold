mod common;

use common::{create_standing_body, TestWorld, FLOOR_TOP, HEAD_BEAM_FACE, LOW_CEILING_BOTTOM, ROOM_HALF_WIDTH, WALL_FACE_X};
use glam::IVec3;
use shared::player_collision::{Axis, Body};

const DISTANCE_TOLERANCE: f32 = 1e-5;
const GAP_TO_WALL: f32 = 0.7;
const MOVE_PAST_WALL: f32 = 20.0;
const RISE_PAST_CEILING: f32 = 3.0;
const LEDGE_EDGE_X: f32 = 0.0;
const HEIGHT_ABOVE_FLOOR: f32 = 0.5;
const FALL_PAST_FLOOR: f32 = -3.0;
const FREE_MOVE: f32 = 1.0;

fn create_body_near_wall(gap: f32) -> Body {
    let mut body = create_standing_body();
    body.x = WALL_FACE_X - body.half_width - gap;
    body
}

pub fn create_body_next_to_world_center() -> Body {
    let mut body = Body::new();
    body.x = 1.0;
    body.y = 0.0;
    body.z = 0.5;
    body
}

fn assert_distance(actual: f32, expected: f32) {
    assert!((actual - expected).abs() <= DISTANCE_TOLERANCE, "expected {expected}, got {actual}");
}

#[test]
fn moving_into_wall_stops_flush_with_wall() {
    let world = TestWorld::walled();
    let body = create_body_near_wall(GAP_TO_WALL);
    assert_distance(body.compute_clipped_distance(Axis::X, MOVE_PAST_WALL, &world), GAP_TO_WALL);
}

#[test]
fn moving_negative_x_into_wall_stops_flush_with_wall() {
    let world = TestWorld::enclosed();
    let mut body = create_standing_body();
    body.x = -ROOM_HALF_WIDTH + body.half_width + GAP_TO_WALL;
    assert_distance(body.compute_clipped_distance(Axis::X, -MOVE_PAST_WALL, &world), -GAP_TO_WALL);
}

#[test]
fn moving_positive_z_into_wall_stops_flush_with_wall() {
    let world = TestWorld::enclosed();
    let mut body = create_standing_body();
    body.z = ROOM_HALF_WIDTH - body.half_width - GAP_TO_WALL;
    assert_distance(body.compute_clipped_distance(Axis::Z, MOVE_PAST_WALL, &world), GAP_TO_WALL);
}

#[test]
fn moving_negative_z_into_wall_stops_flush_with_wall() {
    let world = TestWorld::enclosed();
    let mut body = create_standing_body();
    body.z = -ROOM_HALF_WIDTH + body.half_width + GAP_TO_WALL;
    assert_distance(body.compute_clipped_distance(Axis::Z, -MOVE_PAST_WALL, &world), -GAP_TO_WALL);
}

#[test]
fn rising_into_ceiling_stops_flush_with_ceiling() {
    let world = TestWorld::low_ceiling();
    let body = create_standing_body();
    let gap_to_ceiling = LOW_CEILING_BOTTOM - (body.y + body.height);
    assert_distance(body.compute_clipped_distance(Axis::Y, RISE_PAST_CEILING, &world), gap_to_ceiling);
}

#[test]
fn moving_x_into_head_height_beam_stops_flush_with_beam() {
    let world = TestWorld::head_beams();
    let mut body = create_standing_body();
    body.x = HEAD_BEAM_FACE - body.half_width - GAP_TO_WALL;
    assert_distance(body.compute_clipped_distance(Axis::X, MOVE_PAST_WALL, &world), GAP_TO_WALL);
}

#[test]
fn moving_z_into_head_height_beam_stops_flush_with_beam() {
    let world = TestWorld::head_beams();
    let mut body = create_standing_body();
    body.z = HEAD_BEAM_FACE - body.half_width - GAP_TO_WALL;
    assert_distance(body.compute_clipped_distance(Axis::Z, MOVE_PAST_WALL, &world), GAP_TO_WALL);
}

#[test]
fn falling_onto_ledge_with_half_support_stops_flush_with_floor() {
    let world = TestWorld::ledge();
    let mut body = create_standing_body();
    body.x = LEDGE_EDGE_X;
    body.y = FLOOR_TOP + HEIGHT_ABOVE_FLOOR;
    assert_distance(body.compute_clipped_distance(Axis::Y, FALL_PAST_FLOOR, &world), -HEIGHT_ABOVE_FLOOR);
}

#[test]
fn falling_onto_floor_stops_flush_with_floor() {
    let world = TestWorld::flat();
    let mut body = create_standing_body();
    body.y = FLOOR_TOP + HEIGHT_ABOVE_FLOOR;
    assert_distance(body.compute_clipped_distance(Axis::Y, FALL_PAST_FLOOR, &world), -HEIGHT_ABOVE_FLOOR);
}

#[test]
fn walking_on_floor_is_not_caught_by_floor() {
    let world = TestWorld::flat();
    let body = create_standing_body();
    assert_distance(body.compute_clipped_distance(Axis::X, FREE_MOVE, &world), FREE_MOVE);
}

#[test]
fn sliding_along_flush_wall_is_not_caught_by_wall() {
    let world = TestWorld::walled();
    let body = create_body_near_wall(0.0);
    assert_distance(body.compute_clipped_distance(Axis::Z, FREE_MOVE, &world), FREE_MOVE);
}

#[test]
fn block_at_feet_overlaps_body() {
    let body = create_standing_body();
    let block_pos = IVec3::new(0, 0, 0);
    assert!(body.block_overlaps_body(block_pos))
}

#[test]
fn block_at_head_overlaps_body() {
    let body = create_standing_body();
    let block_pos = IVec3::new(0, 1, 0);
    assert!(body.block_overlaps_body(block_pos))
}

#[test]
fn ground_block_does_not_overlap_body() {
    let body = create_standing_body();
    let block_pos = IVec3::new(0, -1, 0);
    assert!(!body.block_overlaps_body(block_pos))
}

#[test]
fn block_above_head_does_not_overlap_body() {
    let body = create_standing_body();
    let block_pos = IVec3::new(0, 2, 0);
    assert!(!body.block_overlaps_body(block_pos))
}

#[test]
fn neighboring_block_does_not_overlap_body() {
    let body = create_standing_body();
    let block_pos = IVec3::new(1, 0, 0);
    assert!(!body.block_overlaps_body(block_pos))
}

#[test]
fn standing_on_edge_overlaps_lower_block() {
    let body = create_body_next_to_world_center();
    let block_pos = IVec3::new(0, 0, 0);
    assert!(body.block_overlaps_body(block_pos))
}

#[test]
fn standing_on_edge_overlaps_upper_block() {
    let body = create_body_next_to_world_center();
    let block_pos = IVec3::new(1, 0, 0);
    assert!(body.block_overlaps_body(block_pos))
}

#[test]
fn sinking_within_tolerance_does_not_overlap_ground() {
    let mut body = Body::new();
    body.x = 0.5;
    body.y = -0.0005;
    body.z = 0.5;
    let block_pos = IVec3::new(0, -1, 0);
    assert!(!body.block_overlaps_body(block_pos))
}
