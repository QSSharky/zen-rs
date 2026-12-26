// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B235 (2026-12-27): backs queue Q3208 removeGestureListeners —
// original src/zen/window-drag/actors/ZenWindowDragChild.sys.mjs:217.
// Ground truth: probe b235_probe.js 24/24 (pins P2.1-P2.7). The
// sibling (Q3207 addGestureListeners) is covered by
// zen_window_drag_add_gesture_listeners_tests.rs; the predicate
// (Q3211) by zen_window_drag_is_interactive_element_tests.rs.
// Complexity 9 <= 20 — the floor-7 test set (the GOAL section 3
// rule); the 7 P2 pins fold 1:1 (P2.6 — the single win read — is
// structural: the port reads the Option ONCE before the loop; the
// handle is a value — no re-read observable, recorded in the file
// docs). State: Rc<RefCell> leg log (b224-b233 lessons; bind-first
// for every closure capture — the E0597 lesson).
#![forbid(unsafe_code)]
use rewritten_rust::zen::window_drag::actors::child::{
    add_gesture_listeners, remove_gesture_listeners,
};
use std::cell::RefCell;
use std::rc::Rc;

// VERBATIM witness literals (:53 — pinned so they never drift;
// probe P2.4).
const EVENTS: [&str; 4] = ["mousemove", "mouseup", "dragstart", "unload"];

type Log = Rc<RefCell<Vec<(u64, &'static str)>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P2.1: win Some(h) -> the leg runs 4 times in order, h passes
// through on EVERY call.
#[test]
fn t1_some_win_four_calls() {
    let log = state();
    let l2 = log.clone();
    remove_gesture_listeners(Some(42), move |win, t| l2.borrow_mut().push((win, t)));
    let snap = log.borrow();
    assert_eq!(snap.len(), 4, "count");
    let types: Vec<&str> = snap.iter().map(|(_, t)| *t).collect();
    assert_eq!(types, EVENTS, "order");
    assert!(snap.iter().all(|(w, _)| *w == 42), "handle");
}

// P2.2: win None -> the leg runs ZERO times (:219-221 guard).
#[test]
fn t2_none_win_guard() {
    let log = state();
    let l2 = log.clone();
    remove_gesture_listeners(None, move |win, t| l2.borrow_mut().push((win, t)));
    assert_eq!(log.borrow().len(), 0, "guard silent");
}

// P2.3: the GUARD ASYMMETRY vs add — add None: 4 calls (unguarded);
// remove None: 0 calls (guarded). The port structure mirrors the
// JS asymmetry (:210-215 vs :219-221).
#[test]
fn t3_guard_asymmetry_vs_add() {
    let add_log: Rc<RefCell<Vec<Option<u64>>>> = Rc::new(RefCell::new(Vec::new()));
    let a2 = add_log.clone();
    add_gesture_listeners(None, move |win, _| a2.borrow_mut().push(win));
    let rem_log = state();
    let r2 = rem_log.clone();
    remove_gesture_listeners(None, move |win, t| r2.borrow_mut().push((win, t)));
    assert_eq!(add_log.borrow().len(), 4, "add unguarded");
    assert_eq!(rem_log.borrow().len(), 0, "remove guarded");
}

// P2.4: the event list is the SAME VERBATIM 4 (shared with add).
#[test]
fn t4_same_verbatim_list() {
    let log = state();
    let l2 = log.clone();
    remove_gesture_listeners(Some(5), move |win, t| l2.borrow_mut().push((win, t)));
    let snap = log.borrow();
    let types: Vec<&str> = snap.iter().map(|(_, t)| *t).collect();
    assert_eq!(types, EVENTS, "list");
}

// P2.5: Some(0) is a REAL handle — the presence guard does NOT
// confuse it with None (the B358 I10 precedent: falsy-handle
// confusion hazard — the probe caught the raw-`!win` mis-model
// BEFORE the port).
#[test]
fn t5_some_zero_real_handle() {
    let log = state();
    let l2 = log.clone();
    remove_gesture_listeners(Some(0), move |win, t| l2.borrow_mut().push((win, t)));
    let snap = log.borrow();
    assert_eq!(snap.len(), 4, "guard passed Some(0)");
    assert!(snap.iter().all(|(w, _)| *w == 0), "zero rides");
}

// P2.7: PURE — two identical runs equal.
#[test]
fn t6_pure() {
    let run = || {
        let log = state();
        let l2 = log.clone();
        remove_gesture_listeners(Some(8), move |win, t| l2.borrow_mut().push((win, t)));
        // bind-first (the E0597 tail-temp lesson).
        let snap = log.borrow();
        snap.clone()
    };
    assert_eq!(run(), run(), "PURE");
}

// Independence: two runs with different handles — no state carry.
#[test]
fn t7_independence() {
    let a = state();
    let a2 = a.clone();
    remove_gesture_listeners(Some(1), move |win, t| a2.borrow_mut().push((win, t)));
    let b = state();
    let b2 = b.clone();
    remove_gesture_listeners(Some(2), move |win, t| b2.borrow_mut().push((win, t)));
    let sa = a.borrow();
    let sb = b.borrow();
    assert!(sa.iter().all(|(w, _)| *w == 1), "run A");
    assert!(sb.iter().all(|(w, _)| *w == 2), "run B");
}
