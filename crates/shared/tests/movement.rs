use glam::Vec3;
use shared::block::BlockType;
use shared::chunk::{Chunk, ChunkLookup};
use shared::grid::ChunkPos;
use shared::movement::{self, MovementInput};
use shared::player_collision::{Body, Orientation};
use shared::TICK_RATE;

const FLOOR_TOP: f32 = 0.0;
const RELATIVE_TOLERANCE: f32 = 0.05;
const SETTLE_TICKS: u64 = 2 * TICK_RATE;
const WALK_TOP_SPEED: f32 = 4.317;
const WALK_STOP_DISTANCE: f32 = 0.26;
const JUMP_APEX: f32 = 1.252;
const JUMP_SAMPLE_TICKS: u64 = TICK_RATE / 2;
const JUMP_HEIGHT_AT_SAMPLE: f32 = 0.788;
const LEDGE_START_X: f32 = -1.0;
const WALK_OFF_LEDGE_TICKS: u64 = TICK_RATE;
const OFF_AXIS_YAW: f32 = 0.6;
const MIN_DIRECTION_ALIGNMENT: f32 = 0.999;

struct TestWorld {
    ground: Chunk,
    sky: Chunk,
    is_ground: fn(&ChunkPos) -> bool,
}

impl TestWorld {
    fn new(is_ground: fn(&ChunkPos) -> bool) -> Self {
        Self {
            ground: Chunk::new(BlockType::Stone),
            sky: Chunk::new(BlockType::Air),
            is_ground,
        }
    }

    fn flat() -> Self {
        Self::new(|position| position.y < 0)
    }

    fn ledge() -> Self {
        Self::new(|position| position.y < 0 && position.x < 0)
    }
}

impl ChunkLookup for TestWorld {
    fn get_chunk_at(&self, position: &ChunkPos) -> Option<&Chunk> {
        if (self.is_ground)(position) {
            Some(&self.ground)
        } else {
            Some(&self.sky)
        }
    }
}

fn create_standing_body() -> Body {
    let mut body = Body::new();
    body.y = FLOOR_TOP;
    body.on_ground = true;
    body
}

fn update_ticks(body: &mut Body, input: &MovementInput, world: &impl ChunkLookup, ticks: u64) {
    for _ in 0..ticks {
        movement::update(body, input, world);
    }
}

fn measure_horizontal_step(body: &mut Body, input: &MovementInput, world: &TestWorld) -> Vec3 {
    let before = body.world_position();
    movement::update(body, input, world);
    let step = body.world_position() - before;
    Vec3::new(step.x, 0.0, step.z)
}

fn measure_horizontal_speed(body: &mut Body, input: &MovementInput, world: &TestWorld) -> f32 {
    measure_horizontal_step(body, input, world).length() * TICK_RATE as f32
}

fn measure_jump_apex(body: &mut Body, world: &TestWorld) -> f32 {
    let jump = MovementInput {
        jump: true,
        ..Default::default()
    };
    let released = MovementInput::default();
    let mut apex = body.y;
    movement::update(body, &jump, world);
    for _ in 0..SETTLE_TICKS {
        apex = apex.max(body.y);
        movement::update(body, &released, world);
    }
    apex - FLOOR_TOP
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
fn walking_forward_settles_at_walk_top_speed() {
    let world = TestWorld::flat();
    let mut body = create_standing_body();
    let input = MovementInput {
        forward: 1.0,
        ..Default::default()
    };
    update_ticks(&mut body, &input, &world, SETTLE_TICKS);
    assert_within_tolerance(measure_horizontal_speed(&mut body, &input, &world), WALK_TOP_SPEED);
}

#[test]
fn walking_diagonally_settles_at_walk_top_speed() {
    let world = TestWorld::flat();
    let mut body = create_standing_body();
    let input = MovementInput {
        forward: 1.0,
        strafe: 1.0,
        ..Default::default()
    };
    update_ticks(&mut body, &input, &world, SETTLE_TICKS);
    assert_within_tolerance(measure_horizontal_speed(&mut body, &input, &world), WALK_TOP_SPEED);
}

#[test]
fn walking_forward_moves_along_look_direction() {
    let world = TestWorld::flat();
    let mut body = create_standing_body();
    let input = MovementInput {
        forward: 1.0,
        yaw: OFF_AXIS_YAW,
        ..Default::default()
    };
    update_ticks(&mut body, &input, &world, SETTLE_TICKS);
    let direction = measure_horizontal_step(&mut body, &input, &world).normalize_or_zero();
    let alignment = direction.dot(compute_look_forward(OFF_AXIS_YAW));
    assert!(alignment >= MIN_DIRECTION_ALIGNMENT, "alignment with look direction was {alignment}");
}

#[test]
fn releasing_forward_at_walk_top_speed_slides_stop_distance() {
    let world = TestWorld::flat();
    let mut body = create_standing_body();
    let walking = MovementInput {
        forward: 1.0,
        ..Default::default()
    };
    update_ticks(&mut body, &walking, &world, SETTLE_TICKS);
    let released_at = body.world_position();
    update_ticks(&mut body, &MovementInput::default(), &world, SETTLE_TICKS);
    let slide = body.world_position() - released_at;
    assert_within_tolerance(slide.x.hypot(slide.z), WALK_STOP_DISTANCE);
}

#[test]
fn releasing_forward_comes_to_exact_rest() {
    let world = TestWorld::flat();
    let mut body = create_standing_body();
    let walking = MovementInput {
        forward: 1.0,
        ..Default::default()
    };
    let released = MovementInput::default();
    let start = body.world_position();
    update_ticks(&mut body, &walking, &world, SETTLE_TICKS);
    assert_ne!(body.world_position(), start, "body never walked, so rest is meaningless");
    update_ticks(&mut body, &released, &world, SETTLE_TICKS);
    assert_eq!(measure_horizontal_step(&mut body, &released, &world), Vec3::ZERO);
}

#[test]
fn jumping_from_standing_reaches_jump_apex() {
    let world = TestWorld::flat();
    let mut body = create_standing_body();
    assert_within_tolerance(measure_jump_apex(&mut body, &world), JUMP_APEX);
}

#[test]
fn jumping_from_standing_falls_to_reference_height_after_half_a_second() {
    let world = TestWorld::flat();
    let mut body = create_standing_body();
    let jump = MovementInput {
        jump: true,
        ..Default::default()
    };
    movement::update(&mut body, &jump, &world);
    update_ticks(&mut body, &MovementInput::default(), &world, JUMP_SAMPLE_TICKS - 1);
    assert_within_tolerance(body.y - FLOOR_TOP, JUMP_HEIGHT_AT_SAMPLE);
}

#[test]
fn jumping_after_walking_off_ledge_does_not_lift() {
    let world = TestWorld::ledge();
    let mut body = create_standing_body();
    body.x = LEDGE_START_X;
    let walking = MovementInput {
        forward: 1.0,
        ..Default::default()
    };
    let jump = MovementInput {
        jump: true,
        ..Default::default()
    };
    update_ticks(&mut body, &walking, &world, WALK_OFF_LEDGE_TICKS);
    let before = body.y;
    movement::update(&mut body, &jump, &world);
    assert!(body.y < before, "body rose or hovered from {before} to {}", body.y);
}

#[test]
fn standing_body_does_not_overlap_floor() {
    let world = TestWorld::flat();
    let body = create_standing_body();
    assert!(!body.capsule_collides(&world));
}
