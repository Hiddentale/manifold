#![allow(dead_code)]

use shared::block::BlockType;
use shared::chunk::{Chunk, ChunkLookup, CHUNK_SIZE};
use shared::grid::ChunkPos;
use shared::movement::{update_movement, MovementInput, MovementState};
use shared::player_collision::Body;

pub const FLOOR_TOP: f32 = 0.0;
pub const WALL_FACE_X: f32 = 16.0;
pub const ROOM_HALF_WIDTH: f32 = 16.0;
pub const LOW_CEILING_BLOCK_Y: usize = 2;
pub const LOW_CEILING_BOTTOM: f32 = LOW_CEILING_BLOCK_Y as f32;
pub const HEAD_BEAM_BLOCK_Y: usize = 1;
pub const HEAD_BEAM_FACE: f32 = 16.0;

pub enum ChunkKind {
    Ground,
    Sky,
    LowCeiling,
    HeadBeam,
}

pub struct TestWorld {
    ground: Chunk,
    sky: Chunk,
    low_ceiling: Chunk,
    head_beam: Chunk,
    select: fn(&ChunkPos) -> ChunkKind,
}

impl TestWorld {
    fn new(select: fn(&ChunkPos) -> ChunkKind) -> Self {
        Self {
            ground: Chunk::new(BlockType::Stone),
            sky: Chunk::new(BlockType::Air),
            low_ceiling: create_layer_chunk(LOW_CEILING_BLOCK_Y),
            head_beam: create_layer_chunk(HEAD_BEAM_BLOCK_Y),
            select,
        }
    }

    pub fn flat() -> Self {
        Self::new(|position| compute_ground_or_sky(position.y < 0))
    }

    pub fn ledge() -> Self {
        Self::new(|position| compute_ground_or_sky(position.y < 0 && position.x < 0))
    }

    pub fn mirrored_ledge() -> Self {
        Self::new(|position| compute_ground_or_sky(position.y < 0 && position.x >= 0))
    }

    pub fn missing_quadrant() -> Self {
        Self::new(|position| compute_ground_or_sky(position.y < 0 && (position.x < 0 || position.z < 0)))
    }

    pub fn walled() -> Self {
        Self::new(|position| compute_ground_or_sky(position.y < 0 || position.x >= 1))
    }

    pub fn enclosed() -> Self {
        Self::new(|position| {
            let outside_room = position.x >= 1 || position.x < -1 || position.z >= 1 || position.z < -1;
            compute_ground_or_sky(position.y < 0 || outside_room)
        })
    }

    pub fn low_ceiling() -> Self {
        Self::new(|position| match position.y {
            y if y < 0 => ChunkKind::Ground,
            0 => ChunkKind::LowCeiling,
            _ => ChunkKind::Sky,
        })
    }

    pub fn head_beams() -> Self {
        Self::new(|position| match position.y {
            y if y < 0 => ChunkKind::Ground,
            0 if position.x >= 1 || position.z >= 1 => ChunkKind::HeadBeam,
            _ => ChunkKind::Sky,
        })
    }
}

impl ChunkLookup for TestWorld {
    fn get_chunk_at(&self, position: &ChunkPos) -> Option<&Chunk> {
        match (self.select)(position) {
            ChunkKind::Ground => Some(&self.ground),
            ChunkKind::Sky => Some(&self.sky),
            ChunkKind::LowCeiling => Some(&self.low_ceiling),
            ChunkKind::HeadBeam => Some(&self.head_beam),
        }
    }
}

fn compute_ground_or_sky(is_ground: bool) -> ChunkKind {
    if is_ground {
        ChunkKind::Ground
    } else {
        ChunkKind::Sky
    }
}

fn create_layer_chunk(block_y: usize) -> Chunk {
    let mut chunk = Chunk::new(BlockType::Air);
    for x in 0..CHUNK_SIZE {
        for z in 0..CHUNK_SIZE {
            chunk.set_block_at(x, block_y, z, BlockType::Stone);
        }
    }
    chunk
}

pub struct TestPlayer {
    pub body: Body,
    pub movement: MovementState,
}

impl TestPlayer {
    pub fn update(&mut self, input: &MovementInput, world: &impl ChunkLookup) {
        update_movement(&mut self.body, &mut self.movement, input, world);
    }
}

pub fn create_standing_body() -> Body {
    let mut body = Body::new();
    body.y = FLOOR_TOP;
    body.on_ground = true;
    body
}

pub fn create_standing_player() -> TestPlayer {
    TestPlayer {
        body: create_standing_body(),
        movement: MovementState::default(),
    }
}
