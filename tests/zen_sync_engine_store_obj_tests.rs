// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get _storeObj()` —
// `src/zen/sync/ZenSpacesSync.sys.mjs:128` (Q2906 — size 3): the
// class-reference getter — the host-conducted opaque u64 handle rides
// back VERBATIM (the package decision 4, 2026-12-18). Citation:
// ZenSpacesSync.sys.mjs:128 — the queue row Q2906 (own line, exact,
// no range). Pins from probe b341_probe.js SO1-SO4 (Node
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::sync::engine_ops::store_obj;

/// The IN-TEST reference — the identity model (the getter returns the
/// injected handle unchanged).
fn ref_store_obj(store_handle: u64) -> u64 {
    store_handle
}

#[test]
fn unit_main_behavior() {
    // SO1a: the handle rides back unchanged.
    assert_eq!(store_obj(42), 42);
}

#[test]
fn unit_distinct_handles() {
    // SO2: distinct handles stay distinct — the port transforms nothing.
    assert_eq!(store_obj(1), 1);
    assert_eq!(store_obj(2), 2);
    assert_eq!(store_obj(3), 3);
}

#[test]
fn edge_zero_handle() {
    // SO3a: 0 rides back verbatim — the port performs NO guard (the
    // host owns the handle space; JS never answers a falsy class).
    assert_eq!(store_obj(0), 0);
}

#[test]
fn edge_max_handle() {
    // SO3b: the u64 max rides back verbatim — no transform, no clamp.
    assert_eq!(store_obj(u64::MAX), u64::MAX);
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the witness domain.
    let cases = [0u64, 1, 7, 42, 99, 12345, u64::MAX / 2, u64::MAX];
    for case in cases {
        assert_eq!(store_obj(case), ref_store_obj(case), "case {}", case);
    }
}

#[test]
fn family_contrast_with_trio() {
    // The family contrast: the three class-reference getters
    // (Q2906/Q2907/Q2908) are INDEPENDENT identities — the same
    // handle through different getters stays the same; different
    // handles stay different (the host conducts three distinct class
    // references).
    use rewritten_rust::zen::sync::engine_ops::{record_obj, tracker_obj};
    assert_eq!(store_obj(5), 5);
    assert_eq!(tracker_obj(5), 5);
    assert_eq!(record_obj(5), 5);
    assert_eq!(store_obj(1), 1);
    assert_eq!(tracker_obj(2), 2);
    assert_eq!(record_obj(3), 3);
}

#[test]
fn purity_1000_calls() {
    // SO4: x1000 — the identical answer every call (pure identity).
    for _ in 0..1000 {
        assert_eq!(store_obj(12345), 12345);
    }
}
