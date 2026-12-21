mod common;

use common::{create_standing_player, TestPlayer, TestWorld, FLOOR_TOP, WALL_FACE_X};
use glam::Vec3;
use shared::chunk::ChunkLookup;
use shared::movement::MovementInput;
use shared::player_collision::{Axis, Body, Orientation, CROUCHING_HEIGHT, STANDING_HEIGHT};
use shared::TICK_RATE;

const RELATIVE_TOLERANCE: f32 = 0.05;
const SETTLE_TICKS: u64 = 2 * TICK_RATE;
const REST_CHECK_TICKS: u64 = TICK_RATE / 2;
const WALK_TOP_SPEED: f32 = 4.317;
const SPRINT_TOP_SPEED: f32 = 5.612;
const SNEAK_TOP_SPEED: f32 = 1.295;
const FLY_TOP_SPEED: f32 = 10.851;
const FLY_VERTICAL_TOP_SPEED: f32 = 7.5;
const FLY_START_HEIGHT: f32 = 10.0;
const TAKEOFFS_IN_TWO_SECONDS_UNDER_LOW_CEILING: u32 = 4;
const WALK_STOP_DISTANCE: f32 = 0.26;
const JUMP_APEX: f32 = 1.252;
const JUMP_SAMPLE_TICKS: u64 = TICK_RATE / 2;
const JUMP_HEIGHT_AT_SAMPLE: f32 = 0.495;
const WALK_JUMP_DISTANCE_AT_SAMPLE: f32 = 1.665;
const SPRINT_JUMP_DISTANCE_AT_SAMPLE: f32 = 3.059;
const LEDGE_START_X: f32 = -1.0;
const MIRRORED_LEDGE_START_X: f32 = 1.0;
const LEDGE_EDGE: f32 = 0.0;
const QUADRANT_START: f32 = -1.0;
const BACKWARD_YAW: f32 = std::f32::consts::PI;
const DIAGONAL_YAW: f32 = std::f32::consts::FRAC_PI_4;
const DROP_HEIGHT: f32 = 3.0;
const WALK_OFF_LEDGE_TICKS: u64 = TICK_RATE;
const OFF_AXIS_YAW: f32 = 0.6;
const MIN_DIRECTION_ALIGNMENT: f32 = 0.999;
const RUN_UP_TO_WALL: f32 = 2.0;
const TAP_TICKS: u64 = 2;
const SHORT_TAP_GAP_TICKS: u64 = 6;
const LONG_TAP_GAP_TICKS: u64 = TICK_RATE;
const GLANCING_WALL_YAW: f32 = std::f32::consts::FRAC_PI_2 - 0.05;

fn update_ticks(player: &mut TestPlayer, input: &MovementInput, world: &impl ChunkLookup, ticks: u64) {
    for _ in 0..ticks {
        player.update(input, world);
    }
}

fn measure_horizontal_step(player: &mut TestPlayer, input: &MovementInput, world: &TestWorld) -> Vec3 {
    let before = player.body.world_position();
    player.update(input, world);
    let step = player.body.world_position() - before;
    Vec3::new(step.x, 0.0, step.z)
}

fn measure_horizontal_speed(player: &mut TestPlayer, input: &MovementInput, world: &TestWorld) -> f32 {
    measure_horizontal_step(player, input, world).length() * TICK_RATE as f32
}

fn measure_jump_apex(player: &mut TestPlayer, world: &TestWorld) -> f32 {
    let jump = MovementInput {
        jump: true,
        ..Default::default()
    };
    let released = MovementInput::default();
    let mut apex = player.body.y;
    player.update(&jump, world);
    for _ in 0..SETTLE_TICKS {
        apex = apex.max(player.body.y);
        player.update(&released, world);
    }
    apex - FLOOR_TOP
}

fn create_flying_player() -> TestPlayer {
    let mut player = create_standing_player();
    player.body.y = FLOOR_TOP + FLY_START_HEIGHT;
    player.body.on_ground = false;
    player.movement.fly_mode = true;
    player.movement.flying = true;
    player
}

