// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `translucentLayerAlpha` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1530` (Q2453): the
// translucent-window layer alpha, `0.85 + (0.88 - 0.85) * li ** 2`. Probe
// quirk: `0.88 - 0.85` is `0.030000000000000027`, and the li=1 endpoint
// lands EXACTLY on `0.88` (unlike `layer_alpha`). Expected values pinned
// by local Node v24 host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::{layer_alpha, translucent_layer_alpha, window_alpha};

#[test]
fn unit_anchors() {
    assert_eq!(translucent_layer_alpha(0.0), 0.84999999999999998);
    assert_eq!(translucent_layer_alpha(0.5), 0.85749999999999993);
    assert_eq!(translucent_layer_alpha(1.0), 0.88);
}

#[test]
fn domain_grid() {
    assert_eq!(translucent_layer_alpha(0.1), 0.85029999999999994);
    assert_eq!(translucent_layer_alpha(0.25), 0.85187499999999994);
    assert_eq!(translucent_layer_alpha(0.3), 0.85270000000000001);
    assert_eq!(translucent_layer_alpha(0.7), 0.86470000000000002);
    assert_eq!(translucent_layer_alpha(0.75), 0.86687499999999995);
    assert_eq!(translucent_layer_alpha(0.9), 0.87429999999999997);
}

#[test]
fn constant_rounding_quirk() {
    // The factor (0.88 - 0.85) is 0.030000000000000027 (probe), yet at
    // li=1 the sum rounds EXACTLY onto 0.88 — the endpoint identity holds
    // here but NOT for layer_alpha (0.87999999999999989).
    assert_eq!(translucent_layer_alpha(1.0), 0.88);
    assert_ne!(layer_alpha(1.0), 0.88);
    // At li=0 the squared factor vanishes (product +0) → the constant
    // EXACTLY; the probe display 0.84999999999999998 IS the 17-digit
    // rendering of 0.85.
    assert_eq!(translucent_layer_alpha(0.0), 0.85);
}

#[test]
fn negative_and_overrange() {
    // The square mirrors negatives.
    assert_eq!(translucent_layer_alpha(-0.5), 0.85749999999999993);
    // Over-range extrapolates (no clamp in the getter).
    assert_eq!(translucent_layer_alpha(1.5), 0.91749999999999998);
    assert_eq!(translucent_layer_alpha(2.0), 0.97000000000000008);
}

#[test]
fn edge_nan_infinity_extremes() {
    assert!(translucent_layer_alpha(f64::NAN).is_nan());
    assert_eq!(translucent_layer_alpha(f64::INFINITY), f64::INFINITY);
    // (-Inf) ** 2 == +Inf (probe) → the result is +Inf.
    assert_eq!(translucent_layer_alpha(f64::NEG_INFINITY), f64::INFINITY);
    assert_eq!(translucent_layer_alpha(-0.0), 0.84999999999999998);
    assert_eq!(translucent_layer_alpha(1e-300), 0.84999999999999998);
}

#[test]
fn purity_determinism() {
    let a = translucent_layer_alpha(0.3);
    let b = translucent_layer_alpha(0.3);
    assert_eq!(a.to_bits(), b.to_bits());
    let n1 = translucent_layer_alpha(f64::NAN);
    let n2 = translucent_layer_alpha(f64::NAN);
    assert!(n1.is_nan() && n2.is_nan());
    let z1 = translucent_layer_alpha(-0.0);
    let z2 = translucent_layer_alpha(-0.0);
    assert_eq!(z1.to_bits(), z2.to_bits());
}

#[test]
fn family_siblings_ordering() {
    // Translucent stays above layer on [0, 1] (factor gap 0.65·(1-li²)
    // ≥ 0; at li=1: 0.88 > 0.87999999999999989).
    for li in [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0] {
        assert!(translucent_layer_alpha(li) > layer_alpha(li));
    }
    // Window CROSSES translucent at li ≈ sqrt(0.5/0.62) ≈ 0.898 (probe):
    // below it translucent leads, above it window leads.
    for li in [0.0, 0.1, 0.25, 0.5, 0.75] {
        assert!(translucent_layer_alpha(li) > window_alpha(li));
    }
    assert!(translucent_layer_alpha(0.9) < window_alpha(0.9));
    assert!(translucent_layer_alpha(1.0) < window_alpha(1.0));
    // Endpoint pins.
    assert_eq!(translucent_layer_alpha(1.0), 0.88);
    assert_eq!(window_alpha(1.0), 1.0);
    assert_eq!(layer_alpha(1.0), 0.87999999999999989);
}
