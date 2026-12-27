use super::chunk::ChunkLookup;
use glam::{IVec3, Vec3};
use std::ops::RangeInclusive;

const CONTACT_TOLERANCE: f32 = 1e-3;
pub const STANDING_HEIGHT: f32 = 1.8;
const REACH: f32 = 4.5;
pub const CROUCHING_HEIGHT: f32 = 1.5;

/// Keeps pitch just short of ±90° so forward/right never go parallel to WORLD_UP.
const PITCH_LIMIT: f32 = 1.5533; // ~89 degrees

#[derive(PartialEq)]
pub struct Body {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub height: f32,
    pub reach: f32,
    pub half_width: f32,
    pub forward: Vec3,
    pub right: Vec3,
    pub velocity: Vec3,
    pub on_ground: bool,
}

impl Body {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Body {
        Body {
            x: 0.0,
            y: 90.0,
            z: 0.0,
            height: STANDING_HEIGHT,
            reach: REACH,
            half_width: 0.3,
            forward: Vec3::ZERO,
            right: Vec3::ZERO,
            velocity: Vec3::ZERO,
            on_ground: true,
        }
    }
    pub fn world_position(&self) -> Vec3 {
        Vec3::new(self.x, self.y, self.z)
    }

    pub fn move_along(&mut self, axis: Axis, distance: f32) {
        match axis {
            Axis::X => self.x += distance,
            Axis::Y => self.y += distance,
            Axis::Z => self.z += distance,
        }
    }

    pub fn compute_clipped_distance(&self, axis: Axis, distance: f32, world: &impl ChunkLookup) -> f32 {
        if distance > 0.0 {
            self.compute_clipped_positive_distance(axis, distance, world)
        } else if distance < 0.0 {
            self.compute_clipped_negative_distance(axis, distance, world)
        } else {
            0.0
        }
    }

    fn compute_clipped_positive_distance(&self, axis: Axis, distance: f32, world: &impl ChunkLookup) -> f32 {
        let leading_face = self.compute_box_max()[axis.index()];
        let mut layer = (leading_face - CONTACT_TOLERANCE).ceil() as i32;
        while (layer as f32) < leading_face + distance {
            if self.is_layer_solid(axis, layer, world) {
                return layer as f32 - leading_face;
            }
            layer += 1;
        }
        distance
    }

    fn compute_clipped_negative_distance(&self, axis: Axis, distance: f32, world: &impl ChunkLookup) -> f32 {
        let leading_face = self.compute_box_min()[axis.index()];
        let mut layer = (leading_face + CONTACT_TOLERANCE).floor() as i32 - 1;
        while ((layer + 1) as f32) > leading_face + distance {
            if self.is_layer_solid(axis, layer, world) {
                return (layer + 1) as f32 - leading_face;
            }
            layer -= 1;
        }
        distance
    }

    pub fn block_overlaps_body(&self, block_position: IVec3) -> bool {
        let block_position = block_position.as_vec3();
        let player_body_max = self.compute_box_max();
        let player_body_min = self.compute_box_min();
        if player_body_min.x + CONTACT_TOLERANCE < block_position.x + 1.0 && block_position.x < player_body_max.x - CONTACT_TOLERANCE {
            if player_body_min.y + CONTACT_TOLERANCE < block_position.y + 1.0 && block_position.y < player_body_max.y - CONTACT_TOLERANCE {
                if player_body_min.z + CONTACT_TOLERANCE < block_position.z + 1.0 && block_position.z < player_body_max.z - CONTACT_TOLERANCE {
                    return true;
                }
            }
        }
        false
    }

    fn is_layer_solid(&self, axis: Axis, layer: i32, world: &impl ChunkLookup) -> bool {
        let min = self.compute_box_min();
        let max = self.compute_box_max();
        let [first, second] = axis.compute_other_indices();
        for first_block in compute_block_span(min[first], max[first]) {
            for second_block in compute_block_span(min[second], max[second]) {
                let mut block = [0; 3];
                block[axis.index()] = layer;
                block[first] = first_block;
                block[second] = second_block;
                if world.block_solid_at(block[0], block[1], block[2]) {
                    return true;
                }
            }
        }
        false
    }

    pub fn has_drop_below(&self, offset_x: f32, offset_z: f32, depth: f32, world: &impl ChunkLookup) -> bool {
        let min = self.compute_box_min();
        let max = self.compute_box_max();
        for block_x in compute_block_span(min.x + offset_x, max.x + offset_x) {
            for block_y in compute_block_span(min.y - depth, min.y) {
                for block_z in compute_block_span(min.z + offset_z, max.z + offset_z) {
                    if world.block_solid_at(block_x, block_y, block_z) {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn compute_box_min(&self) -> Vec3 {
        Vec3::new(self.x - self.half_width, self.y, self.z - self.half_width)
    }

    fn compute_box_max(&self) -> Vec3 {
        Vec3::new(self.x + self.half_width, self.y + self.height, self.z + self.half_width)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    pub fn index(self) -> usize {
        self as usize
    }

    fn compute_other_indices(self) -> [usize; 2] {
        match self {
            Axis::X => [1, 2],
            Axis::Y => [0, 2],
            Axis::Z => [0, 1],
        }
    }
}

fn compute_block_span(min: f32, max: f32) -> RangeInclusive<i32> {
    (min + CONTACT_TOLERANCE).floor() as i32..=(max - CONTACT_TOLERANCE).ceil() as i32 - 1
}

pub struct Orientation {
    pub yaw: f32,
    pub pitch: f32,
}

impl Orientation {
    /// Turn left/right around world-up.
    pub fn rotate_yaw(&mut self, body: &mut Body, delta: f32) {
        self.yaw -= delta;
        self.update_look_vectors(body);
    }

    /// Look up/down, clamped to ±~89° so the camera can't flip over.
    pub fn rotate_pitch(&mut self, body: &mut Body, delta: f32) {
        self.pitch = (self.pitch + delta).clamp(-PITCH_LIMIT, PITCH_LIMIT);
        self.update_look_vectors(body);
    }

    /// Compute the player's forward and right direction vectors from the current yaw
    /// and pitch angles.
    pub fn update_look_vectors(&self, body: &mut Body) {
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        let (sin_pitch, cos_pitch) = self.pitch.sin_cos();
        body.forward = Vec3::new(cos_yaw * cos_pitch, sin_pitch, sin_yaw * cos_pitch).normalize();
        body.right = body.forward.cross(super::WORLD_UP_VECTOR).normalize();
    }
}
