// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B235 (2026-12-27): backs queue Q3207 addGestureListeners —
// original src/zen/window-drag/actors/ZenWindowDragChild.sys.mjs:210.
// Ground truth: probe b235_probe.js 24/24 (pins P1.1-P1.7). The
// sibling (Q3208 removeGestureListeners) is covered by
// zen_window_drag_remove_gesture_listeners_tests.rs; the predicate
// (Q3211) by zen_window_drag_is_interactive_element_tests.rs.
// Complexity 6 <= 20 — the floor-7 test set (the GOAL section 3
// rule); the 7 P1 pins fold 1:1 (P1.6 — the leg signature — is the
// compile-time pin: the leg takes (win, type) ONLY, no options/
// receiver — recorded in the file docs, not runtime-assertable).
// State: Rc<RefCell> leg log (b224-b233 lessons; bind-first for
// every closure capture — the E0597 lesson).
#![forbid(unsafe_code)]
use rewritten_rust::zen::window_drag::actors::child::add_gesture_listeners;
use std::cell::RefCell;
use std::rc::Rc;

// VERBATIM witness literals (:53 — pinned so they never drift;
// probe P1.4).
const EVENTS: [&str; 4] = ["mousemove", "mouseup", "dragstart", "unload"];

type Log = Rc<RefCell<Vec<(Option<u64>, &'static str)>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P1.1: the leg runs EXACTLY 4 times, types in the VERBATIM order.
#[test]
fn t1_four_calls_verbatim_order() {
    let log = state();
    let l2 = log.clone();
    add_gesture_listeners(Some(42), move |win, event_type| {
        l2.borrow_mut().push((win, event_type));
    });
    let snap = log.borrow();
    assert_eq!(snap.len(), 4, "count");
    let types: Vec<&str> = snap.iter().map(|(_, t)| *t).collect();
    assert_eq!(types, EVENTS, "order");
}

// P1.2: the win handle passes THROUGH unchanged on EVERY call.
#[test]
fn t2_win_handle_passthrough() {
    let log = state();
    let l2 = log.clone();
    add_gesture_listeners(Some(42), move |win, _| l2.borrow_mut().push((win, "x")));
    let snap = log.borrow();
    assert_eq!(
        snap.iter().map(|(w, _)| *w).collect::<Vec<_>>(),
        vec![Some(42); 4],
        "handle"
    );
}

// P1.3: win None -> the leg STILL runs 4 times (NO port guard —
// the null-win TypeError is host-conducted; the loop is unguarded).
#[test]
fn t3_none_win_leg_still_runs() {
    let log = state();
    let l2 = log.clone();
    add_gesture_listeners(None, move |win, _| l2.borrow_mut().push((win, "x")));
    let snap = log.borrow();
    assert_eq!(snap.len(), 4, "count");
    assert!(snap.iter().all(|(w, _)| w.is_none()), "None rides");
}

// P1.4+P1.5: the event list rides VERBATIM (:53); first call
// mousemove, last call unload (the loop order).
#[test]
fn t4_events_verbatim_order() {
    let log = state();
    let l2 = log.clone();
    add_gesture_listeners(Some(7), move |_, t| l2.borrow_mut().push((None, t)));
    let snap = log.borrow();
    let types: Vec<&str> = snap.iter().map(|(_, t)| *t).collect();
    assert_eq!(types, EVENTS, "list");
    assert_eq!(types[0], "mousemove", "first");
    assert_eq!(types[3], "unload", "last");
}

// B358 I10 cross-check: Some(0) is a REAL handle — the opaque
// value rides unchanged (never confused with None).
#[test]
fn t5_some_zero_real_handle() {
    let log = state();
    let l2 = log.clone();
    add_gesture_listeners(Some(0), move |win, _| l2.borrow_mut().push((win, "x")));
    let snap = log.borrow();
    assert_eq!(snap.len(), 4, "count");
    assert!(snap.iter().all(|(w, _)| *w == Some(0)), "zero handle rides");
}

// P1.7: PURE — two identical runs equal.
#[test]
fn t6_pure() {
    let run = || {
        let log = state();
        let l2 = log.clone();
        add_gesture_listeners(Some(9), move |win, t| l2.borrow_mut().push((win, t)));
        // bind-first (the E0597 tail-temp lesson): the borrow must
        // not ride the closure tail.
        let snap = log.borrow();
        snap.clone()
    };
    assert_eq!(run(), run(), "PURE");
}

// Independence: two runs with different handles — no state carry
// (the port reads no ambient).
#[test]
fn t7_independence() {
    let a = state();
    let a2 = a.clone();
    add_gesture_listeners(Some(1), move |win, t| a2.borrow_mut().push((win, t)));
    let b = state();
    let b2 = b.clone();
    add_gesture_listeners(Some(2), move |win, t| b2.borrow_mut().push((win, t)));
    let sa = a.borrow();
    let sb = b.borrow();
    assert!(sa.iter().all(|(w, _)| *w == Some(1)), "run A");
    assert!(sb.iter().all(|(w, _)| *w == Some(2)), "run B");
}