fn measure_vertical_speed(player: &mut TestPlayer, input: &MovementInput, world: &TestWorld) -> f32 {
    let before = player.body.y;
    player.update(input, world);
    (player.body.y - before).abs() * TICK_RATE as f32
}

fn count_takeoffs(player: &mut TestPlayer, input: &MovementInput, world: &TestWorld, ticks: u64) -> u32 {
    let mut takeoffs = 0;
    for _ in 0..ticks {
        let was_on_ground = player.body.on_ground;
        player.update(input, world);
        if was_on_ground && !player.body.on_ground {
            takeoffs += 1;
        }
    }
    takeoffs
}

fn compute_look_forward(yaw: f32) -> Vec3 {
    let mut body = Body::new();
    Orientation { yaw, pitch: 0.0 }.update_look_vectors(&mut body);
    body.forward
}

fn assert_within_tolerance(actual: f32, expected: f32) {
    let relative_error = (actual - expected).abs() / expected.abs();
    assert!(
        relative_error <= RELATIVE_TOLERANCE,
        "expected {expected}, got {actual:.4}: off by {:.1}%, allowed {:.1}%",
        relative_error * 100.0,
        RELATIVE_TOLERANCE * 100.0
    );
}

#[test]
fn walking_jump_covers_reference_distance_in_half_a_second() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    let walking = MovementInput {
        forward: 1.0,
        ..Default::default()
    };
    let walking_jump = MovementInput { jump: true, ..walking };
    update_ticks(&mut player, &walking, &world, SETTLE_TICKS);
    let takeoff = player.body.world_position();
    player.update(&walking_jump, &world);
    update_ticks(&mut player, &walking, &world, JUMP_SAMPLE_TICKS - 1);
    let travelled = player.body.world_position() - takeoff;
    assert_within_tolerance(travelled.x.hypot(travelled.z), WALK_JUMP_DISTANCE_AT_SAMPLE);
}

#[test]
fn sprint_jump_covers_reference_distance_in_half_a_second() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    let sprinting = MovementInput {
        forward: 1.0,
        sprint: true,
        ..Default::default()
    };
    let sprint_jump = MovementInput { jump: true, ..sprinting };
    update_ticks(&mut player, &sprinting, &world, SETTLE_TICKS);
    let takeoff = player.body.world_position();
    player.update(&sprint_jump, &world);
    update_ticks(&mut player, &sprinting, &world, JUMP_SAMPLE_TICKS - 1);
    let travelled = player.body.world_position() - takeoff;
    assert_within_tolerance(travelled.x.hypot(travelled.z), SPRINT_JUMP_DISTANCE_AT_SAMPLE);
}

#[test]
fn walking_forward_settles_at_walk_top_speed() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    let input = MovementInput {
        forward: 1.0,
        ..Default::default()
    };
    update_ticks(&mut player, &input, &world, SETTLE_TICKS);
    assert_within_tolerance(measure_horizontal_speed(&mut player, &input, &world), WALK_TOP_SPEED);
}

#[test]
fn sprinting_forward_settles_at_sprint_top_speed() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    let input = MovementInput {
        forward: 1.0,
        sprint: true,
        ..Default::default()
    };
    update_ticks(&mut player, &input, &world, SETTLE_TICKS);
    assert_within_tolerance(measure_horizontal_speed(&mut player, &input, &world), SPRINT_TOP_SPEED);
}

#[test]
fn sprinting_into_wall_stops_sprint() {
    let world = TestWorld::walled();
    let mut player = create_standing_player();
    player.body.x = WALL_FACE_X - player.body.half_width - RUN_UP_TO_WALL;
    let input = MovementInput {
        forward: 1.0,
        sprint: true,
        ..Default::default()
    };
    update_ticks(&mut player, &input, &world, SETTLE_TICKS);
    assert!(!player.movement.sprinting);
}

#[test]
fn sprinting_along_wall_at_glancing_angle_keeps_sprint() {
    let world = TestWorld::walled();
    let mut player = create_standing_player();
    player.body.x = WALL_FACE_X - player.body.half_width;
    let input = MovementInput {
        forward: 1.0,
        sprint: true,
        yaw: GLANCING_WALL_YAW,
        ..Default::default()
    };
    update_ticks(&mut player, &input, &world, SETTLE_TICKS);
    assert!(player.movement.sprinting);
}

