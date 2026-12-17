// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #downloadsListWrapper()` — the
// leading-`#` private convention DROPPED (B171) —
// `src/zen/library/ZenLibraryWidget.sys.mjs:131` (Q1466 — size 5):
// `return this.#window.document.getElementById("TabsToolbar-
// customization-target");` — the VERBATIM element id lives in the
// port. Citation: ZenLibraryWidget.sys.mjs:131 — the queue row Q1466
// (own line, exact, no range). Pins from probe b206_probe.js P2
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::downloads_list_wrapper;
use std::cell::RefCell;

/// The IN-TEST reference — an independent literal model.
fn ref_wrapper(id_seen: &mut String, value: u64) -> Option<u64> {
    // JS: getElementById("TabsToolbar-customization-target").
    *id_seen = "TabsToolbar-customization-target".to_string();
    Some(value)
}

#[test]
fn unit_id_literal_verbatim() {
    // P2: the VERBATIM element id "TabsToolbar-customization-target"
    // reaches the seam (hyphenated + PascalCase tail — exact
    // spelling).
    let id = RefCell::new(String::new());
    downloads_list_wrapper(|name| {
        *id.borrow_mut() = name.to_string();
        None
    });
    assert_eq!(*id.borrow(), "TabsToolbar-customization-target");
}

#[test]
fn unit_some_handle_forwards() {
    // The found element's handle forwards as Some.
    assert_eq!(downloads_list_wrapper(|_| Some(42)), Some(42));
}

#[test]
fn unit_null_forwards_as_none() {
    // P2: the absent element forwards as None (the ?? semantics
    // belong to the caller; the port forwards the Option).
    assert_eq!(downloads_list_wrapper(|_| None), None);
}

#[test]
fn unit_zero_handle_forwards() {
    // The handle 0 (edge) is SOME — it forwards as Some(0) (no
    // falsy quirk).
    assert_eq!(downloads_list_wrapper(|_| Some(0)), Some(0));
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one getElementById out (no caching).
    let calls = std::cell::Cell::new(0);
    downloads_list_wrapper(|_| {
        calls.set(calls.get() + 1);
        None
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_security_max_handle_no_panic() {
    // Security pin: the extreme handle (u64::MAX) forwards cleanly.
    assert_eq!(downloads_list_wrapper(|_| Some(u64::MAX)), Some(u64::MAX));
}

#[test]
fn family_pair_id_literal_shape() {
    // Family pin: the element-id literal family — the B203
    // reset_container_style port carries "zen-split"/"deck-selected"
    // (attribute/class names); this port carries the VERBATIM toolbar
    // id (distinct literal, shared literal-in-port shape).
    let id = RefCell::new(String::new());
    downloads_list_wrapper(|name| {
        *id.borrow_mut() = name.to_string();
        None
    });
    assert_eq!(*id.borrow(), "TabsToolbar-customization-target");
    assert_ne!(*id.borrow(), "zen-split");
    assert_ne!(*id.borrow(), "zen-library-badge");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect_id = String::new();
        let expect = ref_wrapper(&mut expect_id, i as u64 % 97);
        let actual_id = RefCell::new(String::new());
        let actual = downloads_list_wrapper(|name| {
            *actual_id.borrow_mut() = name.to_string();
            Some(i as u64 % 97)
        });
        assert_eq!(*actual_id.borrow(), expect_id, "case {i}");
        assert_eq!(actual, expect, "case {i}");
    }
}
