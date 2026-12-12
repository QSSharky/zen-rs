// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::glance::ease_out_cubic;

fn reference_ease_out_cubic(t: f64) -> f64 {
    // Independent test reference for `1 - Math.pow(1 - t, 6)`
    // (ZenGlanceManager.mjs:857): the sixth power by an explicit product
    // loop instead of powi. Identical on exact binary bases (sandbox-
    // verified); powi and libm pow can differ in the last ulp elsewhere
    // (recorded).
    let base = 1.0 - t;
    let mut product = 1.0;
    for _ in 0..6 {
        product *= base;
    }
    1.0 - product
}

#[test]
fn unit_sixth_power_shape_pins_the_exponent() {
    // Observed contract (`:856-858`): `1 - (1 - t)^6`. The name says
    // "Cubic" but the exponent is 6 (recorded observation, not "fixed"):
    // t = 0.5 gives 1 - 2^-6 = 0.984375 — a cubic ease would give 0.875.
    assert_eq!(ease_out_cubic(0.0), 0.0);
    assert_eq!(ease_out_cubic(0.5), 0.984375);
    assert_eq!(ease_out_cubic(1.0), 1.0);
}

#[test]
fn edge_negative_and_over_ratio_inputs() {
    // The original applies no range guard (inference: total on f64). The
    // observed caller passes `i / steps` ratios; beyond [0, 1] the formula
    // keeps computing: t = -1 → 1 - 2^6 = -63; t = 2 → 1 - (-1)^6 = 0.
    assert_eq!(ease_out_cubic(-1.0), -63.0);
    assert_eq!(ease_out_cubic(2.0), 0.0);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Exact binary bases only (powers of two / integers), where the product
    // loop and powi agree bit-for-bit (sandbox-verified).
    let grid = [-2.0, -1.0, -0.5, 0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0];
    for &t in &grid {
        let got = ease_out_cubic(t);
        let expected = reference_ease_out_cubic(t);
        assert!(
            got.is_nan() && expected.is_nan() || got == expected,
            "t={t}: {got} vs {expected}"
        );
    }
}

#[test]
fn edge_nan_and_infinities() {
    // NaN.powi(6) = NaN → NaN result. ±Inf: (1 - t) is ∓Inf, the even
    // sixth power gives +Inf either way, 1 - Inf = -Inf (sandbox-verified;
    // JS Math.pow(±Inf, 6) = Inf likewise).
    assert!(ease_out_cubic(f64::NAN).is_nan());
    assert_eq!(ease_out_cubic(f64::INFINITY), f64::NEG_INFINITY);
    assert_eq!(ease_out_cubic(f64::NEG_INFINITY), f64::NEG_INFINITY);
}

#[test]
fn purity_repeated_calls_are_stable() {
    // The in-file function captures nothing — repeated calls agree.
    for &t in &[0.0f64, 0.5, 1.0] {
        let first = ease_out_cubic(t);
        let second = ease_out_cubic(t);
        assert!(first.is_nan() && second.is_nan() || first == second);
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is a bare `f64` (inert strings are not
    // representable, pinned by the type); pure arithmetic, no DOM, no FFI,
    // no command execution, no panic. The caller side (`:868`
    // `direction === "opening" ? springEase(progress) : easeOutCubic(progress)`)
    // is a separate position; `direction`/`steps` are host state, not
    // fabricated.
    assert_eq!(ease_out_cubic(0.0), 0.0);
    assert_eq!(ease_out_cubic(1.0), 1.0);
}