fn double_tap_forward(player: &mut TestPlayer, world: &TestWorld, gap_ticks: u64) {
    let forward = MovementInput {
        forward: 1.0,
        ..Default::default()
    };
    update_ticks(player, &forward, world, TAP_TICKS);
    update_ticks(player, &MovementInput::default(), world, gap_ticks);
    update_ticks(player, &forward, world, TAP_TICKS);
}

fn create_player_in_fly_mode() -> TestPlayer {
    let mut player = create_standing_player();
    player.movement.fly_mode = true;
    player
}

fn double_tap_jump(player: &mut TestPlayer, world: &TestWorld, gap_ticks: u64) {
    let jump = MovementInput {
        jump: true,
        ..Default::default()
    };
    update_ticks(player, &jump, world, TAP_TICKS);
    update_ticks(player, &MovementInput::default(), world, gap_ticks);
    update_ticks(player, &jump, world, TAP_TICKS);
}

#[test]
fn double_tapping_jump_quickly_in_fly_mode_starts_flying() {
    let world = TestWorld::flat();
    let mut player = create_player_in_fly_mode();
    double_tap_jump(&mut player, &world, SHORT_TAP_GAP_TICKS);
    assert!(player.movement.flying);
}

#[test]
fn double_tapping_jump_slowly_in_fly_mode_does_not_start_flying() {
    let world = TestWorld::flat();
    let mut player = create_player_in_fly_mode();
    double_tap_jump(&mut player, &world, LONG_TAP_GAP_TICKS);
    assert!(!player.movement.flying);
}

#[test]
fn double_tapping_jump_outside_fly_mode_does_not_start_flying() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    double_tap_jump(&mut player, &world, SHORT_TAP_GAP_TICKS);
    assert!(!player.movement.flying);
}

#[test]
fn touching_ground_ends_flight() {
    let world = TestWorld::flat();
    let mut player = create_flying_player();
    let descend = MovementInput {
        sneak: true,
        ..Default::default()
    };
    update_ticks(&mut player, &descend, &world, SETTLE_TICKS);
    assert!(!player.movement.flying);
}

#[test]
fn double_tapping_forward_quickly_starts_sprint() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    double_tap_forward(&mut player, &world, SHORT_TAP_GAP_TICKS);
    assert!(player.movement.sprinting);
}

#[test]
fn double_tapping_forward_slowly_does_not_start_sprint() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    double_tap_forward(&mut player, &world, LONG_TAP_GAP_TICKS);
    assert!(!player.movement.sprinting);
}

#[test]
fn sneaking_forward_settles_at_sneak_top_speed() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    let input = MovementInput {
        forward: 1.0,
        sneak: true,
        ..Default::default()
    };
    update_ticks(&mut player, &input, &world, SETTLE_TICKS);
    assert_within_tolerance(measure_horizontal_speed(&mut player, &input, &world), SNEAK_TOP_SPEED);
}

#[test]
fn sneaking_prevents_starting_sprint() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    let input = MovementInput {
        forward: 1.0,
        sprint: true,
        sneak: true,
        ..Default::default()
    };
    update_ticks(&mut player, &input, &world, SETTLE_TICKS);
    assert!(!player.movement.sprinting);
}

#[test]
fn sneaking_toward_ledge_stops_at_edge() {
    let world = TestWorld::ledge();
    let mut player = create_standing_player();
    player.body.x = LEDGE_START_X;
    let input = MovementInput {
        forward: 1.0,
        sneak: true,
        ..Default::default()
    };
    update_ticks(&mut player, &input, &world, SETTLE_TICKS);
    assert_eq!(player.body.y, FLOOR_TOP);
}

