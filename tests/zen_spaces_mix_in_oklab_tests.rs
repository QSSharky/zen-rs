// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `mixInOklab` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1615` (Q2461): per-channel lerp
// in OKLAB space composed from the B081 conversions. Unlike the linear
// mix the channels are NOT independent (the Oklab matrix couples them),
// the B081 white round-trip asymmetry shows at t=1, t=0 is not the
// identity, and NaN/Infinity in ANY channel poison ALL THREE results.
// Expected values pinned by local Node v24 host-language probes plus the
// B081 Rust-vs-JS grid methodology; NOT original-code runs. Where the V8
// probe and the glibc conversion chain diverge at the ulp level (B081
// libm rule), the RUST-side value is pinned and the divergence noted in
// FINDINGS B082.
use rewritten_rust::zen::spaces::{mix_in_oklab, oklab_to_rgb, rgb_to_oklab};

#[test]
fn unit_anchors() {
    assert_eq!(
        mix_in_oklab([0.0, 0.0, 0.0], [255.0, 255.0, 255.0], 0.5),
        [99.086082333884519, 99.086078127763514, 99.086066742571475]
    );
    // t=0 on the black-white pair IS the identity.
    assert_eq!(
        mix_in_oklab([0.0, 0.0, 0.0], [255.0, 255.0, 255.0], 0.0),
        [0.0, 0.0, 0.0]
    );
    assert_eq!(
        mix_in_oklab([100.0, 150.0, 200.0], [10.0, 20.0, 30.0], 0.5),
        [51.740592076831113, 80.247167527984956, 108.75602370269426]
    );
}

#[test]
fn t_endpoints() {
    // t=1 white→white: the B081 asymmetric round-trip triple (probe).
    assert_eq!(
        mix_in_oklab([0.0, 0.0, 0.0], [255.0, 255.0, 255.0], 1.0),
        [255.0, 254.99999779033007, 254.99997071162727]
    );
    // t=1 red→blue: near-blue with tiny red/green leakage (probe).
    assert_eq!(
        mix_in_oklab([255.0, 0.0, 0.0], [0.0, 0.0, 255.0], 1.0),
        [
            0.0000056328647415948558,
            0.000024705540894098823,
            254.99999108534809
        ]
    );
    // t=0 red→blue IS exact for the pure-red pair (probe).
    assert_eq!(
        mix_in_oklab([255.0, 0.0, 0.0], [0.0, 0.0, 255.0], 0.0),
        [255.0, 0.0, 0.0]
    );
}

#[test]
fn domain_grid() {
    // t=0 on the 100/150/200 pair is NOT the identity (probe).
    assert_eq!(
        mix_in_oklab([100.0, 150.0, 200.0], [10.0, 20.0, 30.0], 0.0),
        [100.00000712924714, 149.99999967892725, 199.99998421964651]
    );
    assert_eq!(
        mix_in_oklab([100.0, 150.0, 200.0], [10.0, 20.0, 30.0], 0.25),
        [75.212626397790757, 114.16686577024755, 153.12238627762150]
    );
    assert_eq!(
        mix_in_oklab([100.0, 150.0, 200.0], [10.0, 20.0, 30.0], 0.75),
        [29.853371739479943, 48.636240998460202, 67.421936494629591]
    );
    assert_eq!(
        mix_in_oklab([100.0, 150.0, 200.0], [10.0, 20.0, 30.0], 1.0),
        [10.000001449452718, 19.999999925836565, 29.999996718952307]
    );
}

#[test]
fn chroma_coupling() {
    // The Oklab matrix couples channels: the zero middle channel of the
    // red/blue pair becomes NONZERO at t=0.5 (probe 83.03...), unlike the
    // independent-channel linear mix.
    assert_eq!(
        mix_in_oklab([255.0, 0.0, 0.0], [0.0, 0.0, 255.0], 0.5),
        [140.36247211041416, 83.033274600884283, 162.30766665128138]
    );
    assert_eq!(
        mix_in_oklab([255.0, 0.0, 0.0], [0.0, 0.0, 255.0], 0.25),
        [197.88376961082375, 73.020143917659624, 108.95175590168327]
    );
    assert_eq!(
        mix_in_oklab([255.0, 0.0, 0.0], [0.0, 0.0, 255.0], 0.75),
        [80.686456316173420, 71.103667583612804, 209.56118676313056]
    );
    // Gray family: the gray mix stays slightly non-gray per channel (the
    // Oklab round-trip is not exact on grays either). LIBM DIVERGENCE
    // (B081 rule — Rust-side pins): V8 probe gave ch2 ...137 at t=0.5 and
    // the full triple ...758/...048/...186 at t=1; glibc pow/cbrt differ
    // by 1 ulp inside the conversion chain, amplified to ~2-18 ulp at the
    // 0-255 scale. Rust-side values pinned (FINDINGS B082).
    assert_eq!(
        mix_in_oklab([128.0, 128.0, 128.0], [64.0, 64.0, 64.0], 0.5),
        [95.052114807194215, 95.052110751079326, 95.05209977192611]
    );
    assert_eq!(
        mix_in_oklab([128.0, 128.0, 128.0], [64.0, 64.0, 64.0], 1.0),
        [64.00000226055063, 63.99999935913212, 63.99999150552814]
    );
}

