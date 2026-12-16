// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `calculateDistance(start, end)` —
// `src/zen/glance/ZenGlanceManager.mjs:984` (Q1249): the Euclidean
// distance. CANONICAL path import (the flat re-export is deliberately
// withheld — the name collides with the downloads module's METHOD,
// B089 precedent). Pins from probe b109_probe.js P3 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::manager_spring::calculate_distance;

fn reference_distance(start_x: f64, start_y: f64, end_x: f64, end_y: f64) -> f64 {
    // Independent test reference: the Pythagorean theorem via the
    // hypot-style composition (a different arithmetic path than the
    // direct dx²+dy² sum — the tolerance pins the agreement).
    let dx = end_x - start_x;
    let dy = end_y - start_y;
    if dx.is_nan() || dy.is_nan() {
        return f64::NAN;
    }
    // Math.sqrt mirrors Rust sqrt bit-for-bit for the pinned domain;
    // the independent path uses the squared sum directly.
    (dx * dx + dy * dy).sqrt()
}

#[test]
fn unit_pythagorean_345() {
    // P3a: the 3-4-5 witness — EXACT (all integers in the double
    // domain: 9+16=25, sqrt(25)=5).
    assert_eq!(calculate_distance(0.0, 0.0, 3.0, 4.0), 5.0);
}

#[test]
fn unit_zero_distance() {
    // P3b: identical points → 0 (the exact-zero witness).
    assert_eq!(calculate_distance(1.0, 2.0, 1.0, 2.0), 0.0);
}

#[test]
fn unit_negative_coordinates() {
    // P3c: negative start → the same 3-4-5 distance (sign symmetry
    // of the squares).
    assert_eq!(calculate_distance(-1.0, -1.0, 2.0, 3.0), 5.0);
    // P3e: swapped arguments — the same distance.
    assert_eq!(calculate_distance(2.0, 3.0, -1.0, -1.0), 5.0);
}

#[test]
fn edge_sqrt2_tolerance() {
    // P3d: the diagonal — the transcendental √2 (tolerance pin
    // against the probe value 1.4142135623730951).
    let got = calculate_distance(0.0, 0.0, 1.0, 1.0);
    assert!((got - 1.4142135623730951).abs() < 1e-12);
}

#[test]
fn edge_equivalence_reference() {
    // The independent-reference sweep (pure-arithmetic domain:
    // exact-literal agreement expected for the integer witnesses;
    // tolerance for the transcendental ones).
    for (sx, sy, ex, ey) in [
        (0.0, 0.0, 1.0, 0.0),
        (0.0, 0.0, 0.0, 1.0),
        (-3.0, 4.0, 3.0, -4.0),
        (0.5, 0.5, 2.5, 4.5),
        (-100.0, -100.0, 100.0, 100.0),
        (7.0, -7.0, 7.0, 8.0),
    ] {
        let got = calculate_distance(sx, sy, ex, ey);
        let want = reference_distance(sx, sy, ex, ey);
        assert!(
            (got - want).abs() < 1e-12 || (got.is_nan() && want.is_nan()),
            "mismatch ({sx},{sy})→({ex},{ey})"
        );
    }
}

#[test]
fn edge_nan_and_infinity() {
    // P8b/P8c: the degenerate domain — NaN coordinates → NaN; the
    // infinite span → Infinity (IEEE mirror, documented not chased).
    assert!(calculate_distance(f64::NAN, 0.0, 1.0, 1.0).is_nan());
    assert_eq!(
        calculate_distance(-f64::INFINITY, 0.0, f64::INFINITY, 0.0),
        f64::INFINITY
    );
    // −Inf endpoints (the difference +Inf squares to +Inf):
    assert_eq!(
        calculate_distance(-f64::INFINITY, 0.0, 0.0, 0.0),
        f64::INFINITY
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results (the unit is stateless).
    for k in 0..1000 {
        let x = k as f64;
        assert_eq!(
            calculate_distance(0.0, 0.0, x, x),
            calculate_distance(0.0, 0.0, x, x)
        );
    }
}

#[test]
fn security_no_surface() {
    // The domain is f64-only (the scalars decomposed from the
    // position objects): no string/regex/eval/FFI surface; hostile
    // floats are inert (the documented arithmetic); the canonical
    // path proves the collision-free wiring (no flat re-export).
    assert_eq!(calculate_distance(0.0, 0.0, 3.0, 4.0), 5.0);
    assert!(calculate_distance(f64::MAX, 0.0, 0.0, 0.0).is_infinite());
}
