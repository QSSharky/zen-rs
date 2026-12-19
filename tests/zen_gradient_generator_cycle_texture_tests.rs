// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#cycleTexture(step)` —
// `src/zen/spaces/ZenGradientGenerator.mjs:579` (Q2413 — size 13):
// the texture-table hub (indexOf -1 quirk + JS % wraparound +
// the none-reset / falsy-fill + the two always-firing legs).
// Citation: ZenGradientGenerator.mjs:579 — the queue row Q2413
// (own line, exact, no range). Pins from probe b335_probe.js 34/34
// (Node host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::gradient_generator::{
    cycle_texture, TextureCycleState, K_GRAIN_DEFAULT, K_TEXTURES,
};
use std::cell::RefCell;

fn st(kind: Option<&str>, opacity: f64) -> TextureCycleState {
    TextureCycleState {
        current_texture_type: kind.map(str::to_string),
        current_texture: opacity,
    }
}

// CY1: the found index + step 1 → the next table entry; the
// truthy opacity KEEPS; both legs fire in order.
#[test]
fn cycle_next_entry() {
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let next = cycle_texture(
        1,
        st(Some("grain"), 0.5),
        || order.borrow_mut().push("h".to_string()),
        || order.borrow_mut().push("u".to_string()),
    );
    assert_eq!(next.current_texture_type.as_deref(), Some("sand"));
    assert_eq!(next.current_texture, 0.5);
    assert_eq!(
        order.borrow().clone(),
        vec!["h".to_string(), "u".to_string()]
    );
}

// CY2: the end wraparound (tweed + 1 → none) — the none-reset
// fires (the opacity → 0).
#[test]
fn cycle_end_wraparound() {
    let next = cycle_texture(1, st(Some("tweed"), 0.5), || {}, || {});
    assert_eq!(next.current_texture_type.as_deref(), Some("none"));
    assert_eq!(next.current_texture, 0.0);
}

// CY3: the indexOf NOT-FOUND quirk — the off-table member reads
// -1: («bogus» + 1) → (-1+1+5)%5 = 0 → none (+ the reset).
#[test]
fn cycle_index_minus_one() {
    let next = cycle_texture(1, st(Some("bogus"), 0.5), || {}, || {});
    assert_eq!(next.current_texture_type.as_deref(), Some("none"));
    assert_eq!(next.current_texture, 0.0);
}

// CY4: the start wraparound (none + (-1) → (0-1+5)%5 = 4 →
// tweed); the truthy opacity keeps.
#[test]
fn cycle_start_wraparound() {
    let next = cycle_texture(-1, st(Some("none"), 0.7), || {}, || {});
    assert_eq!(next.current_texture_type.as_deref(), Some("tweed"));
    assert_eq!(next.current_texture, 0.7);
}

// CY5: the falsy fill — the grain type + opacity 0 → the
// K_GRAIN_DEFAULT (0.625 — the expression VERBATIM).
#[test]
fn cycle_zero_fill() {
    let next = cycle_texture(1, st(Some("grain"), 0.0), || {}, || {});
    assert_eq!(next.current_texture, K_GRAIN_DEFAULT);
    assert_eq!(K_GRAIN_DEFAULT, 0.625);
}

// CY6: the NaN opacity — FALSY (!NaN) → the fill fires.
#[test]
fn cycle_nan_fill() {
    let next = cycle_texture(1, st(Some("grain"), f64::NAN), || {}, || {});
    assert_eq!(next.current_texture, K_GRAIN_DEFAULT);
}

// CY7: the negative opacity — TRUTHY → kept.
#[test]
fn cycle_negative_kept() {
    let next = cycle_texture(1, st(Some("grain"), -0.3), || {}, || {});
    assert_eq!(next.current_texture, -0.3);
}

// CY8: the none-reset — the branch excludes the fill (if/else-if
// exclusive — the opacity becomes 0, NOT the default).
#[test]
fn cycle_none_reset_excludes_fill() {
    let next = cycle_texture(1, st(Some("tweed"), 0.9), || {}, || {});
    assert_eq!(next.current_texture_type.as_deref(), Some("none"));
    assert_eq!(next.current_texture, 0.0);
}

// CY9: the out-of-range step — the JS % keeps the dividend sign:
// (0 + (-6) + 5) % 5 = -1 → the array read answers UNDEFINED
// (the None write); the truthy opacity keeps.
#[test]
fn cycle_out_of_range_undefined() {
    let next = cycle_texture(-6, st(Some("none"), 0.5), || {}, || {});
    assert_eq!(next.current_texture_type, None);
    assert_eq!(next.current_texture, 0.5);
}

// CY10: both legs ALWAYS fire (the state branches do not gate
// them).
#[test]
fn cycle_legs_always() {
    let order1: RefCell<Vec<String>> = RefCell::new(Vec::new());
    cycle_texture(
        1,
        st(Some("grain"), 0.5),
        || order1.borrow_mut().push("h".to_string()),
        || order1.borrow_mut().push("u".to_string()),
    );
    let order2: RefCell<Vec<String>> = RefCell::new(Vec::new());
    cycle_texture(
        -1,
        st(Some("none"), 0.0),
        || order2.borrow_mut().push("h".to_string()),
        || order2.borrow_mut().push("u".to_string()),
    );
    assert_eq!(
        order1.borrow().clone(),
        vec!["h".to_string(), "u".to_string()]
    );
    assert_eq!(
        order2.borrow().clone(),
        vec!["h".to_string(), "u".to_string()]
    );
}

// CY11: the zero step — the same type; the truthy opacity keeps.
#[test]
fn cycle_zero_step() {
    let next = cycle_texture(0, st(Some("denim"), 0.4), || {}, || {});
    assert_eq!(next.current_texture_type.as_deref(), Some("denim"));
    assert_eq!(next.current_texture, 0.4);
}

// CY12: the table constant VERBATIM — the five entries in order
// (the ported kTextures, :28).
#[test]
fn cycle_table_verbatim() {
    assert_eq!(K_TEXTURES, ["none", "grain", "sand", "denim", "tweed"]);
}
