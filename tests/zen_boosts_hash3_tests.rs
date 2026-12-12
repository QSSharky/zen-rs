// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::{hash2, hash3};

fn reference_hash3(px: f64, py: f64, offset: f64) -> f64 {
    // Independent test reference for the original GLSL
    // `fract(sin(dot(p, vec2(12.9898 + offset, 78.233 - offset))) * 43758.5453123)`
    // with `fract(x) = x - floor(x)`; the offset shifts the two dot constants
    // in opposite directions.
    let ka = 12.9898 + offset;
    let kb = 78.233 - offset;
    let s = (px * ka + py * kb).sin() * 43758.5453123;
    s - s.floor()
}

fn same_f64(x: f64, y: f64) -> bool {
    // IEEE-754 comparison tolerant to NaN (NaN != NaN); no panic.
    (x.is_nan() && y.is_nan()) || x == y
}

#[test]
fn unit_known_values_agree_with_reference() {
    // The origin path pins exactly: dot = 0, sin(0) = 0, fract(0) = 0.
    assert_eq!(hash3(0.0, 0.0, 0.0), 0.0);
    assert_eq!(hash3(0.0, 0.0, 7.5), 0.0);
    for (px, py, offset) in [
        (1.0, 0.0, 0.0),
        (0.0, 1.0, 1.0),
        (1.0, 1.0, -2.5),
        (-1.0, 2.0, 0.25),
        (0.5, -0.25, 100.0),
    ] {
        assert!(
            same_f64(hash3(px, py, offset), reference_hash3(px, py, offset)),
            "mismatch for ({px}, {py}, {offset})"
        );
    }
}

#[test]
fn unit_zero_offset_collapses_to_hash2() {
    // Independent cross-unit equivalence: with offset = 0 the shifted
    // constants reduce to the hash2 constants (`12.9898 + 0`, `78.233 - 0`),
    // so hash3(px, py, 0.0) must equal hash2(px, py) — both units model the
    // same GLSL family, pinned here as a mutual contract.
    for (px, py) in [
        (1.0, 0.0),
        (0.0, 1.0),
        (1.0, 1.0),
        (-1.0, 2.0),
        (0.5, -0.25),
    ] {
        assert_eq!(hash3(px, py, 0.0), hash2(px, py));
    }
}

#[test]
fn edge_special_floats_no_panic() {
    // NaN/Infinity propagate through IEEE-754 arithmetic; no panic, no trap.
    assert!(hash3(f64::NAN, 1.0, 0.0).is_nan());
    assert!(hash3(1.0, f64::NAN, 0.0).is_nan());
    assert!(hash3(1.0, 0.0, f64::NAN).is_nan());
    // sin(inf) is NaN in IEEE-754, so the whole expression is NaN.
    assert!(hash3(f64::INFINITY, 0.0, 1.0).is_nan());
    // Extreme finite inputs: no panic; results pinned against the reference.
    assert!(same_f64(
        hash3(f64::MAX, f64::MAX, f64::MAX),
        reference_hash3(f64::MAX, f64::MAX, f64::MAX)
    ));
    assert!(same_f64(
        hash3(f64::MIN, f64::MIN, f64::MIN),
        reference_hash3(f64::MIN, f64::MIN, f64::MIN)
    ));
}

#[test]
fn edge_fract_range_contract() {
    // GLSL `fract(x) = x - floor(x)` maps any finite x to [0, 1); when the
    // dot overflows or sin returns NaN the result is NaN — both outcomes are
    // pinned against the reference; no panic path exists.
    for (px, py, offset) in [
        (0.0, 0.0, 0.0),
        (1.0, 1.0, 1.0),
        (-1.0, -1.0, -1.0),
        (2.0, 3.0, 0.5),
    ] {
        let r = hash3(px, py, offset);
        if r.is_nan() {
            assert!(reference_hash3(px, py, offset).is_nan());
        } else {
            assert!(r >= 0.0 && r < 1.0, "out of [0, 1): {r}");
        }
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cases: [(f64, f64, f64); 12] = [
        (0.0, 0.0, 0.0),
        (1.0, 0.0, 0.0),
        (0.0, 1.0, 1.0),
        (1.0, 1.0, -1.0),
        (-1.0, 2.0, 0.25),
        (0.5, -0.25, 100.0),
        (3.14159, 2.71828, -0.5),
        (1e10, -1e10, 1e10),
        (f64::NAN, 1.0, 0.0),
        (1.0, f64::INFINITY, 2.0),
        (f64::MAX, f64::MIN, f64::MAX),
        (f64::MIN, f64::MAX, f64::MIN),
    ];
    for (px, py, offset) in cases {
        assert!(
            same_f64(hash3(px, py, offset), reference_hash3(px, py, offset)),
            "mismatch for ({px}, {py}, {offset})"
        );
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // f64-only domain: `<script>`, `javascript:`, `; rm -rf /`,
    // `<script>alert(1)</script>` are not representable as inputs
    // (type-level guarantee); no DOM/FFI/command execution; hostile float
    // values (NaN/inf/max/min) produce IEEE-754 results without panic.
    assert!(hash3(f64::NAN, f64::NAN, f64::NAN).is_nan());
    assert!(same_f64(
        hash3(f64::MAX, f64::MIN, f64::MAX),
        reference_hash3(f64::MAX, f64::MIN, f64::MAX)
    ));
    assert_eq!(hash3(0.0, 0.0, 0.0), 0.0);
    // Determinism: a pure function gives the same result twice.
    assert_eq!(hash3(1.5, -2.5, 3.5), hash3(1.5, -2.5, 3.5));
}
