// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `toNDC(pixel)` —
// `src/zen/boosts/ZenZapDissolve.sys.mjs:54` (Q0622): pixel → NDC
// with the GLSL Y-axis flip. Formula pins from probe b106_probe.js
// P1a-P1e/P5/P7 (Node v24 host-language reimplementation; NOT
// original-code runs). GPU float precision is host-side — the f64
// mirror is the file convention (hash1-3 precedent).
use rewritten_rust::zen::boosts::{to_ndc, GlVec2};

fn reference_to_ndc(px: f64, py: f64, vw: f64, vh: f64) -> GlVec2 {
    // Independent test reference for the original GLSL
    // `ndc.x = (pixel.x / u_ViewportWidth) * 2.0 - 1.0;
    //  ndc.y = 1.0 - (pixel.y / u_ViewportHeight) * 2.0;`.
    GlVec2 {
        x: (px / vw) * 2.0 - 1.0,
        y: 1.0 - (py / vh) * 2.0,
    }
}

fn same_f64(x: f64, y: f64) -> bool {
    // IEEE-754 comparison tolerant to NaN (NaN != NaN); no panic.
    (x.is_nan() && y.is_nan()) || x == y
}

fn same_vec(a: GlVec2, b: GlVec2) -> bool {
    same_f64(a.x, b.x) && same_f64(a.y, b.y)
}

#[test]
fn unit_formula_probe_pin() {
    // P1a: (100, 50) in 800x600 → (-0.75, 0.8333...) — the pure
    // arithmetic chain is IEEE-exact (the literals are the probe's
    // shortest reprs of the same doubles).
    assert_eq!(
        to_ndc(100.0, 50.0, 800.0, 600.0),
        GlVec2 {
            x: -0.75,
            y: 0.8333333333333334
        }
    );
}

#[test]
fn unit_center_exact() {
    // P1b: the viewport center maps to the exact origin.
    assert_eq!(
        to_ndc(400.0, 300.0, 800.0, 600.0),
        GlVec2 { x: 0.0, y: 0.0 }
    );
}

#[test]
fn unit_corners_origin_and_max() {
    // P1c: the opposite corners map to (-1, 1) and (1, -1).
    assert_eq!(to_ndc(0.0, 0.0, 800.0, 600.0), GlVec2 { x: -1.0, y: 1.0 });
    assert_eq!(
        to_ndc(800.0, 600.0, 800.0, 600.0),
        GlVec2 { x: 1.0, y: -1.0 }
    );
}

#[test]
fn edge_y_flip_orientation() {
    // P1d: the Y-axis flip — a larger pixel.y yields a SMALLER ndc.y
    // (the GLSL screen convention; recorded, not fixed).
    let lo = to_ndc(0.0, 0.0, 800.0, 600.0);
    let hi = to_ndc(0.0, 600.0, 800.0, 600.0);
    assert!(lo.y > hi.y);
}

#[test]
fn edge_negative_flow_no_clamp() {
    // P1e: negative pixels flow through (no clamp in the shader).
    assert_eq!(
        to_ndc(-10.0, -5.0, 800.0, 600.0),
        GlVec2 {
            x: -1.025,
            y: 1.0166666666666666
        }
    );
}

#[test]
fn edge_zero_viewport_degenerate_ieee() {
    // P7 (documented degenerate — NOT a contract pin): a zero
    // viewport yields IEEE inf/NaN; no panic, no clamp.
    assert_eq!(to_ndc(100.0, 0.0, 0.0, 600.0).x, f64::INFINITY);
    let both = to_ndc(0.0, 0.0, 0.0, 0.0);
    assert!(both.x.is_nan() && both.y.is_nan());
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cases = [
        (100.0, 50.0, 800.0, 600.0),
        (400.0, 300.0, 800.0, 600.0),
        (0.0, 0.0, 1920.0, 1080.0),
        (-10.0, -5.0, 800.0, 600.0),
        (123.456, 789.012, 375.0, 213.0),
        (f64::MAX, 1.0, 800.0, 600.0),
        (1.0, f64::MIN_POSITIVE, 800.0, 600.0),
    ];
    for (px, py, vw, vh) in cases {
        assert!(
            same_vec(to_ndc(px, py, vw, vh), reference_to_ndc(px, py, vw, vh)),
            "mismatch for {px},{py},{vw},{vh}"
        );
    }
}

#[test]
fn purity_repeated_calls_identical_bits() {
    // P5-style: 1000 repeated calls — identical BITS (the f64 ==
    // would not catch a -0.0 flip; to_bits does).
    for k in 0..1000 {
        let a = to_ndc(k as f64, (k * 2) as f64, 800.0, 600.0);
        let b = to_ndc(k as f64, (k * 2) as f64, 800.0, 600.0);
        assert_eq!(a.x.to_bits(), b.x.to_bits());
        assert_eq!(a.y.to_bits(), b.y.to_bits());
    }
}

#[test]
fn security_f64_domain_no_surface() {
    // f64-only domain: `<script>`, `javascript:`, `; rm -rf /` are not
    // representable as inputs (type-level guarantee); no DOM/FFI;
    // hostile floats (NaN/inf) produce IEEE-754 results without panic.
    assert!(to_ndc(f64::NAN, 1.0, 800.0, 600.0).x.is_nan());
    assert_eq!(to_ndc(f64::INFINITY, 0.0, 800.0, 600.0).x, f64::INFINITY);
    // Determinism: a pure function gives the same result twice.
    assert_eq!(
        to_ndc(1.2345, 6.789, 1024.0, 768.0),
        to_ndc(1.2345, 6.789, 1024.0, 768.0)
    );
}
