// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#onTextureMouseMove(event)` —
// `src/zen/spaces/ZenGradientGenerator.mjs:602` (Q2415 — size 34):
// the angle pipeline (atan2 → degrees → negative wrap → /360 →
// 16-button quantisation → the === 1 top-wrap) + the none-type
// gate + the CHANGE legs (update FIRST, haptic SECOND). Citation:
// ZenGradientGenerator.mjs:602 — the queue row Q2415 (own line,
// exact, no range). Pins from probe b336_probe.js 30/30 (Node
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::gradient_generator::{on_texture_mouse_move, TexturePointerState};
use std::cell::RefCell;

// The rect (left, top, width, height) — the center (50, 50).
const R: (f64, f64, f64, f64) = (0.0, 0.0, 100.0, 100.0);

fn st(moved: bool, texture: f64, kind: Option<&str>) -> TexturePointerState {
    TexturePointerState {
        texture_moved: moved,
        current_texture: texture,
        current_texture_type: kind.map(str::to_string),
    }
}

// MM1: right of the center — atan2(0, 50) = 0 → 90 degrees →
// 0.25; the legs: update FIRST, haptic SECOND (the REVERSE of the
// B335 hub).
#[test]
fn move_right_angle_and_leg_order() {
    let seq: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let next = on_texture_mouse_move(
        st(false, 0.5, Some("grain")),
        100.0,
        50.0,
        R,
        || seq.borrow_mut().push("p".to_string()),
        || seq.borrow_mut().push("u".to_string()),
        || seq.borrow_mut().push("h".to_string()),
    );
    assert_eq!(next.current_texture, 0.25);
    assert!(next.texture_moved);
    assert_eq!(
        seq.borrow().clone(),
        vec!["p".to_string(), "u".to_string(), "h".to_string()]
    );
}

// MM2: the final EQUALS the previous — the legs SILENT (only
// prevent).
#[test]
fn move_equal_final_silent() {
    let seq: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let next = on_texture_mouse_move(
        st(false, 0.25, Some("grain")),
        100.0,
        50.0,
        R,
        || seq.borrow_mut().push("p".to_string()),
        || seq.borrow_mut().push("u".to_string()),
        || seq.borrow_mut().push("h".to_string()),
    );
    assert_eq!(next.current_texture, 0.25);
    assert_eq!(seq.borrow().clone(), vec!["p".to_string()]);
}

// MM3: upper-left of the center — atan2(-50, -50) = -135 → -45 →
// +360 → 315 → 0.875 (the negative wrap).
#[test]
fn move_negative_wrap() {
    let next = on_texture_mouse_move(
        st(false, 0.5, Some("grain")),
        0.0,
        0.0,
        R,
        || {},
        || {},
        || {},
    );
    assert_eq!(next.current_texture, 0.875);
}

// MM4: the none type + the final > 0 — the type becomes the
// kDefaultTexture literal ("grain").
#[test]
fn move_none_type_fills() {
    let next = on_texture_mouse_move(
        st(false, 0.5, Some("none")),
        0.0,
        0.0,
        R,
        || {},
        || {},
        || {},
    );
    assert_eq!(next.current_texture_type.as_deref(), Some("grain"));
}

// MM5: the === 1 wrap — the rotation -100 degrees → degrees -10 →
// 350 → round(15.56) = 16 → 1 → 0; the wrapped 0 is NOT > 0 — the
// none type stays.
#[test]
fn move_one_wraps_to_zero() {
    let d2r = std::f64::consts::PI / 180.0;
    let ang = -100.0 * d2r;
    let next = on_texture_mouse_move(
        st(false, 0.5, Some("none")),
        50.0 + 50.0 * ang.cos(),
        50.0 + 50.0 * ang.sin(),
        R,
        || {},
        || {},
        || {},
    );
    assert_eq!(next.current_texture, 0.0);
    assert_eq!(next.current_texture_type.as_deref(), Some("none"));
}

// MM6: the NaN input — NaN !== NaN is TRUE — the legs fire; the
// final is NaN.
#[test]
fn move_nan_input_legs_fire() {
    let seq: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let next = on_texture_mouse_move(
        st(false, 0.5, Some("grain")),
        f64::NAN,
        50.0,
        R,
        || seq.borrow_mut().push("p".to_string()),
        || seq.borrow_mut().push("u".to_string()),
        || seq.borrow_mut().push("h".to_string()),
    );
    assert!(next.current_texture.is_nan());
    assert_eq!(
        seq.borrow().clone(),
        vec!["p".to_string(), "u".to_string(), "h".to_string()]
    );
}

// MM7: the degrees exactly 0 (atan2(-50, 0) = -90) — the final 0;
// the none type NOT written (0 is not > 0); the legs by the change.
#[test]
fn move_zero_final() {
    let seq: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let next = on_texture_mouse_move(
        st(false, 0.5, Some("none")),
        50.0,
        0.0,
        R,
        || seq.borrow_mut().push("p".to_string()),
        || seq.borrow_mut().push("u".to_string()),
        || seq.borrow_mut().push("h".to_string()),
    );
    assert_eq!(next.current_texture, 0.0);
    assert_eq!(next.current_texture_type.as_deref(), Some("none"));
    assert_eq!(
        seq.borrow().clone(),
        vec!["p".to_string(), "u".to_string(), "h".to_string()]
    );
}

// MM8: the undefined type (None) — the === "none" comparison
// answers false — no write.
#[test]
fn move_undefined_type_kept() {
    let next = on_texture_mouse_move(st(false, 0.5, None), 0.0, 0.0, R, || {}, || {}, || {});
    assert_eq!(next.current_texture_type, None);
    assert_eq!(next.current_texture, 0.875);
}

// MM9: the sand type (not none) + the final > 0 — no write.
#[test]
fn move_sand_type_kept() {
    let next = on_texture_mouse_move(
        st(false, 0.5, Some("sand")),
        100.0,
        50.0,
        R,
        || {},
        || {},
        || {},
    );
    assert_eq!(next.current_texture_type.as_deref(), Some("sand"));
}

// MM10: preventDefault fires EXACTLY once (every call).
#[test]
fn move_prevent_once() {
    let n = RefCell::new(0u32);
    on_texture_mouse_move(
        st(false, 0.5, Some("grain")),
        100.0,
        50.0,
        R,
        || *n.borrow_mut() += 1,
        || {},
        || {},
    );
    assert_eq!(*n.borrow(), 1);
}

// MM11: moved=true written on EVERY call (even the equal-final).
#[test]
fn move_moved_every_call() {
    let next = on_texture_mouse_move(
        st(false, 0.25, Some("grain")),
        100.0,
        50.0,
        R,
        || {},
        || {},
        || {},
    );
    assert!(next.texture_moved);
}
