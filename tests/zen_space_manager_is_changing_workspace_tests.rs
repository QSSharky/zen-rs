// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get isChangingWorkspace()` —
// `src/zen/spaces/ZenSpaceManager.mjs:755` (Q2672): the
// in-changing-workspace field read. Pins from probe b122_probe.js
// P4 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::spaces::is_changing_workspace;

#[test]
fn unit_false_passthrough() {
    // P4a: the field false — the getter returns false.
    assert!(!is_changing_workspace(|| false));
}

#[test]
fn unit_true_passthrough() {
    // P4b: the field true — the getter returns true.
    assert!(is_changing_workspace(|| true));
}

#[test]
fn unit_seam_fires_exactly_once() {
    // P4c: the raw read — EXACTLY one field read per call (no
    // caching, no double read).
    let reads = std::cell::Cell::new(0_usize);
    let first = is_changing_workspace(|| {
        reads.set(reads.get() + 1);
        true
    });
    let second = is_changing_workspace(|| {
        reads.set(reads.get() + 1);
        false
    });
    assert!(first);
    assert!(!second);
    assert_eq!(reads.get(), 2);
}

#[test]
fn unit_no_validation_no_cache() {
    // The getter validates NOTHING: whatever the field holds
    // passes through (the write side owns the semantics) — two
    // reads with different field states reflect each state.
    let state = std::cell::Cell::new(false);
    assert!(!is_changing_workspace(|| state.get()));
    state.set(true);
    assert!(is_changing_workspace(|| state.get()));
    state.set(false);
    assert!(!is_changing_workspace(|| state.get()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference for `return this.#inChangingWorkspace;`
    // (ZenSpaceManager.mjs:756): explicit branch instead of the
    // seam call.
    for field in [false, true] {
        let reference = if field { true } else { false };
        assert_eq!(is_changing_workspace(|| field), reference, "field={field}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls on a fixed field — identical results.
    for _ in 0..1000 {
        assert!(is_changing_workspace(|| true));
        assert!(!is_changing_workspace(|| false));
    }
}

#[test]
fn security_no_surface() {
    // The domain is ONE zero-arg bool seam: no injection surface;
    // the read is total (the seam always yields a bool).
    let h = std::cell::Cell::new(true);
    assert!(is_changing_workspace(|| h.get()));
    h.set(false);
    assert!(!is_changing_workspace(|| h.get()));
}
