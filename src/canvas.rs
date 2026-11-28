use macroquad::prelude::{mouse_position, is_mouse_button_pressed, Conf, MouseButton};

use crate::algorithm::Point;

// Store the mouse button type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerButton {
    Left,
    Other,
}

// Configure the application window.
pub fn window_conf() -> Conf {
    Conf {
        window_title: "Chaikin Algorithm".to_string(),
        window_width: 1000,
        window_height: 700,
        window_resizable: true,
        ..Default::default()
    }
}

// Add a new point to the list.
pub fn add_control_point(points: &mut Vec<Point>, position: Point) {
    points.push(position);
}

// Accept only left clicks when animation is stopped.
pub fn apply_pointer_input(
    button: PointerButton,
    position: Point,
    points: &mut Vec<Point>,
    animation_running: bool,
) -> bool {
    if button != PointerButton::Left || animation_running {
        return false;
    }

    add_control_point(points, position);
    true
}
// Read mouse input from Macroquad.
pub fn handle_mouse_input(points: &mut Vec<Point>, animation_running: bool) {
    if is_mouse_button_pressed(MouseButton::Left) {
        let (x, y) = mouse_position();

        let position = Point { x, y };

        apply_pointer_input(
            PointerButton::Left,
            Point::new(x, y),
            points,
            animation_running,
        );
    }
}
