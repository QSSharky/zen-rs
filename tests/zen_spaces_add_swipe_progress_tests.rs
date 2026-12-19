// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #progress()` —
// `src/zen/spaces/ZenSpaceAddSwipe.mjs:80-82`
// (Q2568): the progress getter (the swipe-add family). Pins from
// probe b322_probe.js (57/57 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::spaces::add_swipe::progress;

fn is_neg_zero(f: f64) -> bool {
    f == 0.0 && f.is_sign_negative()
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_plus_zero_passes() {
    // PR1a: +0 rides through (+0).
    assert_eq!(progress(0.0), 0.0_f64);
    assert!(!progress(0.0).is_sign_negative());
}

#[test]
fn unit_neg_zero_passes() {
    // PR1b: negative zero STAYS negative (Object.is witness).
    assert!(is_neg_zero(progress(-0.0)));
}

#[test]
fn unit_nan_passes() {
    // PR1c: NaN rides through.
    assert!(progress(f64::NAN).is_nan());
}

#[test]
fn unit_value_passes() {
    // PR1d: an ordinary value rides through exactly.
    assert_eq!(progress(0.75), 0.75_f64);
    assert_eq!(progress(1.0), 1.0_f64);
}

#[test]
fn unit_no_clamp_negative_passes() {
    // The getter has NO clamp (the clamp lives in easeInOut):
    // -1.0 rides through.
    assert_eq!(progress(-1.0), -1.0_f64);
}

#[test]
fn unit_extreme_passes() {
    // f64::MAX rides through (no saturation).
    assert_eq!(progress(f64::MAX), f64::MAX);
}

#[test]
fn unit_purity_x1000() {
    // GE1 chain: 1000 identical runs of three shapes.
    for _ in 0..1000 {
        assert!(is_neg_zero(progress(-0.0)));
        assert_eq!(progress(0.75), 0.75_f64);
        assert!(progress(f64::NAN).is_nan());
    }
}
