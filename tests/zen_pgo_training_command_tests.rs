// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#command(id)` — the leading-`#`
// private convention DROPPED (B171) —
// `src/zen/common/sys/ZenPGOTraining.sys.mjs:348` (Q0895 — size 3):
// `this.#document.getElementById(id)?.doCommand();` — the optional
// chaining IS port-side logic. Citation: ZenPGOTraining.sys.mjs:348
// — the queue row Q0895 (own line, exact, no range). Pins from probe
// b205_probe.js P2 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::common::command;
use std::cell::Cell;

/// The IN-TEST reference — an independent optional-chain model.
fn ref_command(element: Option<u64>, seen: &mut Cell<u64>, ran: &mut Cell<bool>) {
    // JS: getElementById(id)?.doCommand() — skip when absent.
    if let Some(el) = element {
        seen.set(el);
        ran.set(true);
    }
}

#[test]
fn unit_present_element_runs_do_command() {
    // P2: an element found by the id — the doCommand leg runs with
    // the handle.
    let handle_seen = Cell::new(0);
    command("cmd_closeWindow", |_| Some(42), |h| handle_seen.set(h));
    assert_eq!(handle_seen.get(), 42);
}

#[test]
fn unit_absent_element_skips() {
    // P2 witness: a NULL element (the ?. leg) SKIPS the doCommand
    // seam entirely (the counter stays at zero).
    let calls = Cell::new(0);
    command("missing-id", |_| None, |_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_id_passthrough() {
    // The id reaches the getElementById seam verbatim (the port
    // performs no rewriting).
    let id_seen = std::cell::RefCell::new(String::new());
    command(
        "zen-command-x",
        |id| {
            *id_seen.borrow_mut() = id.to_string();
            None
        },
        |_| (),
    );
    assert_eq!(*id_seen.borrow(), "zen-command-x");
}

#[test]
fn unit_seam_called_exactly_once_when_present() {
    // One present call — one doCommand (no duplication).
    let calls = Cell::new(0);
    command("id", |_| Some(1), |_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_zero_handle_runs() {
    // The handle 0 (edge) is PRESENT — the chain runs (the port
    // checks Option-ness, not handle truthiness).
    let ran = Cell::new(false);
    command("id", |_| Some(0), |_| ran.set(true));
    assert!(ran.get());
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: extreme handles (u64::MAX) pass through cleanly;
    // empty ids never panic.
    command("id", |_| Some(u64::MAX), |_| ());
    command("", |_| None, |_| ());
    // no panic — the port is pure chain orchestration.
}

#[test]
fn family_pair_optional_chain_shape() {
    // Family pin: the optional-chain family — the B204
    // top-window siblings resolve the chain HOST-side (the seam
    // returns the resolved Option); this port carries the chain
    // logic PORT-side (witness: the None branch is observable here).
    let mut seen = Cell::new(0);
    let mut ran = Cell::new(false);
    ref_command(None, &mut seen, &mut ran);
    assert!(!ran.get());
    ref_command(Some(9), &mut seen, &mut ran);
    assert!(ran.get());
    assert_eq!(seen.get(), 9);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every element presence matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let element = if i % 2 == 0 { Some(i as u64) } else { None };
        let mut expect_seen = Cell::new(0);
        let mut expect_ran = Cell::new(false);
        ref_command(element, &mut expect_seen, &mut expect_ran);
        let actual_seen = Cell::new(0);
        let actual_ran = Cell::new(false);
        command(
            "id",
            move |_| element,
            |h| {
                actual_seen.set(h);
                actual_ran.set(true);
            },
        );
        assert_eq!(actual_ran.get(), expect_ran.get(), "case {i}");
        assert_eq!(actual_seen.get(), expect_seen.get(), "case {i}");
    }
}
