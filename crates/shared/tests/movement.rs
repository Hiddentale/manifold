use shared::block::BlockType;
use shared::chunk::{Chunk, ChunkLookup};
use shared::grid::ChunkPos;
use shared::player_collision::Body;

const FLOOR_TOP: f32 = 0.0;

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

#[test]
fn standing_body_does_not_overlap_floor() {
    let world = FlatWorld::new();
    let body = create_standing_body();
    assert!(!body.capsule_collides(&world));
}
