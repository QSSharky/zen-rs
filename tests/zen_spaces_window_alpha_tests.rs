// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `windowAlpha` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1538` (Q2454): alpha used for
// the colour layer where the window itself shows through,
// `0.35 + (1 - 0.35) * li ** 2`. Probe: `1 - 0.35` is
// `0.65000000000000002`; the li=1 endpoint is EXACTLY `1.0`, while the
// li=0 minimum misses `0.35`. Expected values pinned by local Node v24
// host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::{layer_alpha, translucent_layer_alpha, window_alpha};

#[test]
fn unit_anchors() {
    assert_eq!(window_alpha(0.0), 0.34999999999999998);
    assert_eq!(window_alpha(0.5), 0.51249999999999996);
    assert_eq!(window_alpha(1.0), 1.0);
}

#[test]
fn domain_grid() {
    assert_eq!(window_alpha(0.1), 0.35649999999999998);
    assert_eq!(window_alpha(0.25), 0.390625);
    assert_eq!(window_alpha(0.3), 0.40849999999999997);
    assert_eq!(window_alpha(0.7), 0.66849999999999987);
    assert_eq!(window_alpha(0.75), 0.71562499999999996);
    assert_eq!(window_alpha(0.9), 0.87650000000000006);
}

#[test]
fn constant_rounding_quirk() {
    // The li=1 endpoint hits 1.0 EXACTLY (0.35 + 0.65000000000000002
    // rounds onto 1.0), while at li=0 the squared factor vanishes
    // (product +0) → the constant 0.35 EXACTLY (the probe display
    // 0.34999999999999998 IS its 17-digit rendering).
    assert_eq!(window_alpha(1.0), 1.0);
    assert_eq!(window_alpha(0.0), 0.35);
    // The 0.1 grid point: 0.1 ** 2 = 0.010000000000000002 (probe) gives
    // 0.35649999999999998 — one ulp above 0.3565.
    assert_eq!(window_alpha(0.1), 0.35649999999999998);
}

#[test]
fn negative_and_overrange() {
    // The square mirrors negatives.
    assert_eq!(window_alpha(-0.5), 0.51249999999999996);
    // Over-range extrapolates (no clamp in the getter).
    assert_eq!(window_alpha(1.5), 1.8125);
    assert_eq!(window_alpha(2.0), 2.9500000000000002);
}

#[test]
fn edge_nan_infinity_extremes() {
    assert!(window_alpha(f64::NAN).is_nan());
    assert_eq!(window_alpha(f64::INFINITY), f64::INFINITY);
    // (-Inf) ** 2 == +Inf (probe) → the result is +Inf.
    assert_eq!(window_alpha(f64::NEG_INFINITY), f64::INFINITY);
    assert_eq!(window_alpha(-0.0), 0.34999999999999998);
    assert_eq!(window_alpha(1e-300), 0.34999999999999998);
}

#[test]
fn purity_determinism() {
    let a = window_alpha(0.3);
    let b = window_alpha(0.3);
    assert_eq!(a.to_bits(), b.to_bits());
    let n1 = window_alpha(f64::NAN);
    let n2 = window_alpha(f64::NAN);
    assert!(n1.is_nan() && n2.is_nan());
    let z1 = window_alpha(-0.0);
    let z2 = window_alpha(-0.0);
    assert_eq!(z1.to_bits(), z2.to_bits());
}

#[test]
fn family_siblings_ordering() {
    // window > layer on the whole [0, 1] range (factor gap 0.15 -
    // 0.03·li² > 0 for li² < 5).
    for li in [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0] {
        assert!(window_alpha(li) > layer_alpha(li));
    }
    // The translucent/window CROSSING (li ≈ 0.898): below it window
    // trails translucent, at/above it window leads (probe pins).
    for li in [0.0, 0.1, 0.25, 0.5, 0.75] {
        assert!(window_alpha(li) < translucent_layer_alpha(li));
    }
    assert!(window_alpha(0.9) > translucent_layer_alpha(0.9));
    assert!(window_alpha(1.0) > translucent_layer_alpha(1.0));
    // Endpoint pins.
    assert_eq!(window_alpha(1.0), 1.0);
    assert_eq!(translucent_layer_alpha(1.0), 0.88);
    assert_eq!(layer_alpha(1.0), 0.87999999999999989);
}
