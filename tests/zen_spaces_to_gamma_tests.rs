// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `toGamma` —
// `src/zen/spaces/ZenGradientGenerator.mjs:50` (Q2390): the inverse sRGB
// transfer curve. |c| picks the branch at 0.0031308 (linear segment
// `a*12.92`, otherwise the tail `1.055*a^(1/2.4) - 0.055`), then the
// original sign is re-applied. Expected values pinned by local Node v24
// host-language probes plus a Rust-vs-JS grid harness; NOT original-code
// runs.
use rewritten_rust::zen::spaces::{to_gamma, to_linear};

fn is_neg_zero(f: f64) -> bool {
    f == 0.0 && f.is_sign_negative()
}

#[test]
fn unit_anchors() {
    assert_eq!(to_gamma(0.0), 0.0);
    assert_eq!(to_gamma(0.5), 0.7353569830524495);
    assert_eq!(to_gamma(0.25), 0.5370987304831942);
    assert_eq!(to_gamma(0.75), 0.8808250210902997);
    assert_eq!(to_gamma(0.1), 0.3491902126282938);
    assert_eq!(to_gamma(2.0), 1.3532560461493863);
}

#[test]
fn quirk_one_is_not_exact() {
    // THE flagship quirk: 1.055 * 1^(1/2.4) - 0.055 evaluates to
    // 0.9999999999999999 in f64 (constant rounding), NOT 1.0. Probe- and
    // harness-confirmed on both host engines.
    assert_eq!(to_gamma(1.0), 0.9999999999999999);
    assert_ne!(to_gamma(1.0), 1.0);
    assert_eq!(to_gamma(-1.0), -0.9999999999999999);
}

#[test]
fn branch_threshold_boundary() {
    // Exactly at 0.0031308 the LINEAR segment wins (`<=`): *12.92.
    assert_eq!(to_gamma(0.0031308), 0.040449936);
    // One tick above switches to the power tail.
    assert_eq!(to_gamma(0.0031309), 0.04045117777859802);
    // Linear segment carries its own ulp quirk: 0.001*12.92 rounds to
    // 0.012920000000000001 (probe-confirmed).
    assert_eq!(to_gamma(0.001), 0.012920000000000001);
    // Tail-branch values just above the sRGB threshold.
    assert_eq!(to_gamma(0.04045), 0.222205501683302);
    assert_eq!(to_gamma(0.04046), 0.2222340539614494);
}

#[test]
fn negative_symmetry_and_signed_zero() {
    assert_eq!(to_gamma(-0.5), -to_gamma(0.5));
    assert_eq!(to_gamma(-2.0), -1.3532560461493863);
    // sign(-0) == -0 (probe); the linear segment yields +0, product is -0.
    assert!(is_neg_zero(to_gamma(-0.0)));
    assert!(!is_neg_zero(to_gamma(0.0)));
}

#[test]
fn edge_nan_infinity_extremes() {
    assert!(to_gamma(f64::NAN).is_nan());
    assert_eq!(to_gamma(f64::INFINITY), f64::INFINITY);
    assert_eq!(to_gamma(f64::NEG_INFINITY), f64::NEG_INFINITY);
    // MAX_VALUE stays FINITE here: the tail exponent 1/2.4 pulls the
    // result down to ~2.9e128 (probe-confirmed, both engines).
    assert_eq!(to_gamma(f64::MAX), 2.902132764133883e128);
    assert_eq!(to_gamma(-f64::MAX), -2.902132764133883e128);
    assert_eq!(to_gamma(1e300), 1.0550000000000136e125);
}

#[test]
fn subnormal_domain() {
    // Min subnormal through the linear segment: the product quantizes to
    // a multiple of the subnormal spacing (6.42e-323, both engines).
    assert_eq!(to_gamma(5e-324), 6.422853395936205e-323);
    assert_eq!(to_gamma(1e-320), 1.2919816638748597e-319);
    assert_eq!(to_gamma(1e-300), 1.292e-299);
}

#[test]
fn purity_determinism() {
    let a = to_gamma(0.3);
    let b = to_gamma(0.3);
    assert_eq!(a.to_bits(), b.to_bits());
    let n1 = to_gamma(f64::NAN);
    let n2 = to_gamma(f64::NAN);
    assert!(n1.is_nan() && n2.is_nan());
    let z1 = to_gamma(-0.0);
    let z2 = to_gamma(-0.0);
    assert_eq!(z1.to_bits(), z2.to_bits());
    assert!(is_neg_zero(z1));
}

#[test]
fn family_inverse_to_linear() {
    // Linear-branch identities hold bitwise (same expression as the port).
    for c in [0.0, 0.001, 0.0031308] {
        assert_eq!(to_gamma(c), c * 12.92);
    }
    for c in [0.0, 0.001, 0.04045] {
        assert_eq!(to_linear(c), c / 12.92);
    }
    // Inverse composition INSIDE one branch family: tight tolerance
    // (f64 round-trip through the host power implementations; documented
    // as approximate, exact bitwise equality is NOT claimed).
    for c in [0.001, 0.5, 2.0] {
        let round = to_gamma(to_linear(c));
        assert!((round - c).abs() < 1e-12, "c={c} round={round}");
    }
    // BOUNDARY case — a genuine family property, not f64 noise: c=0.04045
    // sits exactly on to_linear's threshold, and its linear image
    // 0.04045/12.92 = 0.0031308049... lands JUST ABOVE to_gamma's
    // threshold 0.0031308, so the composition crosses onto the TAIL
    // branch. The sRGB constants (12.92 / 0.0031308 / 1.055 / 0.055) are
    // rounded approximations, so the two curves are NOT exact inverses at
    // the boundary: the gap is ~3e-8. Pinned as measured.
    let round = to_gamma(to_linear(0.04045));
    assert!((round - 0.04045).abs() < 1e-7);
    assert_eq!(round, 0.040449970408122);
}
