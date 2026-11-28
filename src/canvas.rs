//! Window and mouse-input helpers owned by Person 2.

use macroquad::prelude::Conf;

use crate::algorithm::Point;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerButton {
    Left,
    Other,
}

/// Returns the Macroquad window configuration.
pub fn window_conf() -> Conf {
    todo!("Person 2: configure the canvas window")
}

/// Appends a selected position to the control points.
pub fn add_control_point(_points: &mut Vec<Point>, _position: Point) {
    todo!("Person 2: store a control point")
}

/// Applies one pointer event without requiring a live graphics context.
/// Returns `true` only when an idle left click adds a point.
pub fn apply_pointer_input(
    _button: PointerButton,
    _position: Point,
    _points: &mut Vec<Point>,
    _animation_running: bool,
) -> bool {
    todo!("Person 2: accept only idle left-button clicks")
}

/// Polls Macroquad and forwards pointer events to `apply_pointer_input`.
pub fn handle_mouse_input(_points: &mut Vec<Point>, _animation_running: bool) {
    todo!("Person 2: handle left-click input")
}
