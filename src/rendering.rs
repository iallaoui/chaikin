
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
// Draw the curve between points.
pub fn draw_curve(points: &[Point]) {
    if points.len() == 1 {
        draw_circle(
            points[0].x,
            points[0].y,
            CONTROL_POINT_RADIUS,
            WHITE,
        );
        return;
    }

    for (start, end) in curve_segments(points) {
        draw_line(
            start.x,
            start.y,
            end.x,
            end.y,
            2.0,
            WHITE,
        );
    }
}

// Clear the screen and draw a new frame.
pub fn render_frame(control_points: &[Point], curve_points: &[Point]) {
    clear_background(BLACK);

    draw_curve(curve_points);
    draw_control_points(control_points);
}