#[test]
fn sneaking_toward_negative_x_ledge_stops_at_edge() {
    let world = TestWorld::mirrored_ledge();
    let mut player = create_standing_player();
    player.body.x = MIRRORED_LEDGE_START_X;
    let input = MovementInput {
        forward: 1.0,
        sneak: true,
        yaw: BACKWARD_YAW,
        ..Default::default()
    };
    update_ticks(&mut player, &input, &world, SETTLE_TICKS);
    assert!(player.body.x < LEDGE_EDGE, "body never overhung the edge, so the stop is untested");
    assert_eq!(player.body.y, FLOOR_TOP);
}

#[test]
fn sneaking_diagonally_into_missing_quadrant_stops_at_corner() {
    let world = TestWorld::missing_quadrant();
    let mut player = create_standing_player();
    player.body.x = QUADRANT_START;
    player.body.z = QUADRANT_START;
    let input = MovementInput {
        forward: 1.0,
        sneak: true,
        yaw: DIAGONAL_YAW,
        ..Default::default()
    };
    update_ticks(&mut player, &input, &world, SETTLE_TICKS);
    assert!(
        player.body.x > LEDGE_EDGE && player.body.z > LEDGE_EDGE,
        "body never overhung the corner, so the stop is untested"
    );
    assert_eq!(player.body.y, FLOOR_TOP);
}

#[test]
fn sneaking_shrinks_body_to_crouching_height() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    let sneaking = MovementInput {
        sneak: true,
        ..Default::default()
    };
    player.update(&sneaking, &world);
    assert_eq!(player.body.height, CROUCHING_HEIGHT);
}

#[test]
fn releasing_sneak_restores_standing_height() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    let sneaking = MovementInput {
        sneak: true,
        ..Default::default()
    };
    player.update(&sneaking, &world);
    player.update(&MovementInput::default(), &world);
    assert_eq!(player.body.height, STANDING_HEIGHT);
}

#[test]
fn flying_forward_settles_at_fly_top_speed() {
    let world = TestWorld::flat();
    let mut player = create_flying_player();
    let input = MovementInput {
        forward: 1.0,
        ..Default::default()
    };
    update_ticks(&mut player, &input, &world, SETTLE_TICKS);
    assert_within_tolerance(measure_horizontal_speed(&mut player, &input, &world), FLY_TOP_SPEED);
}

#[test]
fn flying_up_settles_at_fly_vertical_top_speed() {
    let world = TestWorld::flat();
    let mut player = create_flying_player();
    let input = MovementInput {
        jump: true,
        ..Default::default()
    };
    update_ticks(&mut player, &input, &world, SETTLE_TICKS);
    assert_within_tolerance(measure_vertical_speed(&mut player, &input, &world), FLY_VERTICAL_TOP_SPEED);
}

#[test]
fn releasing_ascend_while_flying_comes_to_exact_rest() {
    let world = TestWorld::flat();
    let mut player = create_flying_player();
    let ascending = MovementInput {
        jump: true,
        ..Default::default()
    };
    let hovering = MovementInput::default();
    let start_height = player.body.y;
    update_ticks(&mut player, &ascending, &world, TAP_TICKS);
    assert!(player.body.y > start_height, "body never rose, so rest is meaningless");
    update_ticks(&mut player, &hovering, &world, REST_CHECK_TICKS);
    assert_eq!(measure_vertical_speed(&mut player, &hovering, &world), 0.0);
}

#[test]
fn flying_down_into_floor_stops_flush_on_floor() {
    let world = TestWorld::flat();
    let mut player = create_flying_player();
    let input = MovementInput {
        sneak: true,
        ..Default::default()
    };
    update_ticks(&mut player, &input, &world, SETTLE_TICKS);
    assert_eq!(player.body.y, FLOOR_TOP);
}

#[test]
fn walking_diagonally_settles_at_walk_top_speed() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    let input = MovementInput {
        forward: 1.0,
        strafe: 1.0,
        ..Default::default()
    };
    update_ticks(&mut player, &input, &world, SETTLE_TICKS);
    assert_within_tolerance(measure_horizontal_speed(&mut player, &input, &world), WALK_TOP_SPEED);
}

