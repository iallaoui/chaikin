//! Keyboard control and application integration owned by Person 3.

use crate::{algorithm::Point, animation::AnimationState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppCommand {
    Enter,
    Escape,
}

/// Applies a keyboard command without requiring a live graphics context.
///
/// Enter with 0 points is a no-op and drawing stays enabled. One point remains
/// a point, two remain an original straight segment, and 3+ start animation.
/// Escape returns `false` so the window loop exits.
pub fn apply_command(
    _command: AppCommand,
    _control_points: &[Point],
    _state: &mut AnimationState,
) -> bool {
    todo!("Person 3: apply Enter and Escape state transitions")
}

/// Polls Macroquad keyboard state and forwards commands to `apply_command`.
pub fn handle_keyboard(
    _control_points: &[Point],
    _state: &mut AnimationState,
) -> bool {
    todo!("Person 3: poll Enter and Escape")
}

/// Runs the input, animation, and rendering loop.
pub async fn run() {
    todo!("Person 3: integrate all application modules")
}
