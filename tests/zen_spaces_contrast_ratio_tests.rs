// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `contrastRatio` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1759` (Q2474): WCAG contrast
// `(brightest + 0.05) / (darkest + 0.05)` over the two luminances with
// `Math.max`/`Math.min` NaN propagation (probe). Probe pins: white/
// black → EXACTLY 21, equal luminances → 1, NaN in either input → NaN.
// Expected values pinned by local Node v24 host-language probes; NOT
// original-code runs.
use rewritten_rust::zen::spaces::contrast_ratio;

#[test]
fn unit_anchors() {
    // Probe: cr(white, black) = 21 exactly — (1 + 0.05) / (0 + 0.05).
    assert_eq!(contrast_ratio([255.0, 255.0, 255.0], [0.0, 0.0, 0.0]), 21.0);
    // Probe: symmetry for the anchor pair.
    assert_eq!(contrast_ratio([0.0, 0.0, 0.0], [255.0, 255.0, 255.0]), 21.0);
    // Probe: equal luminances → 1 (identical numerator/denominator).
    assert_eq!(
        contrast_ratio([255.0, 255.0, 255.0], [255.0, 255.0, 255.0]),
        1.0
    );
    assert_eq!(contrast_ratio([0.0, 0.0, 0.0], [0.0, 0.0, 0.0]), 1.0);
}

#[test]
fn symmetry_domain() {
    // The ratio is symmetric in its arguments for non-NaN luminances
    // (max/min swap together; the formula is order-free).
    let pairs: [([f64; 3], [f64; 3]); 4] = [
        ([128.0, 128.0, 128.0], [64.0, 64.0, 64.0]),
        ([255.0, 0.0, 0.0], [0.0, 255.0, 0.0]),
        ([10.0, 20.0, 30.0], [200.0, 100.0, 50.0]),
        ([-10.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
    ];
    for (a, b) in pairs {
        let forward = contrast_ratio(a, b);
        let backward = contrast_ratio(b, a);
        assert_eq!(forward.to_bits(), backward.to_bits());
        assert!(forward >= 1.0);
    }
}

#[test]
fn gray_pair_pin() {
    // Probe: cr(gray128, gray64) = 2.6252781873477753.
    assert_eq!(
        contrast_ratio([128.0, 128.0, 128.0], [64.0, 64.0, 64.0]),
        2.6252781873477753
    );
    // The order does not matter (same bits).
    assert_eq!(
        contrast_ratio([64.0, 64.0, 64.0], [128.0, 128.0, 128.0]),
        2.6252781873477753
    );
}

#[test]
fn nan_propagation() {
    // JS Math.max/min NaN-propagate: a NaN channel in EITHER input
    // poisons the whole ratio (probe: both orders).
    assert!(contrast_ratio([f64::NAN, 0.0, 0.0], [0.0, 0.0, 0.0]).is_nan());
    assert!(contrast_ratio([255.0, 255.0, 255.0], [f64::NAN, 0.0, 0.0]).is_nan());
    assert!(contrast_ratio([f64::NAN, 0.0, 0.0], [f64::NAN, 0.0, 0.0]).is_nan());
}

#[test]
fn edge_infinity_negative_luminance() {
    // +Infinity luminance → +Infinity ratio (probe).
    assert_eq!(
        contrast_ratio([f64::INFINITY, 0.0, 0.0], [0.0, 0.0, 0.0]),
        f64::INFINITY
    );
    // Negative-channel luminance (linear branch) < 0: the ratio stays
    // finite and >= 1 (probe: 1.0130747091092471 — the darkest term
    // shrinks the denominator).
    assert_eq!(
        contrast_ratio([-10.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
        1.0130747091092471
    );
}

#[test]
fn purity_determinism() {
    let a = contrast_ratio([200.0, 100.0, 50.0], [50.0, 100.0, 200.0]);
    let b = contrast_ratio([200.0, 100.0, 50.0], [50.0, 100.0, 200.0]);
    assert_eq!(a.to_bits(), b.to_bits());
    let n1 = contrast_ratio([f64::NAN, 0.0, 0.0], [0.0, 0.0, 0.0]);
    let n2 = contrast_ratio([f64::NAN, 0.0, 0.0], [0.0, 0.0, 0.0]);
    assert!(n1.is_nan() && n2.is_nan());
}

#[test]
fn family_wcag_ladder() {
    // The classic WCAG anchors: white/black 21, gray-on-white below it,
    // and the 4.5 threshold region (probe-derived comparisons).
    let wb = contrast_ratio([255.0, 255.0, 255.0], [0.0, 0.0, 0.0]);
    let gray_white = contrast_ratio([128.0, 128.0, 128.0], [255.0, 255.0, 255.0]);
    let gray_black = contrast_ratio([128.0, 128.0, 128.0], [0.0, 0.0, 0.0]);
    assert!(wb > gray_white && wb > gray_black);
    assert!(gray_white >= 1.0 && gray_black >= 1.0);
    // The two grays straddle: black-side ratio exceeds white-side.
    assert!(gray_black > gray_white);
}
