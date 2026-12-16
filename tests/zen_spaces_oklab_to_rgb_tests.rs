// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `oklabToRgb` —
// `src/zen/spaces/ZenGradientGenerator.mjs:88` (Q2394): Oklab back to the
// 0-255 channel scale (inverse LMS cubes via `x ** 3`, then the clamped
// `linearToSrgb` per channel). Straight line: zero branches. `x ** 3` is
// modelled as `f64::powf(x, 3.0)` (negative base with integer exponent
// exact — probe: (-2)**3 == -8). Expected values pinned by local Node v24
// host-language probes plus a Rust-vs-JS grid harness; NOT original-code
// runs.
use rewritten_rust::zen::spaces::{oklab_to_rgb, rgb_to_oklab};

#[test]
fn unit_anchors() {
    // Black is the exact fixed point.
    assert_eq!(oklab_to_rgb([0.0, 0.0, 0.0]), [0.0, 0.0, 0.0]);
    // [1, 0, 0] inherits the to_gamma(1) quirk: every channel lands on
    // 254.99999999999997, NOT 255 (probe-confirmed).
    assert_eq!(
        oklab_to_rgb([1.0, 0.0, 0.0]),
        [254.99999999999997, 254.99999999999997, 254.99999999999997]
    );
    assert_eq!(
        oklab_to_rgb([0.5, 0.0, 0.0]),
        [99.08607905681527, 99.08607905681527, 99.08607905681527]
    );
}

#[test]
fn out_of_gamut_clamping() {
    // Far out of gamut clamps to white.
    assert_eq!(oklab_to_rgb([2.0, 0.0, 0.0]), [255.0, 255.0, 255.0]);
    // Negative L with zero chroma: cubes stay negative -> negative linear
    // channels -> clamped to 0 (probe: [-1,0,0] -> [0,0,0]).
    assert_eq!(oklab_to_rgb([-1.0, 0.0, 0.0]), [0.0, 0.0, 0.0]);
}

#[test]
fn grid_exact_values() {
    assert_eq!(
        oklab_to_rgb([0.3, 0.05, -0.02]),
        [63.133392959132706, 34.64778005728482, 55.06811168456273]
    );
    assert_eq!(
        oklab_to_rgb([0.7, -0.1, 0.08]),
        [110.87211336619234, 178.09087973416723, 101.34284384897802]
    );
    // ULP asymmetry showcase: the three LMS coefficient sums for [0.1,0,0]
    // each land on a slightly DIFFERENT f64 near 0.001, so the three
    // output channels differ in the last digits (both engines agree).
    assert_eq!(
        oklab_to_rgb([0.1, 0.0, 0.0]),
        [3.2946000000000004, 3.2946000000000018, 3.2946000000000009]
    );
    assert_eq!(
        oklab_to_rgb([0.9, 0.02, -0.05]),
        [221.90754315716194, 216.30513115269076, 255.0]
    );
}

#[test]
fn nan_infinity_extremes() {
    // NaN lab input poisons every channel.
    let a = oklab_to_rgb([f64::NAN, 0.0, 0.0]);
    assert!(a[0].is_nan() && a[1].is_nan() && a[2].is_nan());
    // +/-Infinity: the cubes give +/-Inf, the LMS matrix forms
    // Inf - Inf -> NaN (deterministic op order, both engines agree).
    let b = oklab_to_rgb([f64::INFINITY, 0.0, 0.0]);
    assert!(b[0].is_nan() && b[1].is_nan() && b[2].is_nan());
    let c = oklab_to_rgb([f64::NEG_INFINITY, 0.0, 0.0]);
    assert!(c[0].is_nan() && c[1].is_nan() && c[2].is_nan());
    // MAX lab: cube overflows to Inf -> same Inf - Inf path.
    let d = oklab_to_rgb([f64::MAX, 0.0, 0.0]);
    assert!(d[0].is_nan() && d[1].is_nan() && d[2].is_nan());
}

#[test]
fn subnormal_cube_underflow() {
    // Min subnormal lab input: the cube underflows to 0 in BOTH host
    // engines (the pow path, not the mathematically exact 1.2e-321) ->
    // zero linear channels -> black. Engine-deterministic, pinned.
    assert_eq!(oklab_to_rgb([5e-324, 0.0, 0.0]), [0.0, 0.0, 0.0]);
}

#[test]
fn purity_determinism() {
    let a = oklab_to_rgb([0.4, -0.05, 0.03]);
    let b = oklab_to_rgb([0.4, -0.05, 0.03]);
    for j in 0..3 {
        assert_eq!(a[j].to_bits(), b[j].to_bits());
    }
}

#[test]
fn family_roundtrip_rgb_to_oklab() {
    // White round-trip: rgb_to_oklab leaves ~1e-8 residuals, and the
    // return leg lands ASYMMETRICALLY (harness-pinned): the L channel's
    // LMS sums are pushed slightly ABOVE 1 by the a/b residuals, so it
    // returns above 255 and clamps to exactly 255; the a/b channels fall
    // ~1e-6 / ~1e-5 BELOW 255 — the residuals amplify through the
    // cube/matrix chain, far more than the 1-ulp 254.99999999999997 of
    // the [1,0,0] anchor.
    let white_lab = rgb_to_oklab([255.0, 255.0, 255.0]);
    assert_eq!(
        white_lab,
        [
            0.9999999934735462,
            8.095285553011422e-11,
            3.727390762708893e-8
        ]
    );
    let back = oklab_to_rgb(white_lab);
    assert_eq!(back[0], 255.0);
    assert_eq!(back[1], 254.99999779033007);
    assert_eq!(back[2], 254.99997071162727);
    // Black round-trip: exact fixed point.
    let black_lab = rgb_to_oklab([0.0, 0.0, 0.0]);
    assert_eq!(oklab_to_rgb(black_lab), [0.0, 0.0, 0.0]);
}
