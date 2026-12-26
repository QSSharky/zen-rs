// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B227 (2026-12-27): backs queue Q2796 attachWorkspaceSwipeGestures —
// original src/zen/spaces/ZenSpacesSwipe.mjs:79. Ground truth:
// probe b227_probe.js 14/14 (pins A1-A7). The commit sibling
// (Q2797 detachWorkspaceSwipeGestures) is covered by
// zen_spaces_swipe_detach_workspace_swipe_gestures_tests.rs.
// Complexity 5 <= 20 — the floor-7 test set (the GOAL §3 rule);
// A1-A7 pins fold into 7 tests. The element/handler are opaque
// carriers with HOST tags (the port never inspects the payload —
// the witnesses compare the tags). Cell/RefCell/Rc + join-
// discipline + bind-first applied from the start (b224/b225
// lessons).
use rewritten_rust::zen::spaces::spaces_swipe::{
    attach_workspace_swipe_gestures, SwipeGestureElementHandle, SwipeGestureHandlerHandle,
};
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

const EL: SwipeGestureElementHandle = SwipeGestureElementHandle(700);
const HANDLER: SwipeGestureHandlerHandle = SwipeGestureHandlerHandle(800);

// The type witness: records only the event type string.
fn type_witness(
    log: &Log,
) -> impl FnMut(&SwipeGestureElementHandle, &str, &SwipeGestureHandlerHandle, bool) {
    let l = log.clone();
    move |_el, t, _h, _cap| {
        l.borrow_mut().push(t.to_string());
    }
}

// The full witness: element tag : type : handler tag : capture.
fn full_witness(
    log: &Log,
) -> impl FnMut(&SwipeGestureElementHandle, &str, &SwipeGestureHandlerHandle, bool) {
    let l = log.clone();
    move |el, t, h, cap| {
        l.borrow_mut()
            .push(format!("{}:{}:{}:{}", el.0, t, h.0, cap));
    }
}

// The VERBATIM five-type sequence (independent literal copy —
// the probe A6 discipline).
const EXPECTED_ORDER: &str = "MozSwipeGestureMayStart|MozSwipeGestureStart|\
MozSwipeGestureUpdate|MozSwipeGesture|MozSwipeGestureEnd";

// A1: five calls, types in ARRAY ORDER (the joined log IS the
// order witness).
#[test]
fn t1_order() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    attach_workspace_swipe_gestures(&EL, &HANDLER, type_witness(&log));
    let joined = log.borrow().join("|");
    assert_eq!(
        joined, EXPECTED_ORDER,
        "the five types ride in source order"
    );
}

// A2: the capture flag is true on EVERY call (VERBATIM literal —
// capture-phase listening).
#[test]
fn t2_capture() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    attach_workspace_swipe_gestures(&EL, &HANDLER, full_witness(&log));
    let entries = log.borrow().clone();
    let trues = entries.iter().filter(|e| e.ends_with(":true")).count();
    assert_eq!(trues, 5, "capture=true on all five calls");
}

// A3: the element carrier (HOST tag 700) rides EVERY call.
#[test]
fn t3_element_identity() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    attach_workspace_swipe_gestures(&EL, &HANDLER, full_witness(&log));
    let entries = log.borrow().clone();
    let with_el = entries.iter().filter(|e| e.starts_with("700:")).count();
    assert_eq!(with_el, 5, "the element tag rides every call");
}

// A4: the handler carrier (`this`, HOST tag 800) rides EVERY call.
#[test]
fn t4_handler_identity() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    attach_workspace_swipe_gestures(&EL, &HANDLER, full_witness(&log));
    let entries = log.borrow().clone();
    let with_h = entries.iter().filter(|e| e.contains(":800:")).count();
    assert_eq!(with_h, 5, "the handler tag rides every call");
}

// A5: exactly five calls — no early exit, no dedup (count pin).
#[test]
fn t5_count() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    attach_workspace_swipe_gestures(&EL, &HANDLER, type_witness(&log));
    let n = log.borrow().len();
    assert_eq!(n, 5, "exactly five leg calls");
}

// A6: PURE — two identical runs equal (bind-first applied).
#[test]
fn t6_pure() {
    let run = || {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        attach_workspace_swipe_gestures(&EL, &HANDLER, type_witness(&log));
        let joined = log.borrow().join("|");
        (joined)
    };
    let r1 = run();
    let r2 = run();
    assert_eq!(r1, r2);
    assert_eq!(r1, EXPECTED_ORDER);
}

// A7: QUIRK (1) — the bare MozSwipeGesture (no suffix) and
// MozSwipeGestureEnd are BOTH present: distinct types, each
// exactly once.
#[test]
fn t7_distinct_types() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    attach_workspace_swipe_gestures(&EL, &HANDLER, type_witness(&log));
    let l = log.borrow();
    let bare = l.iter().filter(|t| *t == "MozSwipeGesture").count();
    let end = l.iter().filter(|t| *t == "MozSwipeGestureEnd").count();
    assert_eq!(bare, 1, "the bare type rides exactly once");
    assert_eq!(end, 1, "the End type rides exactly once");
}
