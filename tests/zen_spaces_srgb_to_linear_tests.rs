// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `srgbToLinear` —
// `src/zen/spaces/ZenGradientGenerator.mjs:57` (Q2391): the 0-255 channel
// scale into linear light; pure delegation `toLinear(channel / 255)`, NO
// clamping — out-of-range channels pass through. Expected values pinned by
// local Node v24 host-language probes plus a Rust-vs-JS grid harness; NOT
// original-code runs.
use rewritten_rust::zen::spaces::{linear_to_srgb, srgb_to_linear, to_linear};

fn is_neg_zero(f: f64) -> bool {
    f == 0.0 && f.is_sign_negative()
}

#[test]
fn unit_anchors() {
    assert_eq!(srgb_to_linear(0.0), 0.0);
    assert_eq!(srgb_to_linear(255.0), 1.0);
    assert_eq!(srgb_to_linear(128.0), 0.21586050011389926);
    assert_eq!(srgb_to_linear(64.0), 0.05126945837404324);
    assert_eq!(srgb_to_linear(200.0), 0.5775804404296506);
    assert_eq!(srgb_to_linear(1.0), 0.0003035269835488375);
}

#[test]
fn no_clamping_out_of_range() {
    // Above range: passes through the power curve unclamped (probe: 500).
    assert_eq!(srgb_to_linear(500.0), 4.729985877470223);
    // Just past 255: the curve keeps growing past 1.0.
    assert_eq!(srgb_to_linear(256.0), 1.008944328096206);
    // Below range: negative channel, sign preserved.
    assert_eq!(srgb_to_linear(-10.0), -0.003035269835488375);
    // Threshold channel: 10.31475/255 == 0.04045 exactly -> linear branch.
    assert_eq!(srgb_to_linear(10.31475), 0.0031308049535603713);
    // Negative zero survives the delegation (sign(-0) == -0, probe).
    assert!(is_neg_zero(srgb_to_linear(-0.0)));
}

#[test]
fn grid_exact_values() {
    // The full probe grid, bitwise.
    assert_eq!(srgb_to_linear(0.0), 0.0);
    assert_eq!(srgb_to_linear(1.0), 0.0003035269835488375);
    assert_eq!(srgb_to_linear(10.31475), 0.0031308049535603713);
    assert_eq!(srgb_to_linear(64.0), 0.05126945837404324);
    assert_eq!(srgb_to_linear(128.0), 0.21586050011389926);
    assert_eq!(srgb_to_linear(200.0), 0.5775804404296506);
    assert_eq!(srgb_to_linear(255.0), 1.0);
    assert_eq!(srgb_to_linear(500.0), 4.729985877470223);
    assert_eq!(srgb_to_linear(-10.0), -0.003035269835488375);
}

#[test]
fn edge_nan_infinity_extremes() {
    assert!(srgb_to_linear(f64::NAN).is_nan());
    assert_eq!(srgb_to_linear(f64::INFINITY), f64::INFINITY);
    assert_eq!(srgb_to_linear(f64::NEG_INFINITY), f64::NEG_INFINITY);
    // MAX/255 stays huge -> power branch overflows to +Inf (harness
    // resolves the earlier ambiguous probe reading: +Inf, not NaN).
    assert_eq!(srgb_to_linear(f64::MAX), f64::INFINITY);
    assert_eq!(srgb_to_linear(1e300), f64::INFINITY);
}

#[test]
fn subnormal_underflow() {
    // 5e-324/255 rounds below half the min subnormal -> 0 -> linear(0).
    assert_eq!(srgb_to_linear(5e-324), 0.0);
}

#[test]
fn purity_determinism() {
    let a = srgb_to_linear(123.456);
    let b = srgb_to_linear(123.456);
    assert_eq!(a.to_bits(), b.to_bits());
    let n1 = srgb_to_linear(f64::NAN);
    let n2 = srgb_to_linear(f64::NAN);
    assert!(n1.is_nan() && n2.is_nan());
    let z1 = srgb_to_linear(-0.0);
    let z2 = srgb_to_linear(-0.0);
    assert_eq!(z1.to_bits(), z2.to_bits());
    assert!(is_neg_zero(z1));
}

#[test]
fn family_roundtrip_linear_to_srgb() {
    // Delegation identity (bitwise): the port IS to_linear(ch/255).
    for ch in [0.0, 1.0, 64.0, 128.0, 200.0, 255.0, 500.0, -10.0] {
        assert_eq!(
            srgb_to_linear(ch).to_bits(),
            to_linear(ch / 255.0).to_bits(),
            "ch={ch}"
        );
    }
    // Round-trip through `linearToSrgb` (Q2392): exact at the endpoints —
    // 0 stays 0; 255 lands on 254.99999999999997 (the to_gamma(1) quirk
    // times 255 — NOT the identity!).
    assert_eq!(linear_to_srgb(srgb_to_linear(0.0)), 0.0);
    assert_eq!(linear_to_srgb(srgb_to_linear(255.0)), 254.99999999999997);
    // Mid-range round-trips are accurate to well under a channel step
    // (approximate pin; exact f64 equality across the curve is not
    // claimed — the gamma tail introduces ulp-level drift).
    for ch in [1.0, 64.0, 128.0, 200.0] {
        let back = linear_to_srgb(srgb_to_linear(ch));
        assert!((back - ch).abs() < 1e-9, "ch={ch} back={back}");
    }
}
