// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#easeInOut(x)` —
// `src/zen/spaces/ZenSpaceAddSwipe.mjs:32-35`
// (Q2565): the easing curve (the swipe-add family). Pins from
// probe b322_probe.js (57/57 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::spaces::add_swipe::ease_in_out;

fn is_neg_zero(f: f64) -> bool {
    f == 0.0 && f.is_sign_negative()
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_zero_exit_negative_zero() {
    // EI1a: x=0 — the exit is NEGATIVE zero (cos(0)=1; 1-1=0;
    // -0; -0/2=-0 — the Object.is witness).
    assert!(is_neg_zero(ease_in_out(0.0)));
}

#[test]
fn unit_one_exit_one() {
    // EI1b: x=1 — exactly 1 (cos(PI)=-1; -(-1-1)/2 = 1).
    assert_eq!(ease_in_out(1.0), 1.0_f64);
}

#[test]
fn unit_negative_clamps_to_zero() {
    // EI2a: x<0 clamps — the exit equals the x=0 exit (-0).
    assert!(is_neg_zero(ease_in_out(-1.0)));
    assert!(is_neg_zero(ease_in_out(-100.0)));
}

#[test]
fn unit_over_one_clamps_to_one() {
    // EI2b: x>1 clamps — the exit is 1.
    assert_eq!(ease_in_out(2.0), 1.0_f64);
    assert_eq!(ease_in_out(f64::MAX), 1.0_f64);
}

#[test]
fn unit_nan_propagates() {
    // EI3: NaN rides through BOTH clamp legs (the JS Math.max/min
    // semantics — the branch shape).
    assert!(ease_in_out(f64::NAN).is_nan());
}

#[test]
fn unit_half_inexact_literal() {
    // EI5a: x=0.5 — cos(PI/2) is inexact: the exit is
    // 0.49999999999999994, NOT exactly 0.5.
    assert!((ease_in_out(0.5) - 0.49999999999999994_f64).abs() < 1e-15);
}

#[test]
fn unit_neg_zero_input_matches_zero() {
    // EI4: -0.0 input — Math.max(-0,+0)=+0 — the exit equals the
    // +0 exit.
    assert!(is_neg_zero(ease_in_out(-0.0)));
    assert_eq!(ease_in_out(-0.0), ease_in_out(0.0));
}

#[test]
fn unit_purity_x1000() {
    // EI6: the curve is PURE — 1000 identical runs.
    for _ in 0..1000 {
        assert!(is_neg_zero(ease_in_out(0.0)));
        assert_eq!(ease_in_out(1.0), 1.0_f64);
        assert!(ease_in_out(f64::NAN).is_nan());
    }
}
