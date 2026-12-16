// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `layerAlpha` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1523` (Q2452): alpha of the
// colour layer over the underlay, `0.2 + (0.88 - 0.2) * li ** 2`. Probe
// quirk: `0.88 - 0.2` is `0.67999999999999994`, so the li=1 endpoint is
// `0.87999999999999989`, NOT `0.88`. Expected values pinned by local
// Node v24 host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::{layer_alpha, translucent_layer_alpha, window_alpha};

#[test]
fn unit_anchors() {
    assert_eq!(layer_alpha(0.0), 0.20000000000000001);
    assert_eq!(layer_alpha(0.5), 0.37);
    assert_eq!(layer_alpha(1.0), 0.87999999999999989);
}

#[test]
fn domain_grid() {
    assert_eq!(layer_alpha(0.1), 0.20680000000000001);
    assert_eq!(layer_alpha(0.25), 0.24249999999999999);
    assert_eq!(layer_alpha(0.3), 0.26119999999999999);
    assert_eq!(layer_alpha(0.7), 0.53319999999999990);
    assert_eq!(layer_alpha(0.75), 0.58250000000000002);
    assert_eq!(layer_alpha(0.9), 0.75079999999999991);
}

#[test]
fn constant_rounding_quirk() {
    // THE flagship quirk: the (0.88 - 0.2) factor is 0.67999999999999994
    // (probe: `(0.88 - 0.2) === 0.68` is FALSE), so the li=1 endpoint
    // misses its constant.
    assert_eq!(layer_alpha(1.0), 0.87999999999999989);
    assert_ne!(layer_alpha(1.0), 0.88);
    // At li=0 the squared factor vanishes (product +0), so the result is
    // the constant EXACTLY — the probe display 0.20000000000000001 IS
    // the 17-digit rendering of 0.2; the quirk bites at li != 0 only.
    assert_eq!(layer_alpha(0.0), 0.2);
    // The 0.1 grid point shows the squared-factor rounding: 0.1 ** 2 is
    // 0.010000000000000002 (probe), giving 0.20680000000000001.
    assert_eq!(layer_alpha(0.1), 0.20680000000000001);
}

#[test]
fn negative_and_overrange() {
    // The square makes negative intensities mirror positives.
    assert_eq!(layer_alpha(-0.5), 0.37);
    // Over-range intensities extrapolate (no clamp in the getter).
    assert_eq!(layer_alpha(1.5), 1.7299999999999998);
    assert_eq!(layer_alpha(2.0), 2.9199999999999999);
}

#[test]
fn edge_nan_infinity_extremes() {
    assert!(layer_alpha(f64::NAN).is_nan());
    assert_eq!(layer_alpha(f64::INFINITY), f64::INFINITY);
    // (-Inf) ** 2 == +Inf (probe) → the result is +Inf.
    assert_eq!(layer_alpha(f64::NEG_INFINITY), f64::INFINITY);
    // -0 and 1e-300 square to +0 → the minimum constant.
    assert_eq!(layer_alpha(-0.0), 0.20000000000000001);
    assert_eq!(layer_alpha(1e-300), 0.20000000000000001);
}

#[test]
fn purity_determinism() {
    let a = layer_alpha(0.3);
    let b = layer_alpha(0.3);
    assert_eq!(a.to_bits(), b.to_bits());
    let n1 = layer_alpha(f64::NAN);
    let n2 = layer_alpha(f64::NAN);
    assert!(n1.is_nan() && n2.is_nan());
    let z1 = layer_alpha(-0.0);
    let z2 = layer_alpha(-0.0);
    assert_eq!(z1.to_bits(), z2.to_bits());
}

#[test]
fn family_translucent_window() {
    // The sibling getters share the shape but differ in constants: at
    // li=1 translucent lands EXACTLY on 0.88 and window on 1.0 (probe).
    assert_eq!(translucent_layer_alpha(1.0), 0.88);
    assert_eq!(window_alpha(1.0), 1.0);
    // Minimum constants at li=0 (each with its own rounding).
    assert_eq!(layer_alpha(0.0), 0.20000000000000001);
    assert_eq!(translucent_layer_alpha(0.0), 0.84999999999999998);
    assert_eq!(window_alpha(0.0), 0.34999999999999998);
    // Ordering on the grid BELOW the translucent/window crossing
    // (li < sqrt(0.5/0.62) ≈ 0.898): translucent > window > layer.
    for li in [0.1, 0.25, 0.5, 0.75] {
        assert!(translucent_layer_alpha(li) > window_alpha(li));
        assert!(window_alpha(li) > layer_alpha(li));
    }
    // CROSSING quirk (probe): at li=0.9 translucent FALLS BELOW window —
    // 0.87429999999999997 < 0.87650000000000006.
    assert!(translucent_layer_alpha(0.9) < window_alpha(0.9));
    // window > layer holds on the whole [0, 1] range (factor gap 0.15).
    for li in [0.1, 0.25, 0.5, 0.75, 0.9, 1.0] {
        assert!(window_alpha(li) > layer_alpha(li));
    }
}
