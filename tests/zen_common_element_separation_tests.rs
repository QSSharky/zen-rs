// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::{element_separation, ZEN_MAX_ELEMENT_SEPARATION};

fn reference_element_separation(value: f64) -> f64 {
    // Independent test reference for `Math.min(lazy.elementSeparation,
    // kZenMaxElementSeparation)` (zenThemeModifier.js:201): explicit
    // comparisons with the observed constant instead of f64::min, and the
    // JS Math.min NaN branch (Math.min(NaN, k) = NaN; Rust's f64::min
    // returns the other operand).
    if value.is_nan() {
        value
    } else if value < ZEN_MAX_ELEMENT_SEPARATION {
        value
    } else {
        ZEN_MAX_ELEMENT_SEPARATION
    }
}

#[test]
fn unit_default_and_under_cap_values_pass_through() {
    // Observed contract (`:200-202`): min(value, 12). The lazy pref default
    // is 8 (`:22-27`, `zen.theme.content-element-separation`): 8 → 8;
    // anything below the cap passes through unchanged: 5 → 5.
    assert_eq!(element_separation(8.0), 8.0);
    assert_eq!(element_separation(5.0), 5.0);
}

#[test]
fn edge_cap_boundary_and_over_cap() {
    // 12 → 12 (the boundary — min of equal values); 20 → 12 (clamped to
    // the observed cap); 12.5 → 12.
    assert_eq!(element_separation(12.0), 12.0);
    assert_eq!(element_separation(20.0), 12.0);
    assert_eq!(element_separation(12.5), 12.0);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let grid = [
        -100.0,
        -5.0,
        -0.5,
        0.0,
        4.0,
        8.0,
        11.9,
        12.0,
        12.1,
        100.0,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NAN,
    ];
    for &v in &grid {
        let got = element_separation(v);
        let expected = reference_element_separation(v);
        assert!(
            got.is_nan() && expected.is_nan() || got == expected,
            "v={v}: {got} vs {expected}"
        );
    }
}

#[test]
fn edge_nan_inf_and_negative_values() {
    // Math.min(NaN, 12) = NaN (the explicit NaN branch — Rust's f64::min
    // alone would return 12; sandbox-verified); +Inf clamps to the cap;
    // -Inf and negatives pass through (sandbox-verified).
    assert!(element_separation(f64::NAN).is_nan());
    assert_eq!(element_separation(f64::INFINITY), 12.0);
    assert_eq!(element_separation(f64::NEG_INFINITY), f64::NEG_INFINITY);
    assert_eq!(element_separation(-5.0), -5.0);
}

#[test]
fn edge_constant_is_the_observed_value() {
    // `const kZenMaxElementSeparation = 12;` (`:34`) — pinned verbatim.
    assert_eq!(ZEN_MAX_ELEMENT_SEPARATION, 12.0);
}

#[test]
fn purity_and_security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is a bare `f64` (inert strings are not
    // representable, pinned by the type); pure min with no DOM, no FFI, no
    // command execution, no panic; repeated calls agree. The lazy pref
    // producer (`defineLazyPreferenceGetter`, `:22-27` — Services.prefs
    // host state) is injected as the computed value, not fabricated. The
    // caller side (`:158` `let separation = this.elementSeparation;`) is a
    // separate position.
    for _ in 0..3 {
        assert_eq!(element_separation(8.0), 8.0);
        assert_eq!(element_separation(99.0), 12.0);
    }
}
