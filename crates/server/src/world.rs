use super::chunk_generator::ChunkGenerator;
use super::RENDER_DISTANCE;
use shared::{
    block::BlockType,
    chunk::{Chunk, ChunkLookup},
    grid::{world_to_chunk_local, ChunkPos},
    metric::MetricField,
};
use shared::{TERRAIN_MAX_CY, TERRAIN_MIN_CY};

use glam::DVec3;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub struct World {
    chunks: HashMap<ChunkPos, Arc<Chunk>>,
    generator: ChunkGenerator,
    metric: MetricField,
}

pub struct ServerChunkChanges {
    pub loaded_chunks: Vec<ChunkPos>,
    pub unloaded_chunks: Vec<ChunkPos>,
}

impl ChunkLookup for World {
    fn get_chunk_at(&self, position: &ChunkPos) -> Option<&Chunk> {
        self.chunks.get(&position).map(Arc::as_ref)
    }
}

impl World {
    pub fn new(seed: u32) -> Self {
        Self {
            chunks: HashMap::new(),
            generator: ChunkGenerator::new(seed),
            metric: MetricField::new(),
        }
    }

    pub fn update(&mut self, render_area: &HashSet<ChunkPos>) -> ServerChunkChanges {
        let mut loaded_chunks: Vec<ChunkPos> = Vec::new();
        let mut unloaded_chunks: Vec<ChunkPos> = Vec::new();
        self.evict_chunks_outside_render_area(render_area, &mut unloaded_chunks);
        self.request_pending_chunks(&render_area);
        self.render_pending_chunks(&render_area, &mut loaded_chunks);

        ServerChunkChanges {
            loaded_chunks,
            unloaded_chunks,
        }
    }

    pub fn get_chunk_at(&self, chunk_pos: &ChunkPos) -> Option<Arc<Chunk>> {
        self.chunks.get(&chunk_pos).cloned()
    }

    fn evict_chunks_outside_render_area(&mut self, render_area: &HashSet<ChunkPos>, unloaded_chunks: &mut Vec<ChunkPos>) {
        let chunks: Vec<ChunkPos> = self.chunks.keys().copied().collect();
        for chunk in chunks {
            if !chunk_in_render_area(render_area, chunk) {
                self.chunks.remove(&chunk);
                unloaded_chunks.push(chunk);
            }
        }
    }

    fn request_pending_chunks(&mut self, render_area: &HashSet<ChunkPos>) {
        let mut chunk_world_positions: HashSet<(i32, i32)> = HashSet::new();
        for chunk_pos in render_area {
            chunk_world_positions.insert((chunk_pos.x, chunk_pos.z));
        }
        for (chunk_x, chunk_z) in chunk_world_positions {
            // Still need to change this, to only check if certain area is not there, not if the whole column is not there.
            let any_loaded = (TERRAIN_MIN_CY..=TERRAIN_MAX_CY).any(|cy| self.chunks.contains_key(&ChunkPos::new(chunk_x, cy, chunk_z)));
            if !any_loaded && !self.generator.is_pending(chunk_x, chunk_z) {
                self.generator.request(chunk_x, chunk_z);
            }
        }
    }

    fn render_pending_chunks(&mut self, render_area: &HashSet<ChunkPos>, loaded_chunks: &mut Vec<ChunkPos>) {
        for chunk_column in self.generator.receive() {
            for (i, chunk) in chunk_column.chunks.into_iter().enumerate() {
                let chunk_y = TERRAIN_MIN_CY + i as i32;
                let chunk_pos = ChunkPos::new(chunk_column.chunk_x, chunk_y, chunk_column.chunk_z);
                if !chunk_in_render_area(render_area, chunk_pos) {
                    continue;
                }
                loaded_chunks.push(chunk_pos);
                self.chunks.insert(chunk_pos, Arc::new(chunk));
            }
        }
    }

    pub fn block_solid_at(&self, world_x: i32, world_y: i32, world_z: i32) -> bool {
        let (chunk_pos, local_x, local_y, local_z) = convert_world_coordinates_to_chunk_coordinates(world_x, world_y, world_z);
        match self.chunks.get(&chunk_pos) {
            Some(chunk) => chunk.get_block_at(local_x, local_y, local_z).is_solid(),
            None => false,
        }
    }

    #[allow(dead_code)]
    /// Direct cube-space block read.
    pub fn get_block_at(&self, world_x: i32, world_y: i32, world_z: i32) -> BlockType {
        let (chunk_pos, local_x, local_y, local_z) = convert_world_coordinates_to_chunk_coordinates(world_x, world_y, world_z);
        match self.chunks.get(&chunk_pos) {
            Some(chunk) => chunk.get_block_at(local_x, local_y, local_z),
            None => BlockType::Air,
        }
    }

    #[allow(dead_code)]
    /// Direct cube-space block write.
    pub fn set_block_at(&mut self, world_x: i32, world_y: i32, world_z: i32, block: BlockType) -> bool {
        let (chunk_pos, local_x, local_y, local_z) = convert_world_coordinates_to_chunk_coordinates(world_x, world_y, world_z);
        match self.chunks.get_mut(&chunk_pos) {
            Some(chunk) => {
                Arc::make_mut(chunk).set_block_at(local_x, local_y, local_z, block);
                true
            }
            None => false,
        }
    }

    pub fn chunk_positions(&self) -> impl Iterator<Item = ChunkPos> + '_ {
        self.chunks.keys().copied()
    }
}

pub fn calculate_render_area(player_position: DVec3) -> HashSet<ChunkPos> {
    let (active_chunk, _, _, _) = world_to_chunk_local(player_position);
    let mut target_chunks: HashSet<ChunkPos> = HashSet::new();
    if RENDER_DISTANCE >= 0 {
        for dz in -RENDER_DISTANCE..=RENDER_DISTANCE {
            for dx in -RENDER_DISTANCE..=RENDER_DISTANCE {
                for dy in -RENDER_DISTANCE..=RENDER_DISTANCE {
                    let chunk_pos = active_chunk + ChunkPos { x: dx, y: dy, z: dz };
                    target_chunks.insert(chunk_pos);
                }
            }
        }
    }
    target_chunks
}

fn chunk_in_render_area(render_area: &HashSet<ChunkPos>, chunk_pos: ChunkPos) -> bool {
    render_area.contains(&chunk_pos)
}

fn convert_world_coordinates_to_chunk_coordinates(world_x: i32, world_y: i32, world_z: i32) -> (ChunkPos, usize, usize, usize) {
    let (chunk_pos, local_x, local_y, local_z) = world_to_chunk_local(DVec3::new(world_x as f64, world_y as f64, world_z as f64));
    (chunk_pos, local_x, local_y, local_z)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fully_loaded_column_is_not_rerequested() {}

    #[test]
    fn mid_generation_column_is_not_rerequested() {}

    #[test]
    fn chunk_finished_after_player_moved_away_is_not_inserted() {}

    #[test]
    fn previously_loaded_column_outside_render_distance_is_unloaded() {}
}
