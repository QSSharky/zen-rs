// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get zenBoostsParent()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:75` (Q0450 — size 7):
// `const actor = this.linkedBrowser.browsingContext
// .currentWindowGlobal.getActor("ZenBoosts"); return actor;` —
// the chain resolution is host-side; the port carries the VERBATIM
// actor name. Citation: ZenBoostsEditor.mjs:75 — the queue row Q0450
// (own line, exact, no range). Pins from probe b209_probe.js P1
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::zen_boosts_parent;
use std::cell::RefCell;

/// The IN-TEST reference — an independent literal model.
fn ref_parent(name_seen: &mut String) -> u64 {
    // JS: ...getActor("ZenBoosts");
    *name_seen = "ZenBoosts".to_string();
    42
}

#[test]
fn unit_actor_name_verbatim() {
    // P1: the VERBATIM actor name "ZenBoosts" reaches the getActor
    // seam (PascalCase, no separator — exact spelling).
    let name = RefCell::new(String::new());
    zen_boosts_parent(|n| {
        *name.borrow_mut() = n.to_string();
        1
    });
    assert_eq!(*name.borrow(), "ZenBoosts");
}

#[test]
fn unit_handle_forwards() {
    // The resolved actor handle forwards unchanged.
    assert_eq!(zen_boosts_parent(|_| 42), 42);
}

#[test]
fn unit_zero_handle_forwards() {
    // The handle 0 (edge) is a legitimate value — it forwards as-is
    // (no falsy quirk on the port side).
    assert_eq!(zen_boosts_parent(|_| 0), 0);
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one getActor out (no caching, no duplication).
    let calls = std::cell::Cell::new(0);
    zen_boosts_parent(|_| {
        calls.set(calls.get() + 1);
        1
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_repeated_calls_independent() {
    // The port carries no state — repeated calls resolve the seam
    // each time.
    for expected in [7u64, 0, u64::MAX] {
        assert_eq!(zen_boosts_parent(move |_| expected), expected);
    }
}

#[test]
fn unit_security_max_handle_no_panic() {
    // Security pin: the extreme handle forwards cleanly.
    assert_eq!(zen_boosts_parent(|_| u64::MAX), u64::MAX);
}

#[test]
fn family_pair_literal_forwarder_shape() {
    // Family pin: the literal-in-port forwarder family — the B206
    // downloads_list_wrapper port carries the VERBATIM toolbar id
    // "TabsToolbar-customization-target"; this port carries the
    // VERBATIM actor name "ZenBoosts" (witness: both literals reach
    // their seams; both forward the resolved handle unchanged).
    let id = RefCell::new(String::new());
    let out = rewritten_rust::zen::library::downloads_list_wrapper(|n| {
        *id.borrow_mut() = n.to_string();
        Some(5)
    });
    assert_eq!(*id.borrow(), "TabsToolbar-customization-target");
    assert_eq!(out, Some(5));
    let name = RefCell::new(String::new());
    let actor = zen_boosts_parent(|n| {
        *name.borrow_mut() = n.to_string();
        9
    });
    assert_eq!(*name.borrow(), "ZenBoosts");
    assert_eq!(actor, 9);
    assert_ne!(*id.borrow(), *name.borrow());
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect_name = String::new();
        let expect = ref_parent(&mut expect_name);
        let actual_name = RefCell::new(String::new());
        let actual = zen_boosts_parent(|n| {
            *actual_name.borrow_mut() = n.to_string();
            expect
        });
        assert_eq!(*actual_name.borrow(), expect_name, "case {i}");
        assert_eq!(actual, expect, "case {i}");
    }
}
