use glam::{Mat4, Vec3};
use std::f32::consts::PI;

const WALK_DISTANCE_SCALE: f32 = 0.6;
const MAX_AMPLITUDE: f32 = 0.1;
const AMPLITUDE_PER_SPEED: f32 = 0.05;
const AMPLITUDE_EASING_PER_TICK: f32 = 0.1565672;
const WALK_DISTANCE_PERIOD: f32 = 2.0;
const SIDEWAYS_SCALE: f32 = 0.5;
const ROLL_DEGREES_PER_AMPLITUDE: f32 = 3.0;
const PITCH_DEGREES_PER_AMPLITUDE: f32 = 5.0;
const PITCH_PHASE_OFFSET: f32 = 0.2;

#[derive(Default)]
pub struct ViewBob {
    walk_distance: f32,
    previous_walk_distance: f32,
    amplitude: f32,
    previous_amplitude: f32,
}

impl ViewBob {
    pub fn update(&mut self, horizontal_step: f32, horizontal_speed: f32, on_ground: bool) {
        self.previous_walk_distance = self.walk_distance;
        self.previous_amplitude = self.amplitude;
        self.walk_distance += horizontal_step * WALK_DISTANCE_SCALE;
        self.update_walk_distance_wrap();
        let target = compute_target_amplitude(horizontal_speed, on_ground);
        self.amplitude += (target - self.amplitude) * AMPLITUDE_EASING_PER_TICK;
    }

    fn update_walk_distance_wrap(&mut self) {
        let whole_periods = (self.walk_distance / WALK_DISTANCE_PERIOD).floor() * WALK_DISTANCE_PERIOD;
        self.walk_distance -= whole_periods;
        self.previous_walk_distance -= whole_periods;
    }

    pub fn compute_interpolated_walk_distance(&self, progress_from_previous_to_current_tick: f32) -> f32 {
        self.previous_walk_distance + (self.walk_distance - self.previous_walk_distance) * progress_from_previous_to_current_tick
    }

    pub fn compute_view_transform(&self, progress_from_previous_to_current_tick: f32) -> Mat4 {
        let phase = -self.compute_interpolated_walk_distance(progress_from_previous_to_current_tick) * PI;
        let amplitude = self.compute_interpolated_amplitude(progress_from_previous_to_current_tick);
        let sideways = phase.sin() * amplitude * SIDEWAYS_SCALE;
        let downward = (phase.cos() * amplitude).abs();
        let roll_degrees = phase.sin() * amplitude * ROLL_DEGREES_PER_AMPLITUDE;
        let pitch_degrees = ((phase - PITCH_PHASE_OFFSET).cos() * amplitude).abs() * PITCH_DEGREES_PER_AMPLITUDE;
        Mat4::from_translation(Vec3::new(sideways, -downward, 0.0))
            * Mat4::from_rotation_z(roll_degrees.to_radians())
            * Mat4::from_rotation_x(pitch_degrees.to_radians())
    }

    pub fn compute_interpolated_amplitude(&self, progress_from_previous_to_current_tick: f32) -> f32 {
        self.previous_amplitude + (self.amplitude - self.previous_amplitude) * progress_from_previous_to_current_tick
    }
}

fn compute_target_amplitude(horizontal_speed: f32, on_ground: bool) -> f32 {
    if on_ground {
        (horizontal_speed * AMPLITUDE_PER_SPEED).min(MAX_AMPLITUDE)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SETTLE_TICKS: usize = 120;
    const TICKS_PER_REFERENCE_TICK: usize = 3;
    const WALKING_STEP: f32 = 0.072;
    const WALKING_SPEED: f32 = 2.36;
    const AMPLITUDE_TOLERANCE: f32 = 1e-4;
    const AMPLITUDE_AFTER_ONE_REFERENCE_TICK: f32 = 0.04;
    const LONG_WALK_TICKS: usize = 100_000;
    const WALK_DISTANCE_TOLERANCE: f32 = 1e-4;

    fn update_ticks(view_bob: &mut ViewBob, on_ground: bool, ticks: usize) {
        for _ in 0..ticks {
            view_bob.update(WALKING_STEP, WALKING_SPEED, on_ground);
        }
    }

    fn assert_amplitude(view_bob: &ViewBob, expected: f32) {
        assert!(
            (view_bob.amplitude - expected).abs() <= AMPLITUDE_TOLERANCE,
            "expected amplitude {expected}, got {}",
            view_bob.amplitude
        );
    }

    #[test]
    fn walking_bob_settles_at_max_amplitude() {
        let mut view_bob = ViewBob::default();
        update_ticks(&mut view_bob, true, SETTLE_TICKS);
        assert_amplitude(&view_bob, MAX_AMPLITUDE);
    }

    #[test]
    fn one_reference_tick_of_walking_closes_forty_percent_of_the_gap() {
        let mut view_bob = ViewBob::default();
        update_ticks(&mut view_bob, true, TICKS_PER_REFERENCE_TICK);
        assert_amplitude(&view_bob, AMPLITUDE_AFTER_ONE_REFERENCE_TICK);
    }

    #[test]
    fn walk_distance_stays_within_one_period_on_long_walk() {
        let mut view_bob = ViewBob::default();
        update_ticks(&mut view_bob, true, LONG_WALK_TICKS);
        assert!(view_bob.walk_distance < WALK_DISTANCE_PERIOD);
    }

    #[test]
    fn wrapping_keeps_one_tick_of_walk_distance_between_previous_and_current() {
        let mut view_bob = ViewBob::default();
        update_ticks(&mut view_bob, true, LONG_WALK_TICKS);
        let advance = view_bob.walk_distance - view_bob.previous_walk_distance;
        assert!((advance - WALKING_STEP * WALK_DISTANCE_SCALE).abs() <= WALK_DISTANCE_TOLERANCE);
    }

    #[test]
    fn standing_still_leaves_view_untouched() {
        assert_eq!(ViewBob::default().compute_view_transform(0.0), Mat4::IDENTITY);
    }

    #[test]
    fn airborne_bob_fades_to_zero() {
        let mut view_bob = ViewBob::default();
        update_ticks(&mut view_bob, true, SETTLE_TICKS);
        update_ticks(&mut view_bob, false, SETTLE_TICKS);
        assert_amplitude(&view_bob, 0.0);
    }
}
