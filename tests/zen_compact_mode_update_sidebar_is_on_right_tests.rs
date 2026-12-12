// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::compact_mode::update_sidebar_is_on_right;

/// Independent reference model: the observer callback as a pure function of
/// the cache state and the pref value; returns (new state, whether the pref
/// was read). The body is the unconditional write — no hit side, unlike the
/// getter (Q0813).
fn reference_update(cache: Option<bool>, pref: bool) -> (Option<bool>, bool) {
    let _ = cache; // the observed body reads no prior state
    (Some(pref), true)
}

/// Run the unit over an injected cache cell; records the pref-read count.
fn run(initial: Option<bool>, pref: bool) -> (Option<bool>, usize) {
    let mut cache = initial;
    let mut reads = 0usize;
    update_sidebar_is_on_right(&mut cache, || {
        reads += 1;
        pref
    });
    (cache, reads)
}

#[test]
fn unit_writes_the_pref_value_into_the_cache() {
    // Observed contract (`ZenCompactMode.mjs:596-600`): the member
    // `_sidebarIsOnRight` is assigned the `getBoolPref` result — the cache
    // starts `undefined` (folded `None`) and takes the pref value.
    assert_eq!(run(None, true), (Some(true), 1));
    assert_eq!(run(None, false), (Some(false), 1));
}

#[test]
fn edge_overwrite_and_both_pref_sides() {
    // The observer re-notification semantics: an already-cached value is
    // overwritten unconditionally (no short-circuit on a hit — the contrast
    // with the getter's hit side, Q0813).
    assert_eq!(run(Some(true), false), (Some(false), 1));
    assert_eq!(run(Some(false), true), (Some(true), 1));
    // Same-value write: the state is unchanged, the read still fires.
    assert_eq!(run(Some(true), true), (Some(true), 1));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over the cache domain × the pref domain against the reference.
    for initial in [None, Some(true), Some(false)] {
        for pref in [true, false] {
            let (new_cache, reads) = run(initial, pref);
            let (ref_cache, ref_read) = reference_update(initial, pref);
            assert_eq!(new_cache, ref_cache, "initial={initial:?} pref={pref}");
            assert_eq!(reads, usize::from(ref_read), "initial={initial:?}");
        }
    }
}

#[test]
fn unconditional_read_pin() {
    // Pin: exactly one pref read per call, on every cache side — the unit
    // never short-circuits (the registered observer at `:96-99` re-reads on
    // every pref notification).
    for initial in [None, Some(true), Some(false)] {
        let (_, reads) = run(initial, true);
        assert_eq!(reads, 1, "initial={initial:?}");
        let (_, reads_false) = run(initial, false);
        assert_eq!(reads_false, 1, "initial={initial:?}");
    }
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state beyond the cache cell: repeated calls agree, and each
    // call reads exactly once.
    for _ in 0..3 {
        let (first, first_reads) = run(None, true);
        assert_eq!(first, Some(true));
        assert_eq!(first_reads, 1);
        let (second, second_reads) = run(Some(true), false);
        assert_eq!(second, Some(false));
        assert_eq!(second_reads, 1);
    }
    // A fresh cell re-reads (the state lives in the cell, not the unit).
    assert_eq!(run(None, false), (Some(false), 1));
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the unit's inputs are the `&mut Option<bool>` cache
    // cell and the injected `Services.prefs.getBoolPref` target (FFI seam);
    // inert strings are not representable at the seams (pinned by the
    // type). The value domain pins to strict `bool` on both sides via typed
    // bindings. No DOM, no command execution, no panic. The pref key literal
    // `"zen.tabs.vertical.right-side"` lives host-side (the seam boundary) —
    // the same key the getter reads (Q0813) and the observer registers
    // (`:96-99`).
    let strict_true: Option<bool> = run(None, true).0;
    let strict_false: Option<bool> = run(None, false).0;
    assert_eq!(strict_true, Some(true));
    assert_eq!(strict_false, Some(false));
    let overwritten: Option<bool> = run(Some(true), false).0;
    assert_eq!(overwritten, Some(false));
}
