use super::horizontal_vector::HorizontalVector;
use super::input::MovementInput;
use super::sneak;
use glam::Vec2;

const INPUT_SCALE: f32 = 0.98;

pub(super) fn compute_horizontal(input: &MovementInput, crouching: bool) -> HorizontalVector {
    let sneak_factor = sneak::compute_sneak_factor(crouching);
    let local = Vec2::new(input.strafe, input.forward).clamp_length_max(1.0) * INPUT_SCALE * sneak_factor;
    let corrected = compute_square_corrected(local);
    let forward = compute_yaw_forward(input.yaw);
    let right = HorizontalVector::new(-forward.z, forward.x);
    forward * corrected.y + right * corrected.x
}

pub(super) fn compute_yaw_forward(yaw: f32) -> HorizontalVector {
    let (sin_yaw, cos_yaw) = yaw.sin_cos();
    HorizontalVector::new(cos_yaw, sin_yaw)
}

fn compute_square_corrected(input: Vec2) -> Vec2 {
    let length = input.length();
    if length == 0.0 {
        return input;
    }
    let direction = input / length;
    let (smaller, larger) = (direction.x.abs().min(direction.y.abs()), direction.x.abs().max(direction.y.abs()));
    let distance_to_unit_square = (1.0 + (smaller / larger).powi(2)).sqrt();
    direction * (length * distance_to_unit_square).min(1.0)
}
