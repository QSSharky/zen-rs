// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `_positionInBounds(axis, element, x, y,
// error)` — `src/zen/compact-mode/ZenCompactMode.mjs:945` (Q0993 — size
// 7): the STRICT-inequality band test on ONE axis (only the EXACT
// string "y" selects the y-band). Citation: ZenCompactMode.mjs:945 —
// the queue row Q0993 (own line, exact, no range). Pins from probe
// b339_probe.js PB1-PB10 (Node host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::compact_mode::position_in_bounds;

/// The witness rect (left, top, right, bottom) = [0, 0, 100, 50].
const RECT: (f64, f64, f64, f64) = (0.0, 0.0, 100.0, 50.0);

fn run_bounds(
    axis: Option<&str>,
    rect: (f64, f64, f64, f64),
    x: f64,
    y: f64,
    error: Option<f64>,
) -> bool {
    position_in_bounds(axis, rect, x, y, error)
}

/// The IN-TEST reference — an independent band model with explicit
/// comparisons (NaN fails every comparison in both languages).
fn ref_bounds(axis: Option<&str>, rect: (f64, f64, f64, f64), x: f64, y: f64, error: f64) -> bool {
    let (left, top, right, bottom) = rect;
    let axis = axis.unwrap_or("x");
    if axis == "y" {
        let low = top - error;
        let high = bottom + error;
        low < y && y < high
    } else {
        let low = left - error;
        let high = right + error;
        low < x && x < high
    }
}

#[test]
fn unit_main_behavior() {
    // PB1: the y-axis band with error 0 — y=25 strictly inside.
    assert!(run_bounds(Some("y"), RECT, 50.0, 25.0, Some(0.0)));
}

#[test]
fn unit_x_branch() {
    // PB4a/PB4b/PB4c: the x-branch — inside true; BOTH boundaries
    // false (STRICT <).
    assert!(run_bounds(Some("x"), RECT, 50.0, 0.0, Some(0.0)));
    assert!(!run_bounds(Some("x"), RECT, 0.0, 0.0, Some(0.0)));
    assert!(!run_bounds(Some("x"), RECT, 100.0, 0.0, Some(0.0)));
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the witness domain.
    let cases: Vec<(Option<&str>, (f64, f64, f64, f64), f64, f64, f64)> = vec![
        (Some("y"), RECT, 50.0, 25.0, 0.0),
        (Some("y"), RECT, 50.0, 0.0, 0.0),
        (Some("y"), RECT, 50.0, 50.0, 0.0),
        (Some("x"), RECT, 50.0, 0.0, 0.0),
        (Some("Y"), RECT, 200.0, 25.0, 0.0),
        (Some("z"), RECT, 50.0, 999.0, 0.0),
        (Some("y"), RECT, 0.0, -3.0, 7.0),
        (Some("y"), RECT, 0.0, -8.0, 7.0),
        (Some("y"), RECT, 0.0, 3.0, -5.0),
        (Some("y"), RECT, 0.0, 10.0, -5.0),
        (Some("y"), RECT, 0.0, f64::NAN, 0.0),
        (Some("x"), RECT, f64::NAN, 0.0, 0.0),
        (Some("y"), (-100.0, -50.0, 0.0, 0.0), 0.0, -25.0, 0.0),
        (Some("x"), RECT, 50.0, f64::NAN, 0.0),
    ];
    for (axis, rect, x, y, error) in cases {
        let expected = ref_bounds(axis, rect, x, y, error);
        let res = run_bounds(axis, rect, x, y, Some(error));
        assert_eq!(res, expected, "case {:?}", (axis, x, y, error));
    }
}

#[test]
fn edge_strict_boundaries() {
    // PB2/PB3: y == top and y == bottom are BOTH outside (STRICT <).
    assert!(!run_bounds(Some("y"), RECT, 50.0, 0.0, Some(0.0)));
    assert!(!run_bounds(Some("y"), RECT, 50.0, 50.0, Some(0.0)));
}

#[test]
fn edge_axis_exact_match_only() {
    // PB5a/PB5b: ONLY the exact string "y" selects the y-branch — "Y"
    // (uppercase) and "z" fall to the x-branch (the y value is NEVER
    // read there).
    assert!(!run_bounds(Some("Y"), RECT, 200.0, 25.0, Some(0.0)));
    assert!(run_bounds(Some("z"), RECT, 50.0, 999.0, Some(0.0)));
}

#[test]
fn edge_error_band() {
    // PB6a/PB6b: the call-site error=7 (:881) — the band widens:
    // y=-3 inside [-7, 57); y=-8 outside.
    assert!(run_bounds(Some("y"), RECT, 0.0, -3.0, Some(7.0)));
    assert!(!run_bounds(Some("y"), RECT, 0.0, -8.0, Some(7.0)));
}

#[test]
fn edge_negative_error() {
    // PB7a/PB7b: a NEGATIVE error shrinks the band (total arithmetic —
    // no guard): y=3 outside [5, 45); y=10 inside.
    assert!(!run_bounds(Some("y"), RECT, 0.0, 3.0, Some(-5.0)));
    assert!(run_bounds(Some("y"), RECT, 0.0, 10.0, Some(-5.0)));
}

#[test]
fn edge_nan_coordinates() {
    // PB8a/PB8b: a NaN coordinate fails every comparison -> false on
    // BOTH branches (JS and Rust agree).
    assert!(!run_bounds(Some("y"), RECT, 0.0, f64::NAN, Some(0.0)));
    assert!(!run_bounds(Some("x"), RECT, f64::NAN, 0.0, Some(0.0)));
}

#[test]
fn edge_negative_rect() {
    // PB9: a fully negative rect — the y-band [-50, 0) holds -25.
    assert!(run_bounds(
        Some("y"),
        (-100.0, -50.0, 0.0, 0.0),
        0.0,
        -25.0,
        Some(0.0)
    ));
}

#[test]
fn unit_port_side_defaults() {
    // PB10: the axis default "x" — the y value is NEVER read in the
    // x-branch (a NaN y cannot poison the answer). The error default 0
    // keeps the band strict: x=0.0 IS the left boundary -> false — and
    // the same call through the y-axis would answer true (y=25 inside),
    // so the single assertion proves BOTH defaults at once.
    assert!(run_bounds(None, RECT, 50.0, f64::NAN, None));
    assert!(!run_bounds(None, RECT, 0.0, 25.0, None));
    // Cross-witness: axis Some("y") + the same boundary y=0.0 -> false.
    assert!(!run_bounds(Some("y"), RECT, 50.0, 0.0, None));
}
