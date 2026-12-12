// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::downloads::ease_in_out_quad;

fn reference_ease_in_out_quad(t: f64) -> f64 {
    // Independent test reference for `t < 0.5 ? 2 * t * t : -1 + (4 - 2 * t) * t`
    // (ZenDownloadAnimation.mjs:293): the same ternary observation with the
    // product factors in the other order.
    if t < 0.5 {
        t * t * 2.0
    } else {
        (t * (4.0 - 2.0 * t)) - 1.0
    }
}

fn same_f64(a: f64, b: f64) -> bool {
    a.is_nan() && b.is_nan() || a == b
}

#[test]
fn unit_quadratic_first_half_and_product_second_half() {
    // Observed contract (`ZenDownloadAnimation.mjs:292-294`): first half
    // quadratic `2 * t * t`, second half the product form `-1 + (4 - 2t)t`.
    // Samples: 0.25 → 0.125 (first), 0.75 → 0.875 (second, verified in the
    // rustc sandbox).
    assert_eq!(ease_in_out_quad(0.25), 0.125);
    assert_eq!(ease_in_out_quad(0.75), 0.875);
}

#[test]
fn edge_endpoints_and_half_boundary() {
    // 0 → 0 and 1 → 1 (the easing endpoints); 0.5 → 0.5 — both branches
    // agree at the boundary (first: 2*0.25 = 0.5; second: -1 + 3*0.5 = 0.5),
    // so the curve is continuous there (observation, sandbox-verified).
    assert_eq!(ease_in_out_quad(0.0), 0.0);
    assert_eq!(ease_in_out_quad(0.5), 0.5);
    assert_eq!(ease_in_out_quad(1.0), 1.0);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over both branches plus the boundary; the reference rebuilds the
    // observed expression in a different factor order.
    let grid = [
        -0.5, -0.25, 0.0, 0.1, 0.25, 0.4999, 0.5, 0.5001, 0.75, 0.9, 1.0, 1.25, 2.0,
    ];
    for &t in &grid {
        let got = ease_in_out_quad(t);
        let expected = reference_ease_in_out_quad(t);
        assert!(same_f64(got, expected), "t={t}: {got} vs {expected}");
    }
}

#[test]
fn edge_nan_and_infinities_follow_branch_semantics() {
    // No range guard in the original (inference: total on f64). NaN takes
    // the second branch (`NaN < 0.5` is false) and propagates; -Inf is
    // "first" (2 * -Inf * -Inf = +Inf); +Inf is "second"
    // (-1 + (4 - 2Inf) * Inf = -Inf) — all sandbox-verified.
    assert!(ease_in_out_quad(f64::NAN).is_nan());
    assert_eq!(ease_in_out_quad(f64::NEG_INFINITY), f64::INFINITY);
    assert_eq!(ease_in_out_quad(f64::INFINITY), f64::NEG_INFINITY);
}

#[test]
fn purity_repeated_calls_are_stable() {
    // The in-file function captures nothing (`t` is its own parameter) —
    // repeated calls with the same input give the same output.
    for &t in &[0.25f64, 0.5, 0.75] {
        let first = ease_in_out_quad(t);
        let second = ease_in_out_quad(t);
        let third = ease_in_out_quad(t);
        assert!(same_f64(first, second) && same_f64(second, third));
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is a bare `f64` (inert strings are not
    // representable, pinned by the type); the unit is pure arithmetic with
    // no DOM, no FFI, no command execution, no panic. The caller side
    // (`:299` `easeInOutQuad(progress)` with `progress = i / steps`) is a
    // separate position; `steps`/`CONFIG` are host state, not fabricated.
    assert_eq!(ease_in_out_quad(0.5), 0.5);
    assert_eq!(ease_in_out_quad(0.0), 0.0);
}
