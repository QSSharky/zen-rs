// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `animatedPosition(pixelPos, seed,
// seed2, seed3, t)` — `src/zen/boosts/ZenZapDissolve.sys.mjs:82`
// (Q0626): the particle motion pipeline (toNDC → rotation1/2 →
// radian translation → mix1 → shift rotation → back to base).
// STRAIGHT-LINE body — NO branch; the per-branch pins are replaced by
// the pipeline-stage pins (t=0 identity, t=1 full pipeline,
// active-rotation cases, midpoint). Pins from probe b106_probe.js
// P4a-P4h (Node v24 host-language reimplementation; NOT original-code
// runs). The transcendental terms (sin/cos) are pinned formula-level
// against the independent reference + a cross-language tolerance
// against the probe values (the libm-level drift is host-side); the
// pure-arithmetic paths pin exact literals.
use rewritten_rust::zen::boosts::{animated_position, to_ndc, GlVec4};

fn reference_animated(
    px: f64,
    py: f64,
    seed: f64,
    seed2: f64,
    seed3: f64,
    t: f64,
    vw: f64,
    vh: f64,
) -> GlVec4 {
    // Independent test reference for the original GLSL pipeline
    // (`:82-104`), re-derived with the raw math (no ported helpers):
    // toNDC → rotation1/2 → 6.28318-radian translation (60.0/30.0
    // asymmetric) → mix1 → shift rotated by rotation2 → back to base.
    let base_x = (px / vw) * 2.0 - 1.0;
    let base_y = 1.0 - (py / vh) * 2.0;
    let rotation1 = (seed - 0.5) * 0.52;
    let rotation2 = (seed2 - 0.5) * 0.52;
    let radian = 6.28318 * (seed3 - 0.5);
    let tx = 60.0 * radian.cos() / vw * 2.0;
    let ty = 30.0 * radian.sin() / vh * 2.0;
    // rotate2D(rotation1 * t) * base (column-major mat2).
    let s1 = (rotation1 * t).sin();
    let c1 = (rotation1 * t).cos();
    let r1x = c1 * base_x + s1 * base_y;
    let r1y = -s1 * base_x + c1 * base_y;
    // mix1(rotated1, rotated1 + translate, t) — the expression
    // structure mirrors the original (the (b - a) rounding is part
    // of the semantics).
    let tr_x = r1x + ((r1x + tx) - r1x) * t;
    let tr_y = r1y + ((r1y + ty) - r1y) * t;
    // rotate2D(rotation2 * t) * (translated - base) + base.
    let sh_x = tr_x - base_x;
    let sh_y = tr_y - base_y;
    let s2 = (rotation2 * t).sin();
    let c2 = (rotation2 * t).cos();
    GlVec4 {
        x: c2 * sh_x + s2 * sh_y + base_x,
        y: -s2 * sh_x + c2 * sh_y + base_y,
        z: 0.0,
        w: 1.0,
    }
}

fn same_f64(x: f64, y: f64) -> bool {
    // IEEE-754 comparison tolerant to NaN (NaN != NaN); no panic.
    (x.is_nan() && y.is_nan()) || x == y
}

fn same_vec4(a: GlVec4, b: GlVec4) -> bool {
    same_f64(a.x, b.x) && same_f64(a.y, b.y) && same_f64(a.z, b.z) && same_f64(a.w, b.w)
}

#[test]
fn unit_t0_identity_exact() {
    // P4a: t=0 with the neutral seeds (0.5) — the rotations vanish
    // (angle*0), mix1(a, a+tx, 0) = a, the final = base: the EXACT
    // NDC origin (400,300) in 800x600 is (0, 0). The pure-arithmetic
    // path pins exact literals.
    assert_eq!(
        animated_position(400.0, 300.0, 0.5, 0.5, 0.5, 0.0, 800.0, 600.0),
        GlVec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0
        }
    );
}

#[test]
fn unit_t1_full_pipeline_exact() {
    // P4b: t=1 with the neutral seeds — the full pipeline with
    // translateX = 60*1/800*2 = 0.15 (the exact double; the probe's
    // shortest repr): base (0,0) → translated 0.15 → final 0.15.
    assert_eq!(
        animated_position(400.0, 300.0, 0.5, 0.5, 0.5, 1.0, 800.0, 600.0),
        GlVec4 {
            x: 0.15,
            y: 0.0,
            z: 0.0,
            w: 1.0
        }
    );
}

#[test]
fn edge_asymmetric_translation_constants() {
    // P4d: the ASYMMETRIC constants — 60.0 (x) vs 30.0 (y): radian 0
    // → cos 1, sin 0 → tx = 0.15, ty = 0; base (-1, 1) → the exact
    // final (-0.85, 1) (the -1 + 0.15 chain is IEEE-exact to the
    // nearest double of -0.85 — probe-verified).
    assert_eq!(
        animated_position(0.0, 0.0, 0.5, 0.5, 0.5, 1.0, 800.0, 600.0),
        GlVec4 {
            x: -0.85,
            y: 1.0,
            z: 0.0,
            w: 1.0
        }
    );
}

#[test]
fn edge_seeds_zero_probe_pinned() {
    // P4c: zero seeds — rotation1 = (0 - 0.5) * 0.52 = -0.26 and
    // radian = 6.28318 * (-0.5): the transcendental path pins within
    // the cross-language libm tolerance against the probe values.
    let got = animated_position(100.0, 50.0, 0.0, 0.0, 0.0, 0.5, 800.0, 600.0);
    assert!((got.x - -0.9116935292037327).abs() < 1e-12);
    assert!((got.y - 0.7070492378057237).abs() < 1e-12);
    assert!(same_vec4(
        got,
        reference_animated(100.0, 50.0, 0.0, 0.0, 0.0, 0.5, 800.0, 600.0)
    ));
}

