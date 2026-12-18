// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onUpdatePickerObserver(data)` —
// `src/zen/boosts/ZenBoostsEditor.mjs:682` (Q0480 — size 11):
// `if (!data) { return; } if (data == "onenable") {
// this.#addPickerObserver(); } else if (data == "ondisable") {
// this.#removePickerObserver(); }` — the FALSY guard `!data` maps to
// the seam Option<&str> (None → return); the empty-string falsy case
// is NON-OBSERVABLE (probe U3: JS `!""` returns early, the typed seam
// carries Some("") through to the two comparisons — both false → no
// leg either way, net identical). Pins from probe b248_probe.js U1–U8
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::on_update_picker_observer;
use std::cell::RefCell;

/// The IN-TEST reference dispatcher — an independent model of the
/// falsy guard + the two VERBATIM topic comparisons.
fn ref_dispatch(data: Option<&str>) -> Vec<&'static str> {
    let mut order = Vec::new();
    // JS: if (!data) { return; } — null/undefined return; the empty
    // string ALSO returns in JS, but Some("") reaches the comparisons
    // here and matches NEITHER topic (net identical: no leg).
    if let Some(d) = data {
        if d == "onenable" {
            order.push("add");
        } else if d == "ondisable" {
            order.push("remove");
        }
    }
    order
}

#[test]
fn unit_none_guard_returns() {
    // U1: None (null/undefined) → the falsy guard returns → SILENT.
    let order = RefCell::new(Vec::new());
    on_update_picker_observer(
        None,
        || order.borrow_mut().push("add"),
        || order.borrow_mut().push("remove"),
    );
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_empty_string_neither_leg() {
    // U3: the empty string matches NEITHER topic → SILENT (the typed
    // seam carries Some("") through; net identical to the JS falsy
    // early-return — NON-OBSERVABLE difference).
    let order = RefCell::new(Vec::new());
    on_update_picker_observer(
        Some(""),
        || order.borrow_mut().push("add"),
        || order.borrow_mut().push("remove"),
    );
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_onenable_add_only() {
    // U4: "onenable" → the addPickerObserver leg ONLY.
    let order = RefCell::new(Vec::new());
    on_update_picker_observer(
        Some("onenable"),
        || order.borrow_mut().push("add"),
        || order.borrow_mut().push("remove"),
    );
    assert_eq!(*order.borrow(), vec!["add"]);
}

#[test]
fn unit_ondisable_remove_only() {
    // U5: "ondisable" → the removePickerObserver leg ONLY.
    let order = RefCell::new(Vec::new());
    on_update_picker_observer(
        Some("ondisable"),
        || order.borrow_mut().push("add"),
        || order.borrow_mut().push("remove"),
    );
    assert_eq!(*order.borrow(), vec!["remove"]);
}

#[test]
fn unit_other_topic_neither_leg() {
    // U6: any OTHER string matches neither topic → SILENT.
    let order = RefCell::new(Vec::new());
    on_update_picker_observer(
        Some("other"),
        || order.borrow_mut().push("add"),
        || order.borrow_mut().push("remove"),
    );
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_case_sensitive_topics() {
    // U7: the comparisons are case-SENSITIVE — "ONENABLE" matches
    // neither topic → SILENT (Rust `==` on &str mirrors JS `==`
    // string equality here).
    let order = RefCell::new(Vec::new());
    on_update_picker_observer(
        Some("ONENABLE"),
        || order.borrow_mut().push("add"),
        || order.borrow_mut().push("remove"),
    );
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_topics_mutually_exclusive() {
    // U8: one call fires AT MOST ONE leg (the else-if chain) —
    // "onenable" NEVER also fires the remove leg.
    let calls = std::cell::Cell::new(0);
    on_update_picker_observer(
        Some("onenable"),
        || calls.set(calls.get() + 1),
        || calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 1);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: the dispatched legs match the independent
    // reference over the topic spread (None, empty, both topics,
    // near-miss casing, other) — stable answers, no drift.
    for i in 0..1000 {
        let data = match i % 6 {
            0 => None,
            1 => Some(""),
            2 => Some("onenable"),
            3 => Some("ondisable"),
            4 => Some("ONENABLE"),
            _ => Some("x"),
        };
        let got = RefCell::new(Vec::new());
        on_update_picker_observer(
            data,
            || got.borrow_mut().push("add"),
            || got.borrow_mut().push("remove"),
        );
        assert_eq!(*got.borrow(), ref_dispatch(data), "case {i}");
    }
}
