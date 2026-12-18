// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#handlePageChange()` —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:482` (Q0595 — size 8):
// `if (this.#currentState !== SelectorComponent.STATES.SELECTED) { return; }
// this.updateHighlight(); this.#setSelectorComponentPosition();` — the
// GUARD is a strict `!==` against the VERBATIM "selected"; the TWO
// trailing legs run in order. The leading-`#` private convention is
// DROPPED (B171). Pins from probe b248_probe.js H1–H7 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{handle_page_change, STATE_SELECTED};
use std::cell::RefCell;

#[test]
fn unit_state_selected_verbatim() {
    // The constant mirrors the JS STATES.SELECTED value VERBATIM.
    assert_eq!(STATE_SELECTED, "selected");
}

#[test]
fn unit_selected_runs_both_legs() {
    // H1: the "selected" state passes the guard → BOTH legs run.
    let order = RefCell::new(Vec::new());
    handle_page_change(
        STATE_SELECTED,
        || order.borrow_mut().push("highlight"),
        || order.borrow_mut().push("position"),
    );
    assert_eq!(*order.borrow(), vec!["highlight", "position"]);
}

#[test]
fn unit_leg_order_highlight_first() {
    // H7: updateHighlight runs BEFORE setSelectorComponentPosition
    // (the JS statement sequence).
    let order = RefCell::new(Vec::new());
    handle_page_change(
        "selected",
        || order.borrow_mut().push(1),
        || order.borrow_mut().push(2),
    );
    assert_eq!(*order.borrow(), vec![1, 2]);
}

#[test]
fn unit_selecting_state_guard_returns() {
    // H2: the "selecting" state fails the guard → SILENT (no legs).
    let order = RefCell::new(Vec::new());
    handle_page_change(
        "selecting",
        || order.borrow_mut().push("highlight"),
        || order.borrow_mut().push("position"),
    );
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_other_state_guard_returns() {
    // H3: any OTHER state string fails the guard → SILENT.
    let order = RefCell::new(Vec::new());
    handle_page_change(
        "other",
        || order.borrow_mut().push("highlight"),
        || order.borrow_mut().push("position"),
    );
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_empty_state_guard_returns() {
    // H4/H5 analogue: the empty state string fails the guard
    // ("" !== "selected") → SILENT.
    let order = RefCell::new(Vec::new());
    handle_page_change(
        "",
        || order.borrow_mut().push("highlight"),
        || order.borrow_mut().push("position"),
    );
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_case_sensitive_guard() {
    // H6: the comparison is case-SENSITIVE — "SELECTED" !== "selected"
    // → SILENT (Rust `!=` on &str matches the JS `!==` here).
    let order = RefCell::new(Vec::new());
    handle_page_change(
        "SELECTED",
        || order.borrow_mut().push("highlight"),
        || order.borrow_mut().push("position"),
    );
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_legs_once_each_per_call() {
    // One guarded call in — exactly one highlight + one position leg.
    let calls = std::cell::Cell::new(0);
    handle_page_change(
        "selected",
        || calls.set(calls.get() + 1),
        || calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 2);
}

#[test]
fn purity_1000_guard_reference() {
    // Purity x1000: the guard decision matches an independent
    // reference over the state spread — the legs fire IF AND ONLY IF
    // the state equals the VERBATIM "selected".
    for i in 0..1000 {
        let state = match i % 5 {
            0 => "selected",
            1 => "selecting",
            2 => "SELECTED",
            3 => "",
            _ => "other",
        };
        let fired = std::cell::Cell::new(0);
        handle_page_change(
            state,
            || fired.set(fired.get() + 1),
            || fired.set(fired.get() + 1),
        );
        let expect = if state == STATE_SELECTED { 2 } else { 0 };
        assert_eq!(fired.get(), expect, "case {i} state {state}");
    }
}
