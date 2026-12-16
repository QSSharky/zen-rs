// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `linearToSrgb` —
// `src/zen/spaces/ZenGradientGenerator.mjs:61` (Q2392): linear light back
// to the 0-255 channel scale, `Math.min(255, Math.max(0, toGamma(c)*255))`.
// JS max/min semantics pinned by probes: NaN propagates, -0 normalises to
// +0 at the lower edge, +Infinity clamps to 255. Expected values pinned by
// local Node v24 host-language probes plus a Rust-vs-JS grid harness; NOT
// original-code runs.
use rewritten_rust::zen::spaces::{linear_to_srgb, srgb_to_linear, to_gamma};

fn is_neg_zero(f: f64) -> bool {
    f == 0.0 && f.is_sign_negative()
}

#[test]
fn unit_anchors() {
    assert_eq!(linear_to_srgb(0.0), 0.0);
    assert_eq!(linear_to_srgb(0.5), 187.51603067837462);
    assert_eq!(linear_to_srgb(0.25), 136.96017627321453);
    assert_eq!(linear_to_srgb(0.75), 224.61038037802643);
    assert_eq!(linear_to_srgb(0.1), 89.04350422021491);
}

#[test]
fn quirk_one_is_254point97() {
    // Inherits the to_gamma(1) == 0.9999999999999999 quirk: times 255 the
    // top of the range lands JUST BELOW 255 — the channel scale's white
    // point is 254.99999999999997, not 255 (probe- and harness-confirmed).
    assert_eq!(linear_to_srgb(1.0), 254.99999999999997);
    assert_ne!(linear_to_srgb(1.0), 255.0);
    // Just above 1 clamps to exactly 255.
    assert_eq!(linear_to_srgb(1.5), 255.0);
    assert_eq!(linear_to_srgb(2.0), 255.0);
}

#[test]
fn clamping_domain() {
    // Lower edge: anything <= 0 clamps to +0 — including -0, which the
    // JS `Math.max(0, -0)` normalises to +0 (probe-pinned); the Rust port
    // must NOT leak a negative zero here.
    assert!(!is_neg_zero(linear_to_srgb(-0.0)));
    assert_eq!(linear_to_srgb(-0.0), 0.0);
    assert_eq!(linear_to_srgb(-0.5), 0.0);
    assert_eq!(linear_to_srgb(-1.0), 0.0);
    // Upper edge.
    assert_eq!(linear_to_srgb(f64::INFINITY), 255.0);
    assert_eq!(linear_to_srgb(f64::NEG_INFINITY), 0.0);
    assert_eq!(linear_to_srgb(f64::MAX), 255.0);
    assert_eq!(linear_to_srgb(-f64::MAX), 0.0);
    assert_eq!(linear_to_srgb(1e300), 255.0);
}

#[test]
fn nan_propagation() {
    // NaN survives BOTH clamp steps (Rust's f64::max would diverge — it
    // returns the non-NaN operand — hence the explicit branch cascade in
    // the port; this test pins the JS behaviour).
    assert!(linear_to_srgb(f64::NAN).is_nan());
    // NaN from a tiny negative input path stays NaN as well.
    assert!(linear_to_srgb(to_gamma(0.0) * f64::NAN).is_nan());
}

#[test]
fn grid_exact_ulp_values() {
    // The probe grid's ulp-level values, bitwise — 0.001 exercises the
    // to_gamma linear-segment quirk (0.012920000000000001 * 255).
    assert_eq!(linear_to_srgb(0.001), 3.2946000000000004);
    assert_eq!(linear_to_srgb(0.04045), 56.662402929242006);
    assert_eq!(linear_to_srgb(0.1), 89.04350422021491);
    assert_eq!(linear_to_srgb(0.25), 136.96017627321453);
    assert_eq!(linear_to_srgb(0.5), 187.51603067837462);
    assert_eq!(linear_to_srgb(0.75), 224.61038037802643);
    assert_eq!(linear_to_srgb(1.0), 254.99999999999997);
}

#[test]
fn tiny_and_subnormal_domain() {
    // Min subnormal through the linear gamma segment: *12.92 quantizes,
    // *255 scales (probe: 1.638e-320; harness pins the 18-digit value).
    assert_eq!(linear_to_srgb(5e-324), 1.6378276159637323e-320);
    assert_eq!(linear_to_srgb(1e-320), 3.2945532428808923e-317);
}

#[test]
fn purity_determinism() {
    let a = linear_to_srgb(0.4);
    let b = linear_to_srgb(0.4);
    assert_eq!(a.to_bits(), b.to_bits());
    let n1 = linear_to_srgb(f64::NAN);
    let n2 = linear_to_srgb(f64::NAN);
    assert!(n1.is_nan() && n2.is_nan());
}

#[test]
fn family_srgb_to_linear_inverse() {
    // Endpoints of the round-trip with Q2391: 0 stays 0; 255 lands on the
    // quirk value (NOT the identity).
    assert_eq!(linear_to_srgb(srgb_to_linear(0.0)), 0.0);
    assert_eq!(linear_to_srgb(srgb_to_linear(255.0)), 254.99999999999997);
    // Mid-range: accurate to well under a channel step (approximate pin).
    for ch in [1.0, 64.0, 128.0, 200.0] {
        let back = linear_to_srgb(srgb_to_linear(ch));
        assert!((back - ch).abs() < 1e-9, "ch={ch} back={back}");
    }
}
