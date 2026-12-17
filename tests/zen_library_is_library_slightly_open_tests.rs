// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `static get isLibrarySlightlyOpen()`
// — `src/zen/library/ZenLibrary.mjs:186`
// (Q1337 — size 4): the HOMOGENEOUS pair member — the SAME
// getInstance hop + field read, but the answer is the
// COMPARISON RESULT (`lib?.openProgress > 0.001`): an absent
// instance COERCES to false (the undefined-vs-number
// comparison); the threshold 0.001 is STRICT >.
// Citation: ZenLibrary.mjs:186 — the queue row Q1337 (own
// line, exact, no range). Siblings (name-only — the B169
// audit lesson): `isLibraryOpen` (its own B188 binary — the
// homogeneous pair, AS1 pin), `libraryProgress` /
// `libraryOnRight` (the static-getter cluster — their own
// early-batch binaries). Pins from probe b188_probe.js
// SO1-SO4/AS1/P-L/P-T2 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::{is_library_open, is_library_slightly_open, ZenLibrary};

/// The IN-TEST reference — the progress-carrier model (a
/// struct holding the field; the comparison leg is a named
/// helper; the absent carrier coerces to false — the JS
/// undefined>number semantics). Structurally distinct from
/// the port's `instance.map(...).map_or(...)`.
struct ProgressCarrier {
    open_progress: f64,
}

impl ProgressCarrier {
    fn get(&self) -> f64 {
        self.open_progress
    }
}

fn above_threshold(progress: f64) -> bool {
    progress > 0.001
}

fn ref_slightly_open(carrier: Option<ProgressCarrier>) -> bool {
    match carrier {
        Some(c) => above_threshold(c.get()),
        None => false, // JS: undefined > 0.001 → false
    }
}

#[test]
fn unit_above_threshold_true() {
    // SO1: above the threshold → true (0.002 / 1.0 / Infinity).
    let lib = ZenLibrary::new();
    assert!(is_library_slightly_open(Some(&lib), |_| 0.002));
    assert!(is_library_slightly_open(Some(&lib), |_| 1.0));
    assert!(is_library_slightly_open(Some(&lib), |_| f64::INFINITY));
}

#[test]
fn unit_at_or_below_threshold_false() {
    // SO2: at/below the threshold → false — STRICT > (exactly
    // 0.001 is FALSE; zero/negative/-Infinity false).
    let lib = ZenLibrary::new();
    assert!(!is_library_slightly_open(Some(&lib), |_| 0.001));
    assert!(!is_library_slightly_open(Some(&lib), |_| 0.0));
    assert!(!is_library_slightly_open(Some(&lib), |_| -5.0));
    assert!(!is_library_slightly_open(Some(&lib), |_| f64::NEG_INFINITY));
}

#[test]
fn unit_absent_instance_coerces_false() {
    // SO3: an ABSENT instance → FALSE (the `?.` yields
    // undefined; the `>` comparison COERCES undefined>number
    // to false — NOT None, NOT a panic).
    assert!(!is_library_slightly_open(None, |_| 1.0));
    assert!(!is_library_slightly_open(None, |_| 0.0));
}

#[test]
fn unit_nan_false() {
    // SO4: NaN → false (every NaN comparison is false —
    // including NaN > 0.001).
    let lib = ZenLibrary::new();
    assert!(!is_library_slightly_open(Some(&lib), |_| f64::NAN));
}

#[test]
fn unit_asymmetry_with_pair_sibling() {
    // AS1 — THE family signature: the SAME absent instance →
    // None for the field-reading sibling (is_library_open —
    // the `?.` propagates) but false for the comparison
    // member (the coercion). Both pins in one test.
    assert_eq!(is_library_open(None, |_| true), None);
    assert!(!is_library_slightly_open(None, |_| 1.0));
    // Present — both members read the same field:
    let lib = ZenLibrary::new();
    assert_eq!(is_library_open(Some(&lib), |_| true), Some(true));
    assert!(is_library_slightly_open(Some(&lib), |_| 1.0));
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the
    // progress-carrier model) across the matrix — above / at /
    // below / negative / NaN / absent.
    let lib = ZenLibrary::new();
    for value in [
        0.002,
        1.0,
        0.001,
        0.0,
        -5.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        let carrier = Some(ProgressCarrier {
            open_progress: value,
        });
        let got = is_library_slightly_open(Some(&lib), |_| value);
        assert_eq!(got, ref_slightly_open(carrier), "{value}");
    }
    assert_eq!(
        is_library_slightly_open(None, |_| 1.0),
        ref_slightly_open(None)
    );
}

#[test]
fn unit_purity_x1000() {
    // P-L + P-T2: 1000 invocations — IDENTICAL answers; the
    // 0.001 boundary holds EXACTLY under pressure.
    let lib = ZenLibrary::new();
    for _ in 0..1000 {
        assert!(is_library_slightly_open(Some(&lib), |_| 0.0011));
        assert!(!is_library_slightly_open(Some(&lib), |_| 0.001));
        assert!(!is_library_slightly_open(Some(&lib), |_| 0.00099999));
        assert!(!is_library_slightly_open(None, |_| 1.0));
    }
}

#[test]
fn security_value_is_data() {
    // SECURITY: the progress value reaches the port ONLY as
    // immutable data (f64 — no string); NaN/Infinity/extremes
    // are carried as data (never evaluated, never panic). No
    // escape.
    let lib = ZenLibrary::new();
    assert!(!is_library_slightly_open(Some(&lib), |_| f64::NAN));
    assert!(is_library_slightly_open(Some(&lib), |_| f64::INFINITY));
    assert!(!is_library_slightly_open(Some(&lib), |_| f64::MIN));
    assert_eq!(f64::MAX > 0.001, true);
}
