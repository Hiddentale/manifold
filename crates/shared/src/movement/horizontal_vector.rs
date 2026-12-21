use glam::{Vec2, Vec3};
use std::ops::{Add, Mul};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HorizontalVector {
    pub x: f32,
    pub z: f32,
}

impl HorizontalVector {
    pub fn new(x: f32, z: f32) -> HorizontalVector {
        HorizontalVector { x, z }
    }

    pub fn of(vector: Vec3) -> HorizontalVector {
        HorizontalVector::new(vector.x, vector.z)
    }

    pub fn extend(self, y: f32) -> Vec3 {
        Vec3::new(self.x, y, self.z)
    }

    pub fn length(self) -> f32 {
        self.to_planar().length()
    }

    pub fn length_squared(self) -> f32 {
        self.to_planar().length_squared()
    }

    pub fn normalize(self) -> HorizontalVector {
        HorizontalVector::from_planar(self.to_planar().normalize())
    }

    pub fn dot(self, other: HorizontalVector) -> f32 {
        self.to_planar().dot(other.to_planar())
    }

    fn to_planar(self) -> Vec2 {
        Vec2::new(self.x, self.z)
    }

    fn from_planar(planar: Vec2) -> HorizontalVector {
        HorizontalVector::new(planar.x, planar.y)
    }
}

impl Add for HorizontalVector {
    type Output = HorizontalVector;
    fn add(self, other: HorizontalVector) -> HorizontalVector {
        HorizontalVector::new(self.x + other.x, self.z + other.z)
    }
}

impl Mul<f32> for HorizontalVector {
    type Output = HorizontalVector;
    fn mul(self, scale: f32) -> HorizontalVector {
        HorizontalVector::new(self.x * scale, self.z * scale)
    }
}
