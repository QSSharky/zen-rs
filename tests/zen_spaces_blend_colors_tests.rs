// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `blendColors` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1767` (Q2475): per-channel
// `Math.round(rgb1[i] * p + rgb2[i] * (1 - p))` with `p = percentage /
// 100` being the WEIGHT OF RGB1 (probe: p=0 → rgb2, p=100 → rgb1).
// Rounding goes through JS `Math.round` (ties toward +∞, `-0` results
// for negatives — probe pins 127.5→128, 0.5→1, -127.5→-127). Expected
// values pinned by local Node v24 host-language probes; NOT original-code
// runs.
use rewritten_rust::zen::spaces::blend_colors;

#[test]
fn unit_anchors() {
    // Probe: blend(red, green, 50) = [128, 128, 0] — 127.5 ties to 128.
    assert_eq!(
        blend_colors([255.0, 0.0, 0.0], [0.0, 255.0, 0.0], 50.0),
        [128.0, 128.0, 0.0]
    );
    // Probe: the gray identity blend.
    assert_eq!(
        blend_colors([128.0, 128.0, 128.0], [128.0, 128.0, 128.0], 50.0),
        [128.0, 128.0, 128.0]
    );
}

#[test]
fn percentage_endpoints() {
    // p is the weight of rgb1: p=0 → rgb2, p=100 → rgb1 (probe pins
    // both endpoints — the OPPOSITE reading of mix functions).
    assert_eq!(
        blend_colors([255.0, 0.0, 0.0], [0.0, 255.0, 0.0], 0.0),
        [0.0, 255.0, 0.0]
    );
    assert_eq!(
        blend_colors([255.0, 0.0, 0.0], [0.0, 255.0, 0.0], 100.0),
        [255.0, 0.0, 0.0]
    );
    // p=50 on the unit pair: 0.5 ties toward +∞ → 1.
    assert_eq!(
        blend_colors([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], 50.0),
        [1.0, 1.0, 1.0]
    );
    // 2.5 → 3 (probe), 1.5 → 2 (probe).
    assert_eq!(blend_colors([2.0, 0.0, 0.0], [3.0, 0.0, 0.0], 50.0)[0], 3.0);
    assert_eq!(blend_colors([1.0, 0.0, 0.0], [2.0, 0.0, 0.0], 50.0)[0], 2.0);
}

#[test]
fn rounding_ties_toward_positive_infinity() {
    // JS Math.round: half ties go toward +∞ — BOTH signs (probe:
    // 2.5 → 3, -2.5 → -2, 0.5 → 1, -0.5 → -0).
    // Negative half-tie: -127.5 → -127 (probe: blend red/green at -50).
    let neg = blend_colors([255.0, 0.0, 0.0], [0.0, 255.0, 0.0], -50.0);
    assert_eq!(neg[0], -127.0);
    assert_eq!(neg[1], 383.0);
    assert_eq!(neg[2], 0.0);
}

#[test]
fn negative_zero_results() {
    // A value in [-0.5, 0) rounds to NEGATIVE zero (probe: -0.3 → -0;
    // the blend at 50% of rgb2=-0.6 gives -0.3).
    let z = blend_colors([0.0, 0.0, 0.0], [-0.6, 0.0, 0.0], 50.0);
    assert_eq!(z[0], 0.0);
    assert!(z[0].is_sign_negative());
    // 50.5% on the unit pair: 0.495 → 0 (probe).
    let p505 = blend_colors([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], 50.5);
    assert_eq!(p505, [0.0, 0.0, 0.0]);
}

#[test]
fn edge_nan_and_extremes() {
    // A NaN percentage poisons all three channels (probe).
    let nan = blend_colors([255.0, 0.0, 0.0], [0.0, 255.0, 0.0], f64::NAN);
    assert!(nan.iter().all(|v| v.is_nan()));
    // Percentage extremes extrapolate then round (no clamping in the
    // original): p=2 → rgb2*−1 + rgb1*2... (255*2 + 0*(-1) = 510).
    assert_eq!(
        blend_colors([255.0, 0.0, 0.0], [0.0, 0.0, 0.0], 200.0)[0],
        510.0
    );
}

#[test]
fn purity_determinism() {
    let a = blend_colors([100.0, 150.0, 200.0], [10.0, 20.0, 30.0], 25.0);
    let b = blend_colors([100.0, 150.0, 200.0], [10.0, 20.0, 30.0], 25.0);
    for (x, y) in a.iter().zip(b.iter()) {
        assert_eq!(x.to_bits(), y.to_bits());
    }
    let n1 = blend_colors([f64::NAN, 0.0, 0.0], [10.0, 0.0, 0.0], 50.0);
    let n2 = blend_colors([f64::NAN, 0.0, 0.0], [10.0, 0.0, 0.0], 50.0);
    assert!(n1[0].is_nan() && n2[0].is_nan());
}

#[test]
fn family_quarter_grid() {
    // The 25%/75% grid on the 100/150/200 pair (probe pins all six
    // values — several exact half-ties: 32.5→33, 52.5→53, 72.5→73,
    // 77.5→78, 117.5→118, 157.5→158).
    assert_eq!(
        blend_colors([100.0, 150.0, 200.0], [10.0, 20.0, 30.0], 25.0),
        [33.0, 53.0, 73.0]
    );
    assert_eq!(
        blend_colors([100.0, 150.0, 200.0], [10.0, 20.0, 30.0], 75.0),
        [78.0, 118.0, 158.0]
    );
    // The grid is NOT symmetric under pair reversal at ties (the weight
    // p belongs to rgb1): reversing the pair mirrors 100 - p.
    assert_eq!(
        blend_colors([10.0, 20.0, 30.0], [100.0, 150.0, 200.0], 75.0),
        [33.0, 53.0, 73.0]
    );
}
