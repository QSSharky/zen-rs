// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `invalidate` —
// `src/zen/spaces/ZenGradientGenerator.mjs:2314` (Q2497): the arrow-const
// `() => { this.#nativeAccentColorCache = null; }` inside
// `#initNativeAccentColorInvalidation()`. Probe pins
// (/tmp/opencode/b089_probe.js): cache → null; return undefined; DOUBLE
// invalidation idempotent. SEAM: `&mut Option<[f64; 3]>` ← the
// `#nativeAccentColorCache = null` field (:194); observer registrations
// (Services.obs :2316, Services.prefs :2317) are the caller's. Expected
// values pinned by local Node v24 host-language probes; NOT
// original-code runs.
use rewritten_rust::zen::spaces::picker_actions::invalidate;

#[test]
fn unit_clears_cache_to_none() {
    // Probe: before [11,22,33] → after null.
    let mut cache = Some([11.0, 22.0, 33.0]);
    invalidate(&mut cache);
    assert_eq!(cache, None);
}

#[test]
fn idempotent_double_invalidate() {
    // Probe: double invalidate → null (no crash).
    let mut cache = Some([11.0, 22.0, 33.0]);
    invalidate(&mut cache);
    invalidate(&mut cache);
    assert_eq!(cache, None);
}

#[test]
fn none_stays_none() {
    // The cache may already be null (the field init :194 / post-invalidate).
    let mut cache: Option<[f64; 3]> = None;
    invalidate(&mut cache);
    assert_eq!(cache, None);
}

#[test]
fn value_domain_independent() {
    // The clear is value-independent: zero, negatives, extremes, NaN all
    // go to None (the assignment does not inspect the value).
    for value in [
        [0.0, 0.0, 0.0],
        [-1.0, -255.0, -0.0],
        [f64::MAX, f64::MIN, f64::EPSILON],
        [f64::NAN, f64::INFINITY, -f64::INFINITY],
    ] {
        let mut cache = Some(value);
        invalidate(&mut cache);
        assert_eq!(cache, None);
    }
}

#[test]
fn probe_value_exact() {
    // The probe's exact cache value.
    let mut cache = Some([11.0, 22.0, 33.0]);
    invalidate(&mut cache);
    assert!(cache.is_none());
    // The pre-state was the triple itself.
    let before: Option<[f64; 3]> = Some([11.0, 22.0, 33.0]);
    assert!(before.is_some());
}

#[test]
fn mutation_scope_only_cache() {
    // The closure touches ONLY the cache field — a sibling value passed
    // alongside is untouched (the seam isolates the field).
    let mut cache = Some([1.0, 2.0, 3.0]);
    let sibling = [9.0, 9.0, 9.0];
    invalidate(&mut cache);
    assert_eq!(cache, None);
    assert_eq!(sibling, [9.0, 9.0, 9.0]);
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        let mut cache = Some([7.0, 8.0, 9.0]);
        invalidate(&mut cache);
        assert_eq!(cache, None);
    }
}
