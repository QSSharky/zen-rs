// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::hash1;

fn reference_hash1(n: f64) -> f64 {
    // Independent test reference for the original GLSL
    // `fract(sin(n) * 100000.0)` with `fract(x) = x - floor(x)`.
    let s = n.sin() * 100000.0;
    s - s.floor()
}

fn same_f64(x: f64, y: f64) -> bool {
    // IEEE-754 comparison tolerant to NaN (NaN != NaN); no panic.
    (x.is_nan() && y.is_nan()) || x == y
}

#[test]
fn unit_known_values_agree_with_reference() {
    // The sin(0) = 0 path pins exactly: scaled = 0, fract(0) = 0.
    assert_eq!(hash1(0.0), 0.0);
    for n in [0.5, 1.0, -1.0, 2.5, 3.14159, -2.71828, 100.0, -0.0] {
        assert!(same_f64(hash1(n), reference_hash1(n)), "mismatch for {n}");
    }
}

#[test]
fn edge_special_floats_no_panic() {
    // NaN/Infinity propagate through IEEE-754 arithmetic; no panic, no trap.
    assert!(hash1(f64::NAN).is_nan());
    // sin(inf) is NaN in IEEE-754, so the whole expression is NaN.
    assert!(hash1(f64::INFINITY).is_nan());
    assert!(hash1(f64::NEG_INFINITY).is_nan());
    // Extreme finite inputs: sin stays in [-1, 1], scaled stays finite.
    assert!(same_f64(hash1(f64::MAX), reference_hash1(f64::MAX)));
    assert!(same_f64(hash1(f64::MIN), reference_hash1(f64::MIN)));
}

#[test]
fn edge_fract_range_contract_for_finite_inputs() {
    // GLSL `fract(x) = x - floor(x)` maps finite x to [0, 1); sin is bounded
    // by 1, so every finite input lands in the unit interval. No panic path.
    for n in [
        0.0,
        1.0,
        -1.0,
        0.5,
        -0.5,
        1e300,
        -1e300,
        1e-300,
        f64::MAX,
        f64::MIN,
    ] {
        let r = hash1(n);
        assert!(!r.is_nan(), "NaN for {n}");
        assert!(r >= 0.0 && r < 1.0, "out of [0, 1) for {n}: {r}");
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cases: [f64; 12] = [
        0.0,
        1.0,
        -1.0,
        0.25,
        -0.25,
        3.14159265358979,
        1e10,
        -1e10,
        f64::NAN,
        f64::INFINITY,
        f64::MAX,
        f64::MIN,
    ];
    for n in cases {
        assert!(same_f64(hash1(n), reference_hash1(n)), "mismatch for {n}");
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // f64-only domain: `<script>`, `javascript:`, `; rm -rf /`,
    // `<script>alert(1)</script>` are not representable as inputs
    // (type-level guarantee); no DOM/FFI/command execution; hostile float
    // values (NaN/inf/max/min) produce IEEE-754 results without panic.
    assert!(hash1(f64::NAN).is_nan());
    assert!(same_f64(hash1(f64::MAX), reference_hash1(f64::MAX)));
    assert_eq!(hash1(0.0), 0.0);
    // Determinism: a pure function gives the same result twice.
    assert_eq!(hash1(1.2345), hash1(1.2345));
}
