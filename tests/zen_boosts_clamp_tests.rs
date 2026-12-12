// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::clamp;

fn is_neg_zero(f: f64) -> bool {
    f == 0.0 && f.is_sign_negative()
}

fn reference_clamp(x: f64, min: f64, max: f64) -> f64 {
    // Independent test reference for `Math.min(Math.max(x, min), max)`
    // (ZenSelectorComponent.sys.mjs:566-568), re-derived as an explicit
    // branch cascade over sign/nan checks (different code shape than the
    // implementation's helper pair); signed-zero/NaN rules pinned by the
    // local Node v24 host-language probe (NOT an original run):
    // max(-0,-5)=-0, max(-0,-0)=-0, min(+0,+0)=+0, min(-0,+0)=-0, NaN wins.
    let maxed = if x.is_nan() || min.is_nan() {
        f64::NAN
    } else if x == 0.0 && min == 0.0 {
        if x.is_sign_negative() && min.is_sign_negative() {
            -0.0
        } else {
            0.0
        }
    } else if x >= min {
        x
    } else {
        min
    };
    if maxed.is_nan() || max.is_nan() {
        return f64::NAN;
    }
    if maxed == 0.0 && max == 0.0 {
        return if maxed.is_sign_negative() || max.is_sign_negative() {
            -0.0
        } else {
            0.0
        };
    }
    if maxed <= max {
        maxed
    } else {
        max
    }
}

#[test]
fn unit_numeric_clamping() {
    assert_eq!(clamp(5.0, 0.0, 10.0), 5.0);
    assert_eq!(clamp(-5.0, 0.0, 10.0), 0.0);
    assert_eq!(clamp(15.0, 0.0, 10.0), 10.0);
    assert_eq!(clamp(0.0, -5.0, 5.0), 0.0);
    assert_eq!(clamp(7.5, 7.5, 7.5), 7.5);
}

#[test]
fn edge_nan_propagates_like_js_math() {
    // JS Math.max/min propagate NaN (Rust's f64::max/min IGNORE NaN — the
    // recorded divergence the helper pair exists for).
    assert!(clamp(f64::NAN, 0.0, 10.0).is_nan());
    assert!(clamp(5.0, f64::NAN, 10.0).is_nan());
    assert!(clamp(5.0, 0.0, f64::NAN).is_nan());
    // Proof the divergence is real: Rust's built-in max returns the non-NaN.
    assert_eq!(f64::NAN.max(0.0), 0.0);
    assert!(clamp(f64::NAN, 0.0, 10.0).is_nan());
}

#[test]
fn edge_signed_zero_pairs() {
    // Probe-pinned zero semantics (Node v24, host language):
    assert!(is_neg_zero(clamp(-0.0, -0.0, 0.0))); // max(-0,-0)=-0; min(-0,+0)=-0
    assert!(!is_neg_zero(clamp(0.0, 0.0, 0.0))); // +0 throughout
    assert!(is_neg_zero(clamp(-0.0, -1.0, 1.0))); // max(-0,-1)=-0; min(-0,1)=-0
    assert!(!is_neg_zero(clamp(0.0, -1.0, 1.0))); // +0 throughout
    assert!(is_neg_zero(clamp(-0.0, -0.0, -0.0)));
    assert_eq!(clamp(-5.0, 0.0, 10.0), 0.0);
    assert!(!is_neg_zero(clamp(-5.0, 0.0, 10.0))); // min path yields +0
}

#[test]
fn edge_infinities_are_panic_free() {
    assert!(clamp(f64::INFINITY, f64::NEG_INFINITY, 0.0).is_nan() == false);
    assert_eq!(clamp(f64::INFINITY, f64::NEG_INFINITY, 0.0), 0.0);
    assert_eq!(clamp(f64::NEG_INFINITY, 0.0, f64::INFINITY), 0.0);
    assert!(clamp(f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY).is_infinite());
    assert!(clamp(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY).is_nan() == false);
    assert_eq!(clamp(-f64::MAX, 0.0, f64::MAX), 0.0);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let values = [
        f64::NEG_INFINITY,
        -5.0,
        -1.0,
        -0.0,
        0.0,
        1.0,
        5.0,
        f64::INFINITY,
        f64::NAN,
    ];
    let mut checked = 0usize;
    for &x in &values {
        for &min in &values {
            for &max in &values {
                let got = clamp(x, min, max);
                let want = reference_clamp(x, min, max);
                if got.is_nan() {
                    assert!(want.is_nan(), "NaN mismatch ({x}, {min}, {max})");
                } else {
                    assert_eq!(got, want, "mismatch ({x}, {min}, {max})");
                    // Zero results must agree on sign too.
                    assert_eq!(is_neg_zero(got), is_neg_zero(want));
                }
                checked += 1;
            }
        }
    }
    assert!(checked >= 729);
}

#[test]
fn security_f64_domain_payloads_not_representable() {
    // f64-only domain: `<script>alert(1)</script>`, `javascript:alert(1)`,
    // `; rm -rf /` are not representable as inputs (type-level guarantee).
    // Hostile extremes are plain numbers: no panic, no overflow UB (f64),
    // no bounds access; results finite or documented Inf/NaN.
    assert_eq!(clamp(f64::MAX, -f64::MAX, f64::MAX), f64::MAX);
    assert_eq!(clamp(-f64::MAX, -f64::MAX, f64::MAX), -f64::MAX);
    assert!(clamp(f64::MAX, f64::MAX, f64::MAX).is_finite());
    assert!(clamp(1e-300, -1e-300, 1e-300).is_finite());
}
