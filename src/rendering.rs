
use macroquad::prelude::*;

use crate::algorithm::Point;

// Small radius for control points.
pub const CONTROL_POINT_RADIUS: f32 = 4.0;

// Get all consecutive line segments.
pub fn curve_segments(points: &[Point]) -> Vec<(Point, Point)> {
    points
  9+      .windows(2)
        .map(|pair| (pair[0], pair[1]))
        .collect()
}
// Draw a circle for every control point.
pub fn draw_control_points(points: &[Point]) {
    for point in points {
        draw_circle(
            point.x,
            point.y,
            CONTROL_POINT_RADIUS,
            RED,
        );
    }
}


