// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `rgbToOklab` —
// `src/zen/spaces/ZenGradientGenerator.mjs:65` (Q2393): a 0-255 colour
// into Oklab via the linear-light LMS cube roots (published Oklab matrix,
// spec constants). Queue size 22 > 20, but the function is a STRAIGHT
// LINE (no switch/match/if-else), so the per-branch rule (branch_<case>,
// GOAL §3 п.3) degenerates to an empty set; compensated with the 5-colour
// grid + adversarial coverage below. Expected values pinned by local
// Node v24 host-language probes plus a Rust-vs-JS grid harness; NOT
// original-code runs.
use rewritten_rust::zen::spaces::rgb_to_oklab;

#[test]
fn unit_anchors_white_black() {
    // White does NOT map to exactly [1, 0, 0] — the matrix constants and
    // f64 rounding leave ~1e-8 residuals (probe-confirmed).
    assert_eq!(
        rgb_to_oklab([255.0, 255.0, 255.0]),
        [
            0.9999999934735462,
            8.095285553011422e-11,
            3.727390762708893e-8
        ]
    );
    // Black is the exact fixed point.
    assert_eq!(rgb_to_oklab([0.0, 0.0, 0.0]), [0.0, 0.0, 0.0]);
}

#[test]
fn primaries_exact() {
    assert_eq!(
        rgb_to_oklab([255.0, 0.0, 0.0]),
        [0.6279553606145516, 0.22486306106597398, 0.1258462985307351]
    );
    assert_eq!(
        rgb_to_oklab([0.0, 255.0, 0.0]),
        [
            0.8664396115356694,
            -0.23388757418790818,
            0.17949847989672985
        ]
    );
    assert_eq!(
        rgb_to_oklab([0.0, 0.0, 255.0]),
        [
            0.4520137183853429,
            -0.03245698416876397,
            -0.3115281476783751
        ]
    );
}

#[test]
fn gray_and_grid() {
    assert_eq!(
        rgb_to_oklab([128.0, 128.0, 128.0]),
        [
            0.5998708017071177,
            4.856132163055804e-11,
            2.2359528895066205e-8
        ]
    );
    // The probe grid, bitwise.
    assert_eq!(
        rgb_to_oklab([0.0, 255.0, 128.0]),
        [
            0.8750742367323052,
            -0.20541174671952733,
            0.11299691103557086
        ]
    );
    assert_eq!(
        rgb_to_oklab([128.0, 127.0, 128.0]),
        [
            0.5976706500166953,
            0.0015744991219338589,
            -0.001078050742517378
        ]
    );
    assert_eq!(
        rgb_to_oklab([192.0, 63.0, 128.0]),
        [
            0.5696246299501753,
            0.17441807971534196,
            -0.021208870530701418
        ]
    );
    assert_eq!(
        rgb_to_oklab([255.0, 0.0, 128.0]),
        [0.6453493379125567, 0.2601010561287633, 0.011223272219914648]
    );
}

#[test]
fn cbrt_host_divergence_documented() {
    // THE one grid point where the host engines diverge: cbrt of the S-LMS
    // sum 0.287289004023618344 for colour [64, 191, 128]. glibc (Rust)
    // returns the CORRECTLY ROUNDED root (verified against a 60-digit
    // Decimal computation); V8/Node returns a value 1 ulp lower on the
    // `a` channel only. The L and b channels agree bitwise. Rust-side
    // values pinned here; divergence recorded in FINDINGS B081 (quirk,
    // not fixed — host libm difference, port op-order is identical).
    let out = rgb_to_oklab([64.0, 191.0, 128.0]);
    assert_eq!(out[0], 0.7191789886071535); // matches JS bitwise
    assert_eq!(out[1], -0.13396859697505925); // Rust/glibc; JS: -0.1339685969750593
    assert_eq!(out[2], 0.05522751383399249); // matches JS bitwise
}

#[test]
fn negative_channels_valid_cbrt() {
    // Out-of-range negative channel -> negative LMS sum -> negative cbrt
    // is valid (probe: cbrt(-8) == -2); no panic, no NaN.
    assert_eq!(
        rgb_to_oklab([-10.0, 0.0, 0.0]),
        [
            -0.09092037273886748,
            -0.03255746285422716,
            -0.018221028257523697
        ]
    );
}

#[test]
fn nan_propagation() {
    // NaN in any channel poisons all three outputs via srgb_to_linear.
    let a = rgb_to_oklab([f64::NAN, 0.0, 0.0]);
    assert!(a[0].is_nan() && a[1].is_nan() && a[2].is_nan());
    let b = rgb_to_oklab([0.0, f64::NAN, 255.0]);
    assert!(b[0].is_nan() && b[1].is_nan() && b[2].is_nan());
}

#[test]
fn purity_determinism() {
    let a = rgb_to_oklab([100.0, 150.0, 200.0]);
    let b = rgb_to_oklab([100.0, 150.0, 200.0]);
    for j in 0..3 {
        assert_eq!(a[j].to_bits(), b[j].to_bits());
    }
}

#[test]
fn security_adversarial_extremes() {
    // MAX/Inf channels: the power branch overflows to Inf, the LMS matrix
    // then forms Inf - Inf -> NaN on every output channel (deterministic
    // op order, both engines agree).
    for col in [
        [f64::MAX, 0.0, 0.0],
        [f64::INFINITY, 0.0, 0.0],
        [1e300, 0.0, 0.0],
        [-f64::MAX, 255.0, 128.0],
    ] {
        let out = rgb_to_oklab(col);
        assert!(
            out[0].is_nan() && out[1].is_nan() && out[2].is_nan(),
            "col={col:?} out={out:?}"
        );
    }
    // Min subnormal channel: channel/255 underflows to 0 -> black.
    assert_eq!(rgb_to_oklab([5e-324, 0.0, 0.0]), [0.0, 0.0, 0.0]);
}
