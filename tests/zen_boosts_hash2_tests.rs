// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::hash2;

fn reference_hash2(px: f64, py: f64) -> f64 {
    // Independent test reference for the original GLSL
    // `fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453123)` with
    // `fract(x) = x - floor(x)` and the dot product expanded stepwise.
    let dx = px * 12.9898;
    let dy = py * 78.233;
    let s = (dx + dy).sin() * 43758.5453123;
    s - s.floor()
}

fn same_f64(x: f64, y: f64) -> bool {
    // IEEE-754 comparison tolerant to NaN (NaN != NaN); no panic.
    (x.is_nan() && y.is_nan()) || x == y
}

#[test]
fn unit_known_values_agree_with_reference() {
    // The origin path pins exactly: dot = 0, sin(0) = 0, fract(0) = 0.
    assert_eq!(hash2(0.0, 0.0), 0.0);
    for (px, py) in [
        (1.0, 0.0),
        (0.0, 1.0),
        (1.0, 1.0),
        (-1.0, 2.0),
        (0.5, -0.25),
    ] {
        assert!(
            same_f64(hash2(px, py), reference_hash2(px, py)),
            "mismatch for ({px}, {py})"
        );
    }
}

#[test]
fn edge_special_floats_no_panic() {
    // NaN/Infinity propagate through IEEE-754 arithmetic; no panic, no trap.
    assert!(hash2(f64::NAN, 1.0).is_nan());
    assert!(hash2(1.0, f64::NAN).is_nan());
    // sin(inf) is NaN in IEEE-754, so the whole expression is NaN.
    assert!(hash2(f64::INFINITY, 0.0).is_nan());
    // Extreme finite inputs: the dot may overflow to inf, sin(inf) = NaN.
    assert!(same_f64(
        hash2(f64::MAX, f64::MAX),
        reference_hash2(f64::MAX, f64::MAX)
    ));
    assert!(same_f64(
        hash2(f64::MIN, f64::MIN),
        reference_hash2(f64::MIN, f64::MIN)
    ));
}

#[test]
fn edge_fract_range_contract() {
    // GLSL `fract(x) = x - floor(x)` maps any finite x to [0, 1); when the
    // dot overflows or sin returns NaN the result is NaN — both outcomes are
    // pinned against the reference; no panic path exists.
    for (px, py) in [
        (0.0, 0.0),
        (1.0, 1.0),
        (-1.0, -1.0),
        (2.0, 3.0),
        (1e300, -1e300),
    ] {
        let r = hash2(px, py);
        if r.is_nan() {
            assert!(reference_hash2(px, py).is_nan());
        } else {
            assert!(r >= 0.0 && r < 1.0, "out of [0, 1) for ({px}, {py}): {r}");
        }
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cases: [(f64, f64); 12] = [
        (0.0, 0.0),
        (1.0, 0.0),
        (0.0, 1.0),
        (1.0, 1.0),
        (-1.0, 2.0),
        (0.5, -0.25),
        (3.14159, 2.71828),
        (1e10, -1e10),
        (f64::NAN, 1.0),
        (1.0, f64::INFINITY),
        (f64::MAX, f64::MIN),
        (f64::MIN, f64::MAX),
    ];
    for (px, py) in cases {
        assert!(
            same_f64(hash2(px, py), reference_hash2(px, py)),
            "mismatch for ({px}, {py})"
        );
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // f64-only domain: `<script>`, `javascript:`, `; rm -rf /`,
    // `<script>alert(1)</script>` are not representable as inputs
    // (type-level guarantee); no DOM/FFI/command execution; hostile float
    // values (NaN/inf/max/min) produce IEEE-754 results without panic.
    assert!(hash2(f64::NAN, f64::NAN).is_nan());
    assert!(same_f64(
        hash2(f64::MAX, f64::MIN),
        reference_hash2(f64::MAX, f64::MIN)
    ));
    assert_eq!(hash2(0.0, 0.0), 0.0);
    // Determinism: a pure function gives the same result twice.
    assert_eq!(hash2(1.5, -2.5), hash2(1.5, -2.5));
}
