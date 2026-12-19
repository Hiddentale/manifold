use shared::block::BlockType;
use shared::chunk::{Chunk, ChunkLookup};
use shared::grid::ChunkPos;
use shared::movement::{self, MovementInput};
use glam::Vec3;
use shared::player_collision::{Body, Orientation};
use shared::TICK_RATE;

const FLOOR_TOP: f32 = 0.0;
const RELATIVE_TOLERANCE: f32 = 0.05;
const SETTLE_TICKS: u64 = 2 * TICK_RATE;
const WALK_TOP_SPEED: f32 = 4.317;
const OFF_AXIS_YAW: f32 = 0.6;
const MIN_DIRECTION_ALIGNMENT: f32 = 0.999;

struct FlatWorld {
    ground: Chunk,
    sky: Chunk,
}

impl FlatWorld {
    fn new() -> Self {
        Self {
            ground: Chunk::new(BlockType::Stone),
            sky: Chunk::new(BlockType::Air),
        }
    }
}

impl ChunkLookup for FlatWorld {
    fn get_chunk_at(&self, position: &ChunkPos) -> Option<&Chunk> {
        if position.y < 0 {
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

fn update_ticks(body: &mut Body, input: &MovementInput, world: &FlatWorld, ticks: u64) {
    for _ in 0..ticks {
        movement::update(body, input, world);
    }
}

fn measure_horizontal_step(body: &mut Body, input: &MovementInput, world: &FlatWorld) -> Vec3 {
    let before = body.world_position();
    movement::update(body, input, world);
    let step = body.world_position() - before;
    Vec3::new(step.x, 0.0, step.z)
}

fn measure_horizontal_speed(body: &mut Body, input: &MovementInput, world: &FlatWorld) -> f32 {
    measure_horizontal_step(body, input, world).length() * TICK_RATE as f32
}

fn compute_look_forward(yaw: f32) -> Vec3 {
    let mut body = Body::new();
    Orientation { yaw, pitch: 0.0 }.update_look_vectors(&mut body);
    body.forward
}

fn assert_close(actual: f32, expected: f32) {
    let error = (actual - expected).abs() / expected;
    assert!(error <= RELATIVE_TOLERANCE, "expected {expected} within {RELATIVE_TOLERANCE:.0e}, got {actual}");
}

#[test]
fn walking_forward_settles_at_walk_top_speed() {
    let world = FlatWorld::new();
    let mut body = create_standing_body();
    let input = MovementInput {
        forward: 1.0,
        ..Default::default()
    };
    update_ticks(&mut body, &input, &world, SETTLE_TICKS);
    assert_close(measure_horizontal_speed(&mut body, &input, &world), WALK_TOP_SPEED);
}

#[test]
fn walking_diagonally_settles_at_walk_top_speed() {
    let world = FlatWorld::new();
    let mut body = create_standing_body();
    let input = MovementInput {
        forward: 1.0,
        strafe: 1.0,
        ..Default::default()
    };
    update_ticks(&mut body, &input, &world, SETTLE_TICKS);
    assert_close(measure_horizontal_speed(&mut body, &input, &world), WALK_TOP_SPEED);
}

#[test]
fn walking_forward_moves_along_look_direction() {
    let world = FlatWorld::new();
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
fn standing_body_does_not_overlap_floor() {
    let world = FlatWorld::new();
    let body = create_standing_body();
    assert!(!body.capsule_collides(&world));
}
