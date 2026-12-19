// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#rubberBand(offset, dimension,
// constant = 0.55)` — `src/zen/spaces/ZenSpaceAddSwipe.mjs:144-153`
// (Q2574): the rubber-band damper (the swipe-add family). Pins
// from probe b322_probe.js (57/57 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::spaces::add_swipe::rubber_band;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_offset_zero_returns_zero() {
    // RB1a: offset=0 — the guard answers the literal 0.
    assert_eq!(rubber_band(0.0, 100.0, Some(0.55)), 0.0_f64);
}

#[test]
fn unit_dimension_zero_returns_zero() {
    // RB1b: dimension=0 — the guard answers 0.
    assert_eq!(rubber_band(10.0, 0.0, Some(0.55)), 0.0_f64);
}

#[test]
fn unit_neg_zero_offset_rides_guard() {
    // RB1c: -0 === 0 is true — the negative zero RIDES the guard.
    assert_eq!(rubber_band(-0.0, 100.0, None), 0.0_f64);
    assert!(!rubber_band(-0.0, 100.0, None).is_sign_negative());
}

#[test]
fn unit_default_equals_explicit() {
    // RB2: the DEFAULT (None) equals the explicit 0.55 EXACTLY.
    assert_eq!(
        rubber_band(10.0, 100.0, None),
        rubber_band(10.0, 100.0, Some(0.55))
    );
}

#[test]
fn unit_sign_flip_exact() {
    // RB3: the negative offset — the EXACT negation (signum leg).
    assert_eq!(
        rubber_band(-10.0, 100.0, None),
        -rubber_band(10.0, 100.0, None)
    );
    assert!(rubber_band(-10.0, 100.0, None) < 0.0);
    assert!(rubber_band(10.0, 100.0, None) > 0.0);
}

#[test]
fn unit_literal_value() {
    // RB4: rb(100, 100, 0.55) = 100*(1-exp(-0.55)) — the probe
    // literal (tolerance 1e-12 — the libm last-ulp allowance).
    assert!((rubber_band(100.0, 100.0, Some(0.55)) - 42.30501896195133_f64).abs() < 1e-12);
}

#[test]
fn unit_nan_rides_through() {
    // RB5: NaN offset AND NaN dimension — both answer NaN.
    assert!(rubber_band(f64::NAN, 100.0, None).is_nan());
    assert!(rubber_band(10.0, f64::NAN, None).is_nan());
}

#[test]
fn unit_saturation() {
    // RB6: the huge offset saturates — exp underflow — EXACTLY the
    // dimension (the probe literal 100).
    assert_eq!(rubber_band(1e6, 100.0, Some(0.55)), 100.0_f64);
}

#[test]
fn unit_purity_x1000() {
    // RB7: the damper is PURE — 1000 identical runs.
    for _ in 0..1000 {
        assert_eq!(
            rubber_band(10.0, 100.0, None),
            rubber_band(10.0, 100.0, Some(0.55))
        );
        assert_eq!(rubber_band(0.0, 100.0, None), 0.0_f64);
    }
}
