// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get userContextId()` —
// `src/zen/little-window/ZenLittleWindowChrome.mjs:336`
// (Q1794 — size 3): the field getter — IDENTITY passthrough
// (the field is always a JS number: init 0 + the typeof-guard).
// Citation: ZenLittleWindowChrome.mjs:336 — the queue row Q1794
// (own line, exact, no range). Siblings (name-only — the B169
// audit lesson): `baseWindow` (its own B185 binary),
// `isUrlbarOnly` / `onViewClose` (their own early-batch
// binaries — the identity-getter CLASS peers), the xulStore
// size trio (its own B178 binaries). Pins from probe
// b185_probe.js UC1-UC3/P-L/P-T2 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::little_window::{is_urlbar_only, user_context_id};

/// The IN-TEST reference — the struct-field model (a struct
/// carrying the field; the getter reads it — structurally
/// distinct from the port's bare identity).
struct FieldCarrier {
    user_context_id: f64,
}

impl FieldCarrier {
    fn get(&self) -> f64 {
        self.user_context_id
    }
}

/// The IN-TEST reference — the field LIFECYCLE model (the
/// original :44 init + the :64-66 typeof-guard — the port
/// models ONLY the getter; the lifecycle is host-side, the
/// reference pins the guard semantics).
fn ref_lifecycle(window_value: Option<f64>) -> f64 {
    // JS: #userContextId = 0; (:44)
    let mut field = 0.0;
    // JS: if (typeof window._zenStartupUnsyncedUserContextId
    //       == "number") { this.#userContextId = ...; } (:64-66)
    if let Some(v) = window_value {
        field = v;
    }
    field
}

#[test]
fn unit_identity_zero() {
    // UC1/P-T2: the :44 init value 0 passes back EXACTLY
    // (bit-identical — Object.is semantics via ==).
    assert_eq!(user_context_id(0.0), 0.0);
    assert!(user_context_id(0.0).is_sign_positive());
}

#[test]
fn unit_identity_full_domain() {
    // UC2/UC2b: the typeof-guard accepts ANY number — the
    // identity passes negative/fractional/extreme values
    // through (NO narrowing assumption in the port).
    assert_eq!(user_context_id(-1.5), -1.5);
    assert_eq!(user_context_id(42.0), 42.0);
    assert_eq!(user_context_id(f64::MAX), f64::MAX);
    assert!(user_context_id(f64::NAN).is_nan());
    assert_eq!(user_context_id(f64::INFINITY), f64::INFINITY);
    assert_eq!(user_context_id(-f64::INFINITY), -f64::INFINITY);
}

#[test]
fn unit_lifecycle_guard_reference() {
    // UC3: the field lifecycle (host-side, recorded): init 0;
    // replaced ONLY by a number — the reference pins the
    // guard; the port's getter then reads the field as-is.
    assert_eq!(ref_lifecycle(None), 0.0); // the init value
    assert_eq!(ref_lifecycle(Some(7.0)), 7.0); // the guard passes
                                               // The getter leg: whatever the field holds, the getter
                                               // returns VERBATIM.
    assert_eq!(user_context_id(ref_lifecycle(Some(7.0))), 7.0);
    assert_eq!(user_context_id(ref_lifecycle(None)), 0.0);
}

#[test]
fn unit_family_sibling_identity() {
    // UC3 family pin: the identity-getter CLASS — the sibling
    // port `is_urlbar_only` (early batch) behaves the same
    // way (the field value passes through verbatim); both
    // units of the class are pinned together.
    assert_eq!(is_urlbar_only(true), true);
    assert_eq!(is_urlbar_only(false), false);
    assert_eq!(user_context_id(3.0), 3.0);
    assert_eq!(user_context_id(0.0), 0.0);
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the struct-field
    // model) across the value matrix.
    for value in [0.0, 1.0, -1.5, 42.0, f64::MAX] {
        let carrier = FieldCarrier {
            user_context_id: value,
        };
        assert_eq!(user_context_id(value), carrier.get(), "{value}");
    }
    let nan_carrier = FieldCarrier {
        user_context_id: f64::NAN,
    };
    assert!(user_context_id(f64::NAN).is_nan());
    assert!(nan_carrier.get().is_nan());
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations — BIT-IDENTICAL answers (the port
    // is stateless; the f64 identity holds).
    for _ in 0..1000 {
        assert_eq!(user_context_id(0.0), 0.0);
        assert_eq!(user_context_id(42.0), 42.0);
        assert!(user_context_id(f64::NAN).is_nan());
    }
}

#[test]
fn security_value_is_data() {
    // SECURITY: the value reaches the port ONLY as immutable
    // data — f64 has NO injection surface (no string); NaN /
    // Infinity / extremes are carried as data (never
    // evaluated, never panic). No escape.
    assert!(user_context_id(f64::NAN).is_nan());
    assert_eq!(user_context_id(f64::INFINITY), f64::INFINITY);
    assert_eq!(user_context_id(f64::MIN), f64::MIN);
    assert_eq!(user_context_id(-0.0), 0.0); // f64 equality: -0.0 == 0.0
    assert!(user_context_id(-0.0).is_sign_negative()); // bit-level: the sign survives
}
