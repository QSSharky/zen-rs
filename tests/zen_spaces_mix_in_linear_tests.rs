// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `mixInLinear` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1563` (Q2458): per-channel lerp
// in sRGB-LIGHT space through the B081 conversions (channels 0–255). The
// B081 round-trip quirks propagate: t=1 white→white gives
// 254.99999999999997 (the to_gamma(1) tail), t=0 is NOT the identity for
// every channel, and the lerp is not bitwise symmetric (t=0.25 vs t=0.75
// differ by 1 ulp). Expected values pinned by local Node v24 host-language
// probes plus the B081 Rust-vs-JS grid methodology; NOT original-code runs.
use rewritten_rust::zen::spaces::{mix_in_linear, mix_in_oklab};

#[test]
fn unit_anchors() {
    assert_eq!(
        mix_in_linear([0.0, 0.0, 0.0], [255.0, 255.0, 255.0], 0.5),
        [187.51603067837462, 187.51603067837462, 187.51603067837462]
    );
    assert_eq!(
        mix_in_linear([128.0, 128.0, 128.0], [64.0, 64.0, 64.0], 0.5),
        [102.25309029596828, 102.25309029596828, 102.25309029596828]
    );
    // t=0 on the black-white pair IS the identity.
    assert_eq!(
        mix_in_linear([0.0, 0.0, 0.0], [255.0, 255.0, 255.0], 0.0),
        [0.0, 0.0, 0.0]
    );
}

#[test]
fn t_endpoint_roundtrips() {
    // t=1 white→white: the B081 to_gamma(1) tail quirk, NOT 255.
    assert_eq!(
        mix_in_linear([0.0, 0.0, 0.0], [255.0, 255.0, 255.0], 1.0),
        [254.99999999999997, 254.99999999999997, 254.99999999999997]
    );
    // t=1 on the 100/150/200 pair: near-identity with rounding noise.
    assert_eq!(
        mix_in_linear([100.0, 150.0, 200.0], [10.0, 20.0, 30.0], 1.0),
        [10.000000000000018, 20.000000000000036, 30.000000000000007]
    );
    // t=0 is NOT the identity for every channel (probe): 255 and 50
    // round-trip inexact, 64 and 128 exact.
    assert_eq!(
        mix_in_linear([255.0, 0.0, 0.0], [0.0, 0.0, 255.0], 0.0),
        [254.99999999999997, 0.0, 0.0]
    );
    assert_eq!(
        mix_in_linear([200.0, 100.0, 50.0], [50.0, 100.0, 200.0], 0.0),
        [200.0, 100.0, 50.000000000000007]
    );
    assert_eq!(
        mix_in_linear([128.0, 128.0, 128.0], [64.0, 64.0, 64.0], 1.0),
        [64.0, 64.0, 64.0]
    );
}

#[test]
fn domain_grid() {
    assert_eq!(
        mix_in_linear([100.0, 150.0, 200.0], [10.0, 20.0, 30.0], 0.25),
        [87.453316084723070, 131.93386930660884, 176.41470778552414]
    );
    assert_eq!(
        mix_in_linear([100.0, 150.0, 200.0], [10.0, 20.0, 30.0], 0.75),
        [51.836339599016299, 80.619117258207908, 109.40339937398377]
    );
    // ASYMMETRY quirk (probe): the same channel at t=0.25 vs t=0.75 of
    // the reversed pair differs by 1 ulp (...59 vs ...56).
    assert_eq!(
        mix_in_linear([200.0, 100.0, 50.0], [50.0, 100.0, 200.0], 0.25),
        [177.27167529390911, 100.0, 114.01513132183159]
    );
    assert_eq!(
        mix_in_linear([200.0, 100.0, 50.0], [50.0, 100.0, 200.0], 0.75),
        [114.01513132183156, 100.0, 177.27167529390911]
    );
    assert_eq!(
        mix_in_linear([128.0, 128.0, 128.0], [64.0, 64.0, 64.0], 0.25),
        [116.02026556910758, 116.02026556910758, 116.02026556910758]
    );
}

