// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::compact_mode::sidebar_is_on_right;

/// Independent reference model: an explicit state enum over the cache
/// domain (`undefined` vs a cached value) — distinct from the unit's
/// `Option<bool>` fold of `undefined`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RefCacheState {
    Undefined,
    Cached(bool),
}

/// The observed getter (`ZenCompactMode.mjs:192-200`) as a pure function of
/// the cache state and the pref value; returns (result, new state, whether
/// the pref was read).
fn reference_sidebar_is_on_right(state: RefCacheState, pref: bool) -> (bool, RefCacheState, bool) {
    match state {
        RefCacheState::Cached(cached) => (cached, RefCacheState::Cached(cached), false),
        RefCacheState::Undefined => (pref, RefCacheState::Cached(pref), true),
    }
}

fn ref_state_to_option(state: RefCacheState) -> Option<bool> {
    match state {
        RefCacheState::Undefined => None,
        RefCacheState::Cached(value) => Some(value),
    }
}

/// Run the unit over an injected cache cell; records the pref-read count.
fn run(initial: Option<bool>, pref: bool) -> (bool, Option<bool>, usize) {
    let mut cache = initial;
    let mut reads = 0usize;
    let result = sidebar_is_on_right(&mut cache, || {
        reads += 1;
        pref
    });
    (result, cache, reads)
}

#[test]
fn unit_cache_hit_and_miss_contract() {
    // Miss (`undefined`): read the pref, cache it, return it.
    assert_eq!(run(None, true), (true, Some(true), 1));
    // Hit: return the cached value without reading the pref.
    assert_eq!(run(Some(true), false), (true, Some(true), 0));
    assert_eq!(run(Some(false), true), (false, Some(false), 0));
}

#[test]
fn edge_miss_with_false_and_hit_domain() {
    // The miss side with the false pref: the cache stores `false` (the
    // cached `false` is a hit, not a re-read — the fold is into the value,
    // not the truthiness).
    assert_eq!(run(None, false), (false, Some(false), 1));
    // Both hit values are stable under an opposite pref side.
    for pref in [true, false] {
        assert_eq!(run(Some(true), pref), (true, Some(true), 0));
        assert_eq!(run(Some(false), pref), (false, Some(false), 0));
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over the cache domain (undefined / true / false) × the pref
    // domain against the enum-state reference.
    for initial in [None, Some(true), Some(false)] {
        for pref in [true, false] {
            let (result, new_cache, reads) = run(initial, pref);
            let (ref_result, ref_state, ref_read) = reference_sidebar_is_on_right(
                if initial.is_none() {
                    RefCacheState::Undefined
                } else {
                    RefCacheState::Cached(initial == Some(true))
                },
                pref,
            );
            assert_eq!(result, ref_result, "initial={initial:?} pref={pref}");
            assert_eq!(
                new_cache,
                ref_state_to_option(ref_state),
                "initial={initial:?} pref={pref}"
            );
            assert_eq!(reads, usize::from(ref_read), "initial={initial:?}");
        }
    }
}

#[test]
fn assignment_and_short_circuit_pins() {
    // Assignment pin: the miss writes the pref value into the cache.
    let (miss_result, miss_cache, miss_reads) = run(None, true);
    assert!(miss_result);
    assert_eq!(miss_cache, Some(true));
    assert_eq!(miss_reads, 1);
    // Short-circuit pin: the hit never calls the pref target — an opposite
    // pref side would flip the answer if the read happened.
    let (hit_result, hit_cache, hit_reads) = run(Some(false), true);
    assert!(!hit_result);
    assert_eq!(hit_cache, Some(false));
    assert_eq!(hit_reads, 0);
}

#[test]
fn purity_cache_persists_across_calls() {
    // No hidden state beyond the cache cell: after the first miss, later
    // calls hit — the pinned pref side is the first miss's value, even when
    // a later closure would answer differently.
    let mut cache = None;
    let first = sidebar_is_on_right(&mut cache, || true);
    let second = sidebar_is_on_right(&mut cache, || false);
    let third = sidebar_is_on_right(&mut cache, || false);
    assert!(first);
    assert!(second);
    assert!(third);
    // A fresh cache re-reads (the state lives in the cell, not the unit).
    assert!(!sidebar_is_on_right(&mut None, || false));
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the unit's inputs are the `&mut Option<bool>` cache
    // cell and the injected `Services.prefs.getBoolPref` target (FFI
    // seam); inert strings are not representable at the seams (pinned by
    // the type). The value domain pins to strict `bool` on both sides: a
    // typed binding fixes the result and the assertions the values. No DOM,
    // no command execution, no panic. Recorded fold: a `null` in the cache
    // would be a `typeof` hit, but the observed write sites (`:196`,
    // `:597`) assign only the `getBoolPref` result — unreachable.
    let strict_true: bool = run(None, true).0;
    let strict_false: bool = run(None, false).0;
    assert!(strict_true);
    assert!(!strict_false);
    let cached: Option<bool> = run(Some(true), false).1;
    assert_eq!(cached, Some(true));
}