#[test]
fn walking_forward_moves_along_look_direction() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    let input = MovementInput {
        forward: 1.0,
        yaw: OFF_AXIS_YAW,
        ..Default::default()
    };
    update_ticks(&mut player, &input, &world, SETTLE_TICKS);
    let direction = measure_horizontal_step(&mut player, &input, &world).normalize_or_zero();
    let alignment = direction.dot(compute_look_forward(OFF_AXIS_YAW));
    assert!(alignment >= MIN_DIRECTION_ALIGNMENT, "alignment with look direction was {alignment}");
}

#[test]
fn releasing_forward_at_walk_top_speed_slides_stop_distance() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    let walking = MovementInput {
        forward: 1.0,
        ..Default::default()
    };
    update_ticks(&mut player, &walking, &world, SETTLE_TICKS);
    let released_at = player.body.world_position();
    update_ticks(&mut player, &MovementInput::default(), &world, SETTLE_TICKS);
    let slide = player.body.world_position() - released_at;
    assert_within_tolerance(slide.x.hypot(slide.z), WALK_STOP_DISTANCE);
}

#[test]
fn releasing_forward_comes_to_exact_rest() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    let walking = MovementInput {
        forward: 1.0,
        ..Default::default()
    };
    let released = MovementInput::default();
    let start = player.body.world_position();
    update_ticks(&mut player, &walking, &world, SETTLE_TICKS);
    assert_ne!(player.body.world_position(), start, "body never walked, so rest is meaningless");
    update_ticks(&mut player, &released, &world, REST_CHECK_TICKS);
    assert_eq!(measure_horizontal_step(&mut player, &released, &world), Vec3::ZERO);
}

#[test]
fn jumping_from_standing_reaches_jump_apex() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    assert_within_tolerance(measure_jump_apex(&mut player, &world), JUMP_APEX);
}

#[test]
fn jumping_from_standing_falls_to_reference_height_after_half_a_second() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    let jump = MovementInput {
        jump: true,
        ..Default::default()
    };
    player.update(&jump, &world);
    update_ticks(&mut player, &MovementInput::default(), &world, JUMP_SAMPLE_TICKS - 1);
    assert_within_tolerance(player.body.y - FLOOR_TOP, JUMP_HEIGHT_AT_SAMPLE);
}

#[test]
fn holding_jump_under_low_ceiling_rejumps_every_half_second() {
    let world = TestWorld::low_ceiling();
    let mut player = create_standing_player();
    let holding_jump = MovementInput {
        jump: true,
        ..Default::default()
    };
    let takeoffs = count_takeoffs(&mut player, &holding_jump, &world, SETTLE_TICKS);
    assert_eq!(takeoffs, TAKEOFFS_IN_TWO_SECONDS_UNDER_LOW_CEILING);
}

#[test]
fn jumping_after_walking_off_ledge_does_not_lift() {
    let world = TestWorld::ledge();
    let mut player = create_standing_player();
    player.body.x = LEDGE_START_X;
    let walking = MovementInput {
        forward: 1.0,
        ..Default::default()
    };
    let jump = MovementInput {
        jump: true,
        ..Default::default()
    };
    update_ticks(&mut player, &walking, &world, WALK_OFF_LEDGE_TICKS);
    let before = player.body.y;
    player.update(&jump, &world);
    assert!(player.body.y < before, "body rose or hovered from {before} to {}", player.body.y);
}

#[test]
fn standing_still_stays_on_ground() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    update_ticks(&mut player, &MovementInput::default(), &world, SETTLE_TICKS);
    assert!(player.body.on_ground);
}

#[test]
fn dropped_body_lands_flush_on_floor() {
    let world = TestWorld::flat();
    let mut player = create_standing_player();
    player.body.y = FLOOR_TOP + DROP_HEIGHT;
    update_ticks(&mut player, &MovementInput::default(), &world, SETTLE_TICKS);
    assert_eq!(player.body.y, FLOOR_TOP);
}

#[test]
fn standing_body_rests_exactly_on_floor() {
    let world = TestWorld::flat();
    let player = create_standing_player();
    assert_eq!(player.body.compute_clipped_distance(Axis::Y, -DROP_HEIGHT, &world), 0.0);
}
