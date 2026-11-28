//! Pure Chaikin geometry owned by Person 1.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// Returns one corner-cutting step for an open curve.
///
/// For every adjacent pair `(P0, P1)`, the output contains:
/// `Q = 0.75 * P0 + 0.25 * P1` and `R = 0.25 * P0 + 0.75 * P1`.
/// Empty input stays empty, one point stays unchanged, and two points produce
/// two collinear quarter points. The UI separately preserves an original
/// two-point segment without animation.
pub fn chaikin_step(_points: &[Point]) -> Vec<Point> {
    todo!("Person 1: implement one Chaikin iteration")
}

/// Returns the original points at index 0 followed by each generated iteration.
pub fn generate_steps(_points: &[Point], _iterations: usize) -> Vec<Vec<Point>> {
    todo!("Person 1: generate all Chaikin iterations")
}
