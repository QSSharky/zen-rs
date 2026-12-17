// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the `canSplit` getter —
// `src/zen/split-view/ZenViewSplitter.mjs:1249` (Q2844 —
// size 3): the EXACT single negation of the ambient
// hides-tabs-toolbar flag (seam: the host reads
// gZenVerticalTabsManager). The getter is LIVE — the
// clean-room `can_split` FIELD (the mirror consulted by
// create_empty_split) is NOT read (field ≠ getter — pinned
// below). Pins from probe b144_probe.js P3a/P3b (Node v24
// host-language reimplementation; NOT original-code runs).
// The accessor-cluster siblings (tabBrowserPanel,
// splitViewActive, splitViewBrowsers) are NAME-ONLY per the
// B138 lesson. Citation: ZenViewSplitter.mjs:1249 — the
// queue row Q2844 (exact line, no ranges).
use rewritten_rust::zen::split_view::ZenViewSplitter;

fn splitter() -> ZenViewSplitter {
    ZenViewSplitter::new()
}

/// Independent reference: the JS `!hidesTabsToolbar` — the
/// exact single negation.
fn reference(hides: bool) -> bool {
    !hides
}

#[test]
fn unit_not_hidden_allowed() {
    // P3a: hides=false → canSplit TRUE.
    let s = splitter();
    assert!(s.can_split(|| false));
}

#[test]
fn unit_hidden_denied() {
    // P3b: hides=true → canSplit FALSE.
    let s = splitter();
    assert!(!s.can_split(|| true));
}

#[test]
fn unit_seam_called_exactly_once() {
    // The seam fires ONCE per getter call (no repeat reads).
    use std::cell::RefCell;
    use std::rc::Rc;
    let calls = Rc::new(RefCell::new(0_u32));
    let c = Rc::clone(&calls);
    let s = splitter();
    let got = s.can_split(move || {
        *c.borrow_mut() += 1;
        false
    });
    assert!(got);
    assert_eq!(*calls.borrow(), 1_u32);
}

#[test]
fn unit_field_not_consulted_live_getter() {
    // THE family pin: the FIELD `can_split` (the mirror used
    // by create_empty_split) is NOT the getter's source — the
    // method answers from the SEAM regardless of the field
    // value (both directions).
    let mut s = ZenViewSplitter::new();
    s.can_split = false; // field says NO
    assert!(s.can_split(|| false), "field=false, seam=false → TRUE");
    s.can_split = true; // field says YES
    assert!(!s.can_split(|| true), "field=true, seam=true → FALSE");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Both seam values against the independent reference.
    for hides in [false, true] {
        let s = splitter();
        assert_eq!(s.can_split(|| hides), reference(hides), "hides={hides}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical result each time (the port
    // reads ONLY the seam; no hidden state).
    let s = splitter();
    for i in 0..1000 {
        assert_eq!(s.can_split(|| false), reference(false), "i={i}");
        assert_eq!(s.can_split(|| true), reference(true), "i={i}");
    }
}

#[test]
fn security_negation_exact_and_state_untouched() {
    // The negation is EXACT (single — no double-negation
    // drift); the struct state survives the call untouched.
    let mut s = ZenViewSplitter::new();
    s.current_view = 2;
    s.max_tabs = 9;
    assert!(s.can_split(|| false));
    assert!(!s.can_split(|| true));
    assert_eq!(s.current_view, 2);
    assert_eq!(s.max_tabs, 9);
    // The field keeps its OWN value — the method never wrote it.
    assert!(s.can_split);
}
