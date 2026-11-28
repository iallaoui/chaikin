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