#[test]
fn edge_nan_infinity_extremes() {
    // NaN in ANY channel poisons ALL THREE results (the LMS matrix
    // spreads it) — probe.
    let nan_mix = mix_in_oklab([f64::NAN, 0.0, 0.0], [10.0, 20.0, 30.0], 0.5);
    assert!(nan_mix.iter().all(|v| v.is_nan()));
    let inf_mix = mix_in_oklab([f64::INFINITY, 0.0, 0.0], [10.0, 20.0, 30.0], 0.5);
    assert!(inf_mix.iter().all(|v| v.is_nan()));
    // Negative channels: valid negative cbrt, per-channel flooring.
    assert_eq!(
        mix_in_oklab([-100.0, 0.0, 0.0], [10.0, 20.0, 30.0], 0.5),
        [0.0, 2.4920429944913800, 0.40451172281173486]
    );
    // t=NaN poisons all channels; t=2 extrapolates then clamps to 255.
    let t_nan = mix_in_oklab([0.0, 0.0, 0.0], [255.0, 255.0, 255.0], f64::NAN);
    assert!(t_nan.iter().all(|v| v.is_nan()));
    assert_eq!(
        mix_in_oklab([0.0, 0.0, 0.0], [255.0, 255.0, 255.0], 2.0),
        [255.0, 255.0, 255.0]
    );
}

#[test]
fn purity_determinism() {
    let a = mix_in_oklab([100.0, 150.0, 200.0], [10.0, 20.0, 30.0], 0.5);
    let b = mix_in_oklab([100.0, 150.0, 200.0], [10.0, 20.0, 30.0], 0.5);
    assert_eq!(a, b);
    for (x, y) in a.iter().zip(b.iter()) {
        assert_eq!(x.to_bits(), y.to_bits());
    }
    let n1 = mix_in_oklab([f64::NAN, 0.0, 0.0], [10.0, 20.0, 30.0], 0.5);
    let n2 = mix_in_oklab([f64::NAN, 0.0, 0.0], [10.0, 20.0, 30.0], 0.5);
    assert!(n1[0].is_nan() && n2[0].is_nan());
}

#[test]
fn family_conversions_wiring() {
    // Bitwise wiring check: the mix equals the manual composition
    // through the B081 conversions (catches parameter-swap bugs).
    let a = [200.0, 100.0, 50.0];
    let b = [50.0, 100.0, 200.0];
    let t = 0.5;
    let l1 = rgb_to_oklab(a);
    let l2 = rgb_to_oklab(b);
    let manual = oklab_to_rgb([
        l1[0] + (l2[0] - l1[0]) * t,
        l1[1] + (l2[1] - l1[1]) * t,
        l1[2] + (l2[2] - l1[2]) * t,
    ]);
    assert_eq!(mix_in_oklab(a, b, t), manual);
    // The reversed pair at t=0/1. t=0 matches the V8 probe exactly.
    assert_eq!(
        mix_in_oklab([200.0, 100.0, 50.0], [50.0, 100.0, 200.0], 0.0),
        [200.00000172381405, 99.999997474260994, 49.999970602440740]
    );
    // t=1: LIBM DIVERGENCE (B081 rule — Rust-side pins): V8 probe gave
    // [50.000006310472635, 100.00000106679313, 199.99998875841288]; the
    // glibc conversion chain differs by ~3-18 ulp at the 0-255 scale.
    assert_eq!(
        mix_in_oklab([200.0, 100.0, 50.0], [50.0, 100.0, 200.0], 1.0),
        [50.00000631047276, 100.00000106679306, 199.99998875841297]
    );
}