#[test]
fn channel_independence() {
    // Linear-light mixing keeps channels INDEPENDENT: the zero middle
    // channel stays zero (contrast with the Oklab mix, which couples).
    assert_eq!(
        mix_in_linear([255.0, 0.0, 0.0], [0.0, 0.0, 255.0], 0.25),
        [224.61038037802643, 0.0, 136.96017627321453]
    );
    assert_eq!(
        mix_in_linear([255.0, 0.0, 0.0], [0.0, 0.0, 255.0], 0.5),
        [187.51603067837462, 0.0, 187.51603067837462]
    );
    assert_eq!(
        mix_in_linear([255.0, 0.0, 0.0], [0.0, 0.0, 255.0], 1.0),
        [0.0, 0.0, 254.99999999999997]
    );
}

#[test]
fn edge_nan_infinity_extremes() {
    // A NaN channel poisons ONLY that channel (probe); the other two
    // keep their exact values. Element-wise checks (array == with NaN
    // inside would compare NaN == NaN as false).
    let nan_mix = mix_in_linear([f64::NAN, 0.0, 0.0], [10.0, 20.0, 30.0], 0.5);
    assert!(nan_mix[0].is_nan());
    assert_eq!(nan_mix[1], 11.464949145364544);
    assert_eq!(nan_mix[2], 18.956484529747954);
    // An Infinity channel gives Inf - Inf → NaN for that channel.
    let inf_mix = mix_in_linear([f64::INFINITY, 0.0, 0.0], [10.0, 20.0, 30.0], 0.5);
    assert!(inf_mix[0].is_nan());
    assert_eq!(inf_mix[1], 11.464949145364544);
    assert_eq!(inf_mix[2], 18.956484529747954);
    // Negative channels floor to 0 at the linear_to_srgb clamp.
    assert_eq!(
        mix_in_linear([-100.0, 0.0, 0.0], [10.0, 20.0, 30.0], 0.5),
        [0.0, 11.464949145364544, 18.956484529747954]
    );
    // t=NaN poisons all channels; t=2 extrapolates then clamps to 255.
    let t_nan = mix_in_linear([0.0, 0.0, 0.0], [255.0, 255.0, 255.0], f64::NAN);
    assert!(t_nan.iter().all(|v| v.is_nan()));
    assert_eq!(
        mix_in_linear([0.0, 0.0, 0.0], [255.0, 255.0, 255.0], 2.0),
        [255.0, 255.0, 255.0]
    );
}

#[test]
fn purity_determinism() {
    let a = mix_in_linear([100.0, 150.0, 200.0], [10.0, 20.0, 30.0], 0.5);
    let b = mix_in_linear([100.0, 150.0, 200.0], [10.0, 20.0, 30.0], 0.5);
    assert_eq!(a, b);
    for (x, y) in a.iter().zip(b.iter()) {
        assert_eq!(x.to_bits(), y.to_bits());
    }
    let n1 = mix_in_linear([f64::NAN, 0.0, 0.0], [10.0, 20.0, 30.0], 0.5);
    let n2 = mix_in_linear([f64::NAN, 0.0, 0.0], [10.0, 20.0, 30.0], 0.5);
    assert!(n1[0].is_nan() && n2[0].is_nan());
}

#[test]
fn family_oklab_contrast() {
    // The two mixes live in DIFFERENT spaces: on the black-white pair at
    // t=0.5 the Oklab mix is far darker (perceptually uniform) than the
    // linear-light mix (probe pins both).
    assert_eq!(
        mix_in_linear([0.0, 0.0, 0.0], [255.0, 255.0, 255.0], 0.5),
        [187.51603067837462, 187.51603067837462, 187.51603067837462]
    );
    assert_eq!(
        mix_in_oklab([0.0, 0.0, 0.0], [255.0, 255.0, 255.0], 0.5),
        [99.086082333884519, 99.086078127763514, 99.086066742571475]
    );
    // At t=1 the white round-trip differs per space: linear gives the
    // uniform 254.99999999999997, Oklab the B081 asymmetric triple.
    assert_eq!(
        mix_in_oklab([0.0, 0.0, 0.0], [255.0, 255.0, 255.0], 1.0),
        [255.0, 254.99999779033007, 254.99997071162727]
    );
    // The gray pair at t=0.5: linear 102.25 vs Oklab 95.05 (probe).
    assert!(
        mix_in_oklab([128.0, 128.0, 128.0], [64.0, 64.0, 64.0], 0.5)[0]
            < mix_in_linear([128.0, 128.0, 128.0], [64.0, 64.0, 64.0], 0.5)[0]
    );
}
