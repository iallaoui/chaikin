# Chaikin Curve Animation — Rust

Starter scaffold for a step-by-step implementation of Chaikin's corner-cutting
algorithm using Rust, Macroquad, and Cargo's built-in test runner.

![Project-complete equal three-person work split](assets/chaikin-work-split-v3.png)

## Three-person work split

### Person 1 — Algorithm

Owns `src/algorithm.rs` and `tests/algorithm_tests.rs`.

1. Define `Point` and interpolation math.
2. Implement the 25% and 75% corner cuts.
3. Generate the initial shape plus seven iterations.
4. Handle zero, one, and two input points.

Test responsibility: exact coordinates, point counts, and edge cases.

### Person 2 — Input and drawing

Owns `src/canvas.rs`, `src/rendering.rs`, and `tests/canvas_tests.rs`.

1. Configure the Macroquad window.
2. Accept left-click control points and reject other mouse buttons.
3. Draw small circles around every selected control point.
4. Draw zero-, one-, two-, and many-point states safely.

Test responsibility: input guards and pure drawing-helper behavior.

### Person 3 — Animation and application

Owns `src/animation.rs`, `src/app.rs`, and `tests/animation_tests.rs`.

1. Apply Enter rules for exactly 0, 1, 2, and 3+ control points.
2. Close the window when Escape is pressed.
3. Animate steps 0 through 7 and then restart at step 0.
4. Integrate input, timing, and drawing.

Test responsibility: start guards, timing, and restart behavior.

### Shared wiring and review

`src/main.rs` and `src/lib.rs` are frozen shared wiring and do not belong to
Person 3's workload. Each person has exactly four implementation deliverables,
one owned test suite, and an effort target of approximately 4–5 hours. Everyone
reviews one other person's subsystem before integration.

## Shared contracts

- A point is `Point { x: f32, y: f32 }`.
- `chaikin_step` returns a new `Vec<Point>` and does not mutate its input.
- For an open curve with `N >= 2`, one step contains `2N - 2` points.
- The application always uses `CHAIKIN_ITERATIONS = 7`, displaying the
  original at step 0 and generated results at steps 1 through 7.
- The algorithm may process two points mathematically, but the UI displays the
  original two-point straight segment without animation.

## Requirement traceability

| Project requirement | Owner | Contract / acceptance test |
|---|---|---|
| Mandatory 25%/75% Chaikin corner cuts | Person 1 | `chaikin_step`; exact-coordinate test |
| Open-curve growth `N -> 2N - 2` | Person 1 | point-count test |
| Algorithm inputs of 0, 1, and 2 points are safe | Person 1 | combined edge-case test |
| Original plus exactly seven generated steps | Person 1 | generation test; `CHAIKIN_ITERATIONS` |
| Left mouse button places points | Person 2 | `apply_pointer_input`; idle-left-click test |
| Other mouse buttons do not place points | Person 2 | non-left-button test |
| Every selected point has a small visible circle | Person 2 | `CONTROL_POINT_RADIUS`; rendering test |
| One point is displayed alone | Person 2 | rendering-decision test |
| Two points display the original straight line | Person 2 | `curve_segments`; rendering-decision test |
| Enter with zero points does nothing and drawing remains possible | Person 3 | empty-Enter test |
| Enter with one or two points does not animate | Person 3 | static-input test |
| Enter with 3+ points starts the animation | Person 3 | start-and-cycle test |
| Animation displays `0 -> 1 -> ... -> 7 -> 0` repeatedly | Person 3 | timing/restart test |
| Escape quits the window | Person 3 | Escape test |

## Commands

```bash
cargo test
cargo run
```

Functions and tests are intentionally empty placeholders for their owners.
