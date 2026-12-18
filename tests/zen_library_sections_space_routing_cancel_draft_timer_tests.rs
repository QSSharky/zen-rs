// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#cancelDraftTimer()` —
// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:251`
// (Q1698 — size 6): the truthiness-guarded draft-timer
// canceller (0 legs on null / 2 legs on a handle). Citation:
// ZenLibrarySpaceRoutingSection.mjs:251 — the queue row Q1698
// (own line, exact, no range). Pins from probe b243_probe.js P1
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::library::sections::space_routing::cancel_draft_timer;
use std::cell::RefCell;

fn run_cancel(order: &RefCell<Vec<String>>, draft_timer: Option<u64>) {
    cancel_draft_timer(
        draft_timer,
        |handle| {
            order.borrow_mut().push(format!("clear:{handle}"));
        },
        || {
            order.borrow_mut().push("nullify".to_string());
        },
    );
}

fn reference_cancel(order: &RefCell<Vec<String>>, draft_timer: Option<u64>) {
    // Independent test reference for the original body
    // (ZenLibrarySpaceRoutingSection.mjs:251-256): the truthiness
    // guard — null (None) skips BOTH legs; a handle runs
    // clearTimeout(handle) then the null write.
    if let Some(handle) = draft_timer {
        order.borrow_mut().push(format!("clear:{handle}"));
        order.borrow_mut().push("nullify".to_string());
    }
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference across the
    // guard matrix (None + several handles).
    for timer in [None, Some(0), Some(1), Some(7), Some(u64::MAX)] {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_cancel(&port, timer);
        reference_cancel(&reference, timer);
        assert_eq!(*port.borrow(), *reference.borrow(), "timer {timer:?}");
    }
}

#[test]
fn null_guard_zero_legs() {
    // None (null — falsy) skips BOTH legs: NO clear, NO nullify
    // (probe P1 null witness).
    let order = RefCell::new(Vec::new());
    run_cancel(&order, None);
    assert!(order.borrow().is_empty());
}

#[test]
fn handle_two_legs_exact_order() {
    // A handle runs BOTH legs in order: clear → nullify (probe
    // P1 handle witness).
    let order = RefCell::new(Vec::new());
    run_cancel(&order, Some(7));
    assert_eq!(
        *order.borrow(),
        vec!["clear:7".to_string(), "nullify".to_string()]
    );
}

#[test]
fn clear_leg_receives_exact_handle() {
    // The clear leg carries the EXACT handle value (the
    // clearTimeout argument — not a constant).
    let order = RefCell::new(Vec::new());
    run_cancel(&order, Some(12345));
    assert_eq!(order.borrow()[0], "clear:12345");
}

#[test]
fn truthiness_edge_some_zero() {
    // EDGE recorded (probe P1 note): the JS setTimeout ids start
    // at 1 — a Some(0) handle is PRESENT (truthy) in the port
    // mirror while the JS number 0 is falsy; the edge is
    // unreachable host-side (ids >= 1). The port treats Some(0)
    // as a handle — BOTH legs run.
    let order = RefCell::new(Vec::new());
    run_cancel(&order, Some(0));
    assert_eq!(
        *order.borrow(),
        vec!["clear:0".to_string(), "nullify".to_string()]
    );
}

#[test]
fn family_in_family_legs() {
    // The FAMILY pin: cancel_draft_timer is called by BOTH
    // start_new_route and edit_route as the leading leg — its
    // null arm keeps that leading leg SILENT (0 legs), the
    // handle arm its two legs.
    let null_order = RefCell::new(Vec::new());
    run_cancel(&null_order, None);
    assert!(null_order.borrow().is_empty());
    let handle_order = RefCell::new(Vec::new());
    run_cancel(&handle_order, Some(3));
    assert_eq!(handle_order.borrow().len(), 2);
}

#[test]
fn literal_leg_counts() {
    // The counts: 0 legs (null arm) / 2 legs (handle arm).
    let null_order = RefCell::new(Vec::new());
    run_cancel(&null_order, None);
    assert_eq!(null_order.borrow().len(), 0);
    let handle_order = RefCell::new(Vec::new());
    run_cancel(&handle_order, Some(1));
    assert_eq!(handle_order.borrow().len(), 2);
}

#[test]
fn security_handles() {
    // Security pins: u64::MAX handle rides the clear leg without
    // overflow or truncation.
    let order = RefCell::new(Vec::new());
    run_cancel(&order, Some(u64::MAX));
    assert_eq!(order.borrow()[0], format!("clear:{}", u64::MAX));
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the guard matrix stable (no drift).
    for i in 0..1000u64 {
        let timer = if i % 2 == 0 { None } else { Some(i + 1) };
        let order = RefCell::new(Vec::new());
        run_cancel(&order, timer);
        let expected = if timer.is_none() { 0 } else { 2 };
        assert_eq!(order.borrow().len(), expected, "iteration {i}");
    }
}
