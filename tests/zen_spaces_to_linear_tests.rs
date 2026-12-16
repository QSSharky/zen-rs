// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `toLinear` —
// `src/zen/spaces/ZenGradientGenerator.mjs:43` (Q2389): the sRGB transfer
// curve for one light channel. |c| picks the branch at 0.04045 (linear
// segment `a/12.92`, otherwise the 2.4-power curve `(a+0.055)/1.055)^2.4`),
// then the original sign is re-applied via JS `Math.sign` semantics.
// Expected values pinned by local Node v24 host-language probes plus a
// Rust-vs-JS grid harness (18 significant digits, IEEE-deterministic ops);
// NOT original-code runs.
use rewritten_rust::zen::spaces::{srgb_to_linear, to_linear};

fn is_neg_zero(f: f64) -> bool {
    f == 0.0 && f.is_sign_negative()
}

#[test]
fn unit_anchors() {
    assert_eq!(to_linear(0.0), 0.0);
    assert!(!is_neg_zero(to_linear(0.0)));
    assert_eq!(to_linear(1.0), 1.0);
    assert_eq!(to_linear(-1.0), -1.0);
    assert_eq!(to_linear(0.5), 0.21404114048223255);
    assert_eq!(to_linear(0.25), 0.05087608817155679);
    assert_eq!(to_linear(0.75), 0.5225215539683921);
    assert_eq!(to_linear(2.0), 4.953845751592042);
    assert_eq!(to_linear(0.1), 0.010022825574869039);
    assert_eq!(to_linear(0.05), 0.003935939504088967);
}

#[test]
fn branch_threshold_boundary() {
    // Exactly at 0.04045 the LINEAR segment wins (`<=`): 0.04045/12.92.
    assert_eq!(to_linear(0.04045), 0.0031308049535603713);
    // One tick above switches to the power branch.
    assert_eq!(to_linear(0.04046), 0.003131594552688991);
    // Far below the threshold stays linear.
    assert_eq!(to_linear(0.001), 0.00007739938080495357);
    assert_eq!(to_linear(0.0031309), 0.0002423297213622291);
    // Negative side mirrors the branch choice on |c|.
    assert_eq!(to_linear(-0.04045), -0.0031308049535603713);
    assert_eq!(to_linear(-0.04046), -0.003131594552688991);
}

#[test]
fn negative_symmetry_and_signed_zero() {
    // |c| drives the branch, sign(c) scales the result (probe-pinned).
    assert_eq!(to_linear(-0.5), -to_linear(0.5));
    assert_eq!(to_linear(-2.0), -4.953845751592042);
    // JS Math.sign keeps zero's sign: sign(-0) == -0 (probe), and the
    // linear segment yields +0, so -0 * +0 == -0 survives to the output.
    assert!(is_neg_zero(to_linear(-0.0)));
    assert!(!is_neg_zero(to_linear(0.0)));
}

#[test]
fn edge_nan_and_infinity_extremes() {
    // NaN: Math.sign(NaN) is NaN (probe), NaN propagates.
    assert!(to_linear(f64::NAN).is_nan());
    // Infinity: the power branch overflows to +Inf, sign preserves it.
    assert_eq!(to_linear(f64::INFINITY), f64::INFINITY);
    assert_eq!(to_linear(f64::NEG_INFINITY), f64::NEG_INFINITY);
    // MAX_VALUE: (MAX/1.055)^2.4 overflows to +Inf in BOTH host engines
    // (harness-confirmed; an earlier ambiguous probe reading is resolved).
    assert_eq!(to_linear(f64::MAX), f64::INFINITY);
    assert_eq!(to_linear(-f64::MAX), f64::NEG_INFINITY);
}

#[test]
fn subnormal_domain() {
    // 5e-324 is the min subnormal; /12.92 underflows below half of it -> 0.
    assert_eq!(to_linear(5e-324), 0.0);
    // 1e-320 lands in subnormal territory: the division result quantizes
    // to a multiple of the subnormal spacing (both engines agree).
    assert_eq!(to_linear(1e-320), 7.756830639707571e-322);
    // Normal tiny input: plain linear-segment scaling.
    assert_eq!(to_linear(1e-300), 7.739938080495357e-302);
    // 1e300 already overflows through the power branch.
    assert_eq!(to_linear(1e300), f64::INFINITY);
}

#[test]
fn purity_determinism() {
    // Same input twice -> bitwise identical results, including the
    // sign-carrying zero and NaN (no hidden state in the port).
    let a = to_linear(-0.4);
    let b = to_linear(-0.4);
    assert_eq!(a.to_bits(), b.to_bits());
    let n1 = to_linear(f64::NAN);
    let n2 = to_linear(f64::NAN);
    assert!(n1.is_nan() && n2.is_nan());
    let z1 = to_linear(-0.0);
    let z2 = to_linear(-0.0);
    assert_eq!(z1.to_bits(), z2.to_bits());
    assert!(is_neg_zero(z1));
}

#[test]
fn family_delegation_identity_and_adversarial_sweep() {
    // `srgbToLinear` (Q2391) is a pure delegation `toLinear(ch/255)` —
    // the identity must hold bitwise, including adversarial channels.
    for ch in [
        0.0,
        -0.0,
        1.0,
        64.0,
        128.0,
        200.0,
        255.0,
        256.0,
        500.0,
        -10.0,
        10.31475,
        f64::MAX,
        -f64::MAX,
        f64::INFINITY,
        f64::NEG_INFINITY,
        5e-324,
    ] {
        let direct = srgb_to_linear(ch);
        let via_to_linear = to_linear(ch / 255.0);
        assert_eq!(direct.to_bits(), via_to_linear.to_bits(), "ch={ch}");
    }
    // NaN channel: NaN on both sides of the identity.
    assert!(srgb_to_linear(f64::NAN).is_nan());
    assert!(to_linear(f64::NAN / 255.0).is_nan());
}
