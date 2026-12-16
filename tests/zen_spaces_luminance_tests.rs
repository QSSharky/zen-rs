// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `luminance` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1749` (Q2472): WCAG relative
// luminance — per channel `v/255`, threshold `<= 0.03928` INCLUSIVE
// (WCAG-legacy constant, NOT the sRGB-spec 0.04045), linear vs pow-2.4
// branch, weighted sum 0.2126/0.7152/0.0722 (left-associative). Probe
// pins: black → 0, white → EXACTLY 1, primaries → their coefficient,
// negative channels take the linear branch, NaN/Inf propagate. Expected
// values pinned by local Node v24 host-language probes; NOT original-code
// runs.
use rewritten_rust::zen::spaces::{contrast_ratio, luminance};

#[test]
fn unit_anchors() {
    assert_eq!(luminance([0.0, 0.0, 0.0]), 0.0);
    // The weighted constants sum to exactly 1.0 in f64 (probe).
    assert_eq!(luminance([255.0, 255.0, 255.0]), 1.0);
    // Pure primaries hit their coefficient exactly (other channels 0).
    assert_eq!(luminance([255.0, 0.0, 0.0]), 0.2126);
    assert_eq!(luminance([0.0, 255.0, 0.0]), 0.7152);
    assert_eq!(luminance([0.0, 0.0, 255.0]), 0.0722);
}

#[test]
fn threshold_branches() {
    // The boundary sits at v ≈ 10.0164 (v/255 == 0.03928).
    // v=10: 0.039215... <= 0.03928 → LINEAR branch (probe).
    assert_eq!(luminance([10.0, 10.0, 10.0]), 0.003035269835488375);
    // v=10.02: 0.039294... > 0.03928 → POW branch (probe).
    assert_eq!(luminance([10.02, 10.02, 10.02]), 0.00304058493374619);
    // A zero channel contributes exactly 0 via the linear branch.
    assert_eq!(luminance([0.0, 255.0, 0.0]), 0.7152);
}

#[test]
fn negative_channels_linear_branch() {
    // Negative v/255 satisfies v <= 0.03928 → linear branch → negative
    // contribution (probe: -0.0006452983670248285).
    assert_eq!(luminance([-10.0, 0.0, 0.0]), -0.0006452983670248285);
    // Mixed negative/positive: the red term pulls below the green/blue.
    let mixed = luminance([-10.0, 255.0, 0.0]);
    assert!(mixed < 0.7152);
}

#[test]
fn signed_zero_edge() {
    // -0/255 = -0, the linear branch keeps -0, the weighted sum of -0s
    // is -0 (probe: negative zero).
    let z = luminance([-0.0, -0.0, -0.0]);
    assert_eq!(z, 0.0);
    assert!(z.is_sign_negative());
}

#[test]
fn edge_nan_infinity_extremes() {
    // NaN channel → NaN result (pow branch: NaN <= x is false).
    assert!(luminance([f64::NAN, 0.0, 0.0]).is_nan());
    // +Infinity → +Infinity (probe); the pow branch gets +Inf.
    assert_eq!(luminance([f64::INFINITY, 0.0, 0.0]), f64::INFINITY);
    // -Infinity → linear branch (-Inf <= 0.03928) → -Inf.
    assert_eq!(luminance([f64::NEG_INFINITY, 0.0, 0.0]), f64::NEG_INFINITY);
}

#[test]
fn purity_determinism() {
    let a = luminance([128.0, 64.0, 200.0]);
    let b = luminance([128.0, 64.0, 200.0]);
    assert_eq!(a.to_bits(), b.to_bits());
    let n1 = luminance([f64::NAN, 0.0, 0.0]);
    let n2 = luminance([f64::NAN, 0.0, 0.0]);
    assert!(n1.is_nan() && n2.is_nan());
}

#[test]
fn family_gray_and_contrast_wiring() {
    // Gray ladder (probe pins the mid value).
    assert_eq!(luminance([128.0, 128.0, 128.0]), 0.21586050011389923);
    // Monotonic in the channel value (gray family).
    let low = luminance([50.0, 50.0, 50.0]);
    let mid = luminance([128.0, 128.0, 128.0]);
    let high = luminance([200.0, 200.0, 200.0]);
    assert!(low < mid && mid < high);
    // Feeds contrast_ratio (probe: the gray pair ratio).
    assert_eq!(
        contrast_ratio([128.0, 128.0, 128.0], [64.0, 64.0, 64.0]),
        2.6252781873477753
    );
}
