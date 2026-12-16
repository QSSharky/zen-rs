// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `layerIntensity` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1511` (Q2451): the clamped
// normalised opacity driving every layer-alpha getter. `range = max -
// min`; the JS falsy guard `!range` returns 1 for 0/-0/NaN; otherwise
// `(current - min) / range` clamped to [0, 1] with JS min/max NaN
// propagation and -0 → +0 normalisation. Expected values pinned by local
// Node v24 host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::{
    layer_alpha, layer_intensity, translucent_layer_alpha, window_alpha,
};

fn is_neg_zero(f: f64) -> bool {
    f == 0.0 && f.is_sign_negative()
}

#[test]
fn unit_anchors() {
    assert_eq!(layer_intensity(0.5, 1.0, 0.0), 0.5);
    assert_eq!(layer_intensity(1.0, 1.0, 0.0), 1.0);
    assert_eq!(layer_intensity(0.0, 1.0, 0.0), 0.0);
    assert_eq!(layer_intensity(0.55, 1.0, 0.0), 0.55000000000000004);
    assert_eq!(layer_intensity(0.3, 0.8, 0.2), 0.16666666666666660);
}

#[test]
fn clamping_domain() {
    // Above max and below min clamp to the range edges.
    assert_eq!(layer_intensity(2.0, 1.0, 0.0), 1.0);
    assert_eq!(layer_intensity(-1.0, 1.0, 0.0), 0.0);
    assert_eq!(layer_intensity(-0.5, 1.0, 0.0), 0.0);
    // Below the MIN of a shifted range clamps to 0 (probe-pinned).
    assert_eq!(layer_intensity(0.7, 100.0, 10.0), 0.0);
    // Exact edges.
    assert_eq!(layer_intensity(0.0, 100.0, 10.0), 0.0);
    assert_eq!(layer_intensity(100.0, 100.0, 10.0), 1.0);
}

#[test]
fn falsy_range_guard() {
    // JS `if (!range)`: 0, -0 AND NaN are falsy → return 1.
    assert_eq!(layer_intensity(0.5, 0.0, 0.0), 1.0);
    assert_eq!(layer_intensity(0.5, 0.5, 0.5), 1.0);
    assert_eq!(layer_intensity(0.5, -0.0, -0.0), 1.0);
    // NaN range (from NaN max or min) is falsy → 1, NOT NaN.
    assert_eq!(layer_intensity(0.5, f64::NAN, 0.0), 1.0);
    assert_eq!(layer_intensity(0.5, 1.0, f64::NAN), 1.0);
}

#[test]
fn negative_range_and_signed_zero() {
    // A NEGATIVE range still divides (truthy): (0.5-1)/(0-1) = 0.5.
    assert_eq!(layer_intensity(0.5, 0.0, 1.0), 0.5);
    // -0 current normalises to +0 through Math.max(0, -0) == +0.
    let z = layer_intensity(-0.0, 1.0, 0.0);
    assert_eq!(z, 0.0);
    assert!(!is_neg_zero(z));
}

#[test]
fn edge_nan_infinity_extremes() {
    // NaN current with a truthful range propagates through both clamps.
    assert!(layer_intensity(f64::NAN, 1.0, 0.0).is_nan());
    assert_eq!(layer_intensity(f64::INFINITY, 1.0, 0.0), 1.0);
    assert_eq!(layer_intensity(f64::NEG_INFINITY, 1.0, 0.0), 0.0);
    assert_eq!(layer_intensity(f64::MAX, 1.0, 0.0), 1.0);
    // Subnormal current passes through division by range=1 unchanged.
    assert_eq!(layer_intensity(1e-320, 1.0, 0.0), 9.9998886718268301e-321);
}

#[test]
fn purity_determinism() {
    let a = layer_intensity(0.3, 0.8, 0.2);
    let b = layer_intensity(0.3, 0.8, 0.2);
    assert_eq!(a.to_bits(), b.to_bits());
    let n1 = layer_intensity(f64::NAN, 1.0, 0.0);
    let n2 = layer_intensity(f64::NAN, 1.0, 0.0);
    assert!(n1.is_nan() && n2.is_nan());
    let z1 = layer_intensity(-0.0, 1.0, 0.0);
    let z2 = layer_intensity(-0.0, 1.0, 0.0);
    assert_eq!(z1.to_bits(), z2.to_bits());
}

#[test]
fn family_alpha_getters() {
    // The intensity feeds all three alpha getters (seam wiring).
    let li = layer_intensity(0.5, 1.0, 0.0);
    assert_eq!(layer_alpha(li), 0.37);
    assert_eq!(translucent_layer_alpha(li), 0.85749999999999993);
    assert_eq!(window_alpha(li), 0.51249999999999996);
    // Monotonic on [0, 1].
    let a = layer_intensity(0.25, 1.0, 0.0);
    let b = layer_intensity(0.5, 1.0, 0.0);
    let c = layer_intensity(0.75, 1.0, 0.0);
    let d = layer_intensity(1.0, 1.0, 0.0);
    assert!(a < b && b < c && c < d);
}
