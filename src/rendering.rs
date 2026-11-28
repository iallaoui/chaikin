//! Macroquad drawing helpers owned by Person 2.

use crate::algorithm::Point;

/// Small radius used to surround every selected control point.
pub const CONTROL_POINT_RADIUS: f32 = 4.0;

/// Returns consecutive line segments without requiring a graphics context.
/// Zero or one point produces no segments; two points produces exactly the
/// original straight segment; N points produces N - 1 segments.
pub fn curve_segments(_points: &[Point]) -> Vec<(Point, Point)> {
    todo!("Person 2: build consecutive curve segments")
}

/// Draws a small circle around every selected control point.
pub fn draw_control_points(_points: &[Point]) {
    todo!("Person 2: draw control-point circles")
}

/// Draws the current open curve or its one/two-point special case.
pub fn draw_curve(_points: &[Point]) {
    todo!("Person 2: draw lines between the current points")
}

/// Clears and redraws one complete application frame.
pub fn render_frame(_control_points: &[Point], _curve_points: &[Point]) {
    todo!("Person 2: render a complete frame")
}
