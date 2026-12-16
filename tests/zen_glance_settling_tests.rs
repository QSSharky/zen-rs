// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `settling(position)` —
// `src/zen/glance/ZenGlanceManager.mjs:948` (Q1247): the smoothstep
// `t²(3−2t)` over the ramp `[arrival−blend, arrival+blend]`. Pins
// from probe b109_probe.js P1 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::settling;

fn reference_settling(position: f64, arrival: f64, blend: f64) -> f64 {
    // Independent test reference: clamp((position − (arrival − blend)) /
    // (2·blend), 0, 1) then the smoothstep t²(3−2t).
    let raw = (position - (arrival - blend)) / (2.0 * blend);
    let t = if raw.is_nan() {
        f64::NAN
    } else {
        raw.clamp(0.0, 1.0)
    };
    t * t * (3.0 - 2.0 * t)
}

#[test]
fn unit_ramp_below_start_is_zero() {
    // P1a/P1b/P1c: below the ramp start (arrival−blend = 2.6) → 0.
    assert_eq!(settling(0.0, 4.0, 1.4), 0.0);
    assert_eq!(settling(1.3, 4.0, 1.4), 0.0);
    assert_eq!(settling(2.6, 4.0, 1.4), 0.0);
}

#[test]
fn unit_midpoint_is_half() {
    // P1d: at arrival the ramp parameter is t=0.5 → 0.25·2 = 0.5
    // (the smoothstep midpoint — the exact witness).
    assert_eq!(settling(4.0, 4.0, 1.4), 0.5);
    // P1h: the blend-floor ramp [0, 2] at position 1 → t=0.5 → 0.5.
    assert_eq!(settling(1.0, 1.0, 1.0), 0.5);
}

#[test]
fn unit_ramp_end_and_clamp() {
    // P1e/P1f/P1g: at the ramp end (arrival+blend = 5.4) → 1; beyond
    // → clamped 1.
    assert_eq!(settling(5.4, 4.0, 1.4), 1.0);
    assert_eq!(settling(6.0, 4.0, 1.4), 1.0);
    assert_eq!(settling(10.0, 4.0, 1.4), 1.0);
    // P1j: the blend-floor ramp end (position 2) → 1.
    assert_eq!(settling(2.0, 1.0, 1.0), 1.0);
}

#[test]
fn unit_blend_floor_math() {
    // P1k: blend = max(1, arrival·0.35): a2→1 (the floor), a4→1.4,
    // a8→2.8 — the exact f64 products (node-verified: 0.35·4 and
    // 0.35·8 are exact in the double domain).
    assert_eq!((2.0_f64 * 0.35).max(1.0), 1.0);
    assert_eq!((4.0_f64 * 0.35).max(1.0), 1.4);
    assert_eq!((8.0_f64 * 0.35).max(1.0), 2.8);
}

#[test]
fn edge_equivalence_reference() {
    // The independent-reference sweep over the ramp domain.
    for arrival in [1.0_f64, 2.0, 4.0, 8.0] {
        let blend = (arrival * 0.35).max(1.0);
        for position in [
            -5.0,
            0.0,
            arrival - blend - 1.0,
            arrival - blend,
            arrival - blend / 2.0,
            arrival,
            arrival + blend / 2.0,
            arrival + blend,
            arrival + blend + 1.0,
            100.0,
        ] {
            assert!(
                (settling(position, arrival, blend) - reference_settling(position, arrival, blend))
                    .abs()
                    < 1e-12,
                "mismatch a={arrival} p={position}"
            );
        }
    }
}

#[test]
fn edge_nan_position_mirrors_js() {
    // The JS NaN mirror: Math.min/max propagate NaN — settling(NaN)
    // is NaN (the Rust f64 min/max would NOT; the port guards).
    assert!(settling(f64::NAN, 4.0, 1.4).is_nan());
    assert!(settling(4.0, f64::NAN, 1.4).is_nan());
}

#[test]
fn purity_repeated_calls_identical() {
    // P8a family: 1000 repeated calls — identical results.
    for k in 0..1000 {
        let p = k as f64 * 0.01;
        assert_eq!(settling(p, 4.0, 1.4), settling(p, 4.0, 1.4));
    }
}

#[test]
fn security_no_surface() {
    // The domain is f64-only: no string/regex/eval surface; hostile
    // inputs (NaN/Inf) produce the documented arithmetic results
    // without panic (type-level guarantee).
    // Inf: (Inf − 2.6)/2.8 = Inf → the clamp takes 1 → 1·1·(3−2) = 1.
    assert_eq!(settling(f64::INFINITY, 4.0, 1.4), 1.0);
    assert_eq!(settling(f64::NEG_INFINITY, 4.0, 1.4), 0.0);
}
