// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#fixCtrlTabBehavior()` —
// `src/zen/spaces/ZenSpaceManager.mjs:2823` (Q2751 — size 4):
// `ctrlTab.uninit(); ctrlTab.readPref();` — the two ambient ctrlTab
// FFI legs in ORDER. Citation: ZenSpaceManager.mjs:2823 — the queue
// row Q2751 (own line, exact, no range). Pins from probe
// b199_probe.js P4 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::spaces::fix_ctrl_tab_behavior;
use std::cell::RefCell;

/// The IN-TEST reference — an independent two-leg order model.
fn ref_fix_ctrl_tab(order: &mut Vec<&'static str>) {
    // JS: ctrlTab.uninit(); — FIRST.
    order.push("uninit");
    // JS: ctrlTab.readPref(); — SECOND.
    order.push("readPref");
}

#[test]
fn unit_order_uninit_before_read_pref() {
    // P4 order witness: uninit runs BEFORE readPref (the JS
    // sequence — structural: the port calls the seams in order).
    let order = RefCell::new(Vec::new());
    fix_ctrl_tab_behavior(
        || order.borrow_mut().push("uninit"),
        || order.borrow_mut().push("readPref"),
    );
    assert_eq!(*order.borrow(), vec!["uninit", "readPref"]);
}

#[test]
fn unit_each_leg_exactly_once() {
    // One call in — one uninit + one readPref out (no retry loops,
    // no duplication).
    let uninit_calls = std::cell::Cell::new(0);
    let read_calls = std::cell::Cell::new(0);
    fix_ctrl_tab_behavior(
        || uninit_calls.set(uninit_calls.get() + 1),
        || read_calls.set(read_calls.get() + 1),
    );
    assert_eq!(uninit_calls.get(), 1);
    assert_eq!(read_calls.get(), 1);
}

#[test]
fn unit_repeated_calls_stable_sequence() {
    // The «Intentionally keep it as async!» note marks the asyncness
    // as the CALL-SITE wrapper's business — the two legs themselves
    // are plain synchronous calls; every invocation repeats the
    // same sequence (no hidden state).
    for _ in 0..5 {
        let order = RefCell::new(Vec::new());
        fix_ctrl_tab_behavior(
            || order.borrow_mut().push("uninit"),
            || order.borrow_mut().push("readPref"),
        );
        assert_eq!(*order.borrow(), vec!["uninit", "readPref"]);
    }
}

#[test]
fn unit_seams_take_no_arguments() {
    // The ctrlTab legs receive NOTHING from the port (the ambient
    // module resolves host-side — no arguments cross the seam); the
    // unit FnOnce shape IS the witness.
    let mut called = false;
    fix_ctrl_tab_behavior(
        || {
            called = true;
        },
        || {},
    );
    assert!(called);
}

#[test]
fn unit_security_no_state_between_calls() {
    // Security pin: prior calls never influence later ones (the
    // port carries no state — pure sequence).
    for round in 0..3 {
        let order = RefCell::new(Vec::new());
        fix_ctrl_tab_behavior(
            || order.borrow_mut().push("u"),
            || order.borrow_mut().push("r"),
        );
        assert_eq!(*order.borrow(), vec!["u", "r"], "round {round}");
    }
}

#[test]
fn family_pair_two_leg_order_shape() {
    // Family pin (B198 — get_tab_state Q2997): the two-leg ORDER
    // shape (seam A before seam B, witnessed via a shared order
    // sink) — the family recurs across the codebase; this port's
    // distinct shape: BOTH legs are argument-less (the ambient
    // module carries the state).
    let order = RefCell::new(Vec::new());
    rewritten_rust::zen::tabs::get_tab_state(
        1,
        |_| {
            order.borrow_mut().push("get");
            "{}".to_string()
        },
        |_| order.borrow_mut().push("parse"),
    );
    fix_ctrl_tab_behavior(
        || order.borrow_mut().push("uninit"),
        || order.borrow_mut().push("readPref"),
    );
    assert_eq!(*order.borrow(), vec!["get", "parse", "uninit", "readPref"]);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect = Vec::new();
        ref_fix_ctrl_tab(&mut expect);
        let actual = RefCell::new(Vec::new());
        fix_ctrl_tab_behavior(
            || actual.borrow_mut().push("uninit"),
            || actual.borrow_mut().push("readPref"),
        );
        assert_eq!(*actual.borrow(), expect, "case {i}");
    }
}
