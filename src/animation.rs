//! Seven-step animation state owned by Person 3.

use crate::algorithm::Point;

pub const CHAIKIN_ITERATIONS: usize = 7;

#[derive(Default)]
pub struct AnimationState {
    pub steps: Vec<Vec<Point>>,
    pub current_step: usize,
    pub elapsed_seconds: f32,
    pub running: bool,
}

/// Creates an exact seven-step animation for three or more control points.
/// Zero, one, or two points remain visible but do not cycle.
pub fn start_animation(_points: &[Point]) -> AnimationState {
    todo!("Person 3: initialize the mandatory seven-step animation")
}

/// Advances through `0, 1, ..., 7, 0`, displaying step 7 before restarting.
pub fn update_animation(
    _state: &mut AnimationState,
    _delta_seconds: f32,
    _step_duration_seconds: f32,
) {
    todo!("Person 3: advance and restart the animation")
}

/// Returns `steps[current_step]`, or the preserved static input when idle.
pub fn current_points(_state: &AnimationState) -> &[Point] {
    todo!("Person 3: select the current point set")
}