#[test]
fn edge_rotation1_active_probe_pinned() {
    // P4f: seed = 1 → rotation1 = 0.26 ACTIVE (the base rotation
    // moves); seed2 = 0.5 → rotation2 = 0; seed3 = 0.5 → radian 0.
    let got = animated_position(100.0, 50.0, 1.0, 0.5, 0.5, 1.0, 800.0, 600.0);
    assert!((got.x - -0.3605586903574223).abs() < 1e-12);
    assert!((got.y - 0.9981353956978773).abs() < 1e-12);
    assert!(same_vec4(
        got,
        reference_animated(100.0, 50.0, 1.0, 0.5, 0.5, 1.0, 800.0, 600.0)
    ));
}

#[test]
fn edge_rotation2_active_probe_pinned() {
    // P4g: seed2 = 1 → rotation2 = -0.26 ACTIVE on the SHIFT (the
    // final re-rotation moves); seed = 0.5, seed3 = 0.5.
    let got = animated_position(100.0, 50.0, 0.5, 1.0, 0.5, 1.0, 800.0, 600.0);
    assert!((got.x - -0.605041503279823).abs() < 1e-12);
    assert!((got.y - 0.7947712505495101).abs() < 1e-12);
    assert!(same_vec4(
        got,
        reference_animated(100.0, 50.0, 0.5, 1.0, 0.5, 1.0, 800.0, 600.0)
    ));
}

#[test]
fn unit_midpoint_pipeline() {
    // P4h: the t = 0.5 midpoint with rotation1 active — the
    // interpolation half-way between the base rotation and the
    // translation (the probe values, tolerance-pinned).
    let got = animated_position(100.0, 50.0, 1.0, 0.5, 0.5, 0.5, 800.0, 600.0);
    assert!((got.x - -0.5606429681030121).abs() < 1e-12);
    assert!((got.y - 0.9235271850604279).abs() < 1e-12);
    assert!(same_vec4(
        got,
        reference_animated(100.0, 50.0, 1.0, 0.5, 0.5, 0.5, 800.0, 600.0)
    ));
}

#[test]
fn unit_zw_literals_always() {
    // P4e: the z/w LITERALS of the vec4 constructor (0.0, 1.0) hold
    // for every input (the constructor fills them unconditionally).
    for (px, py, seed, seed2, seed3, t) in [
        (0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        (800.0, 600.0, 1.0, 0.0, 1.0, 1.0),
        (123.0, 456.0, 0.25, 0.75, 0.5, 0.3),
    ] {
        let got = animated_position(px, py, seed, seed2, seed3, t, 800.0, 600.0);
        assert_eq!(got.z, 0.0);
        assert_eq!(got.w, 1.0);
    }
}

#[test]
fn family_pin_t0_equals_to_ndc_base() {
    // The family wiring: at t=0 the pipeline returns the to_ndc base
    // for ANY seeds (the rotations vanish, mix1 degenerates to a,
    // the shift is zero) — the first stage IS the ported to_ndc
    // (Q0622) called directly (B104 intra-cluster precedent).
    for (px, py) in [(0.0, 0.0), (100.0, 50.0), (400.0, 300.0), (799.0, 599.0)] {
        for seed in [0.0, 0.25, 0.5, 1.0] {
            let got = animated_position(px, py, seed, seed, seed, 0.0, 800.0, 600.0);
            let base = to_ndc(px, py, 800.0, 600.0);
            assert_eq!(got.x, base.x, "x mismatch for ({px}, {py}, {seed})");
            assert_eq!(got.y, base.y, "y mismatch for ({px}, {py}, {seed})");
        }
    }
}

#[test]
fn purity_repeated_calls_identical_bits() {
    // 1000 repeated calls — identical BITS on the computed members.
    for k in 0..1000 {
        let seed = k as f64 / 1000.0;
        let a = animated_position(100.0 + k as f64, 50.0, seed, seed, seed, 0.5, 800.0, 600.0);
        let b = animated_position(100.0 + k as f64, 50.0, seed, seed, seed, 0.5, 800.0, 600.0);
        assert_eq!(a.x.to_bits(), b.x.to_bits());
        assert_eq!(a.y.to_bits(), b.y.to_bits());
    }
}

#[test]
fn security_hostile_floats_no_panic() {
    // f64-only domain: no injection surface (type-level); hostile
    // floats produce IEEE-754 results without panic (NaN seeds →
    // NaN components; a zero viewport → inf/NaN chains).
    let n = animated_position(100.0, 50.0, f64::NAN, 0.5, 0.5, 0.5, 800.0, 600.0);
    assert!(n.x.is_nan() && n.y.is_nan());
    let z = animated_position(100.0, 50.0, 0.5, 0.5, 0.5, 0.5, 0.0, 0.0);
    assert!(z.x.is_nan() || z.x.is_infinite());
    // Determinism: a pure function gives the same result twice.
    assert_eq!(
        animated_position(1.2345, 6.789, 0.1, 0.2, 0.3, 0.4, 1024.0, 768.0),
        animated_position(1.2345, 6.789, 0.1, 0.2, 0.3, 0.4, 1024.0, 768.0)
    );
}
