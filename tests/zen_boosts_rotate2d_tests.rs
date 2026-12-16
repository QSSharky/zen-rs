// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `rotate2D(angle)` —
// `src/zen/boosts/ZenZapDissolve.sys.mjs:75` (Q0625): the column-major
// `mat2(c, -s, s, c)` rotation matrix. Pins from probe b106_probe.js
// P2a-P2f (Node v24 host-language reimplementation; NOT original-code
// runs). The transcendental terms (sin/cos) are pinned formula-level
// against the independent reference + a cross-language tolerance
// against the probe values (the libm-level drift is host-side).
use rewritten_rust::zen::boosts::{rotate2_d, GlVec2, Mat2};

fn reference_rotate2_d(angle: f64) -> Mat2 {
    // Independent test reference for the original GLSL
    // `mat2(c, -s, s, c)` column-major layout (col0 = (c, -s),
    // col1 = (s, c); mRC = row R, column C).
    let s = angle.sin();
    let c = angle.cos();
    Mat2 {
        m00: c,
        m01: s,
        m10: -s,
        m11: c,
    }
}

fn same_f64(x: f64, y: f64) -> bool {
    // IEEE-754 comparison tolerant to NaN (NaN != NaN); no panic.
    (x.is_nan() && y.is_nan()) || x == y
}

fn same_mat(a: Mat2, b: Mat2) -> bool {
    same_f64(a.m00, b.m00)
        && same_f64(a.m01, b.m01)
        && same_f64(a.m10, b.m10)
        && same_f64(a.m11, b.m11)
}

#[test]
fn unit_zero_identity_with_neg_zero_sign() {
    // P2a/P2b: angle 0 → the identity values; the m10 term is the
    // NEGATIVE zero (the `-s` negation keeps the IEEE sign — the Rust
    // mirror preserves it; == would NOT catch the flip, to_bits does).
    let m = rotate2_d(0.0);
    assert_eq!(m.m00, 1.0);
    assert_eq!(m.m11, 1.0);
    assert!(!m.m01.is_sign_negative());
    assert!(m.m10.is_sign_negative());
    assert_eq!(m.m01.to_bits(), 0.0f64.to_bits());
    assert_eq!(m.m10.to_bits(), (-0.0f64).to_bits());
}

#[test]
fn unit_quarter_turn() {
    // P2c: π/2 → m01 = 1 and m10 = -1 (the sin extrema are exact);
    // the cos residue is the tiny transcendental value (probe
    // 6.123233995736766e-17 — bounded here; libm-level drift is
    // host-side).
    let m = rotate2_d(std::f64::consts::FRAC_PI_2);
    assert_eq!(m.m01, 1.0);
    assert_eq!(m.m10, -1.0);
    assert!(m.m00.abs() < 1e-15);
    assert!(m.m11.abs() < 1e-15);
    assert!(same_mat(
        m,
        reference_rotate2_d(std::f64::consts::FRAC_PI_2)
    ));
}

#[test]
fn unit_pi_half_turns() {
    // P2d: π → m00 = m11 = -1 (the cos extremum is exact); the sin
    // residue is tiny (probe 1.2246467991473532e-16).
    let m = rotate2_d(std::f64::consts::PI);
    assert_eq!(m.m00, -1.0);
    assert_eq!(m.m11, -1.0);
    assert!(m.m01.abs() < 1e-15);
    assert!(m.m10.abs() < 1e-15);
}

#[test]
fn edge_orientation_clockwise_convention() {
    // P2e: the base vector (1, 0) under a small positive angle lands
    // with a NEGATIVE y — the column-major mat2(c, -s, s, c) rotates
    // clockwise in the standard math orientation (convention recorded,
    // NOT fixed). The probe values pin the magnitude within the
    // cross-language libm tolerance.
    let r = rotate2_d(0.1).mul(GlVec2 { x: 1.0, y: 0.0 });
    assert!(r.y < 0.0);
    assert!(r.x > 0.0);
    assert!((r.x - 0.9950041652780257).abs() < 1e-12);
    assert!((r.y - -0.09983341664682815).abs() < 1e-12);
}

#[test]
fn edge_structure_m01_neg_m10() {
    // P2f: the structural invariants for an arbitrary angle.
    let m = rotate2_d(0.7);
    assert_eq!(m.m01, -m.m10);
    assert_eq!(m.m00, m.m11);
}

#[test]
fn edge_sign_symmetry_odd_sin_even_cos() {
    // The structural symmetry: negating the angle flips the sin terms
    // (m01/m10) and preserves the cos terms (m00/m11).
    let pos = rotate2_d(0.3);
    let neg = rotate2_d(-0.3);
    assert!(same_f64(neg.m01, -pos.m01));
    assert!(same_f64(neg.m10, -pos.m10));
    assert!(same_f64(neg.m00, pos.m00));
    assert!(same_f64(neg.m11, pos.m11));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    for angle in [
        0.0,
        0.1,
        -0.3,
        0.7,
        std::f64::consts::FRAC_PI_2,
        std::f64::consts::PI,
        6.28318,
        -6.28318,
        100.0,
    ] {
        assert!(
            same_mat(rotate2_d(angle), reference_rotate2_d(angle)),
            "mismatch for {angle}"
        );
    }
}

#[test]
fn purity_repeated_calls_identical_bits() {
    // 1000 repeated calls — identical BITS (the == would not catch a
    // -0.0 flip).
    for k in 0..1000 {
        let a = rotate2_d(k as f64 * 0.001);
        let b = rotate2_d(k as f64 * 0.001);
        assert_eq!(a.m00.to_bits(), b.m00.to_bits());
        assert_eq!(a.m01.to_bits(), b.m01.to_bits());
        assert_eq!(a.m10.to_bits(), b.m10.to_bits());
        assert_eq!(a.m11.to_bits(), b.m11.to_bits());
    }
}

#[test]
fn security_hostile_floats_no_panic() {
    // f64-only domain: no injection surface (type-level); hostile
    // floats produce IEEE-754 results without panic. sin/cos of
    // inf are NaN (IEEE) → the whole matrix is NaN.
    let n = rotate2_d(f64::NAN);
    assert!(n.m00.is_nan() && n.m01.is_nan() && n.m10.is_nan() && n.m11.is_nan());
    let i = rotate2_d(f64::INFINITY);
    assert!(i.m00.is_nan() && i.m10.is_nan());
    // Determinism: a pure function gives the same result twice.
    assert_eq!(rotate2_d(1.2345), rotate2_d(1.2345));
}
