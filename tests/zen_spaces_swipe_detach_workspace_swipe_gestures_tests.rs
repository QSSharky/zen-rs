// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B227 (2026-12-27): backs queue Q2797 detachWorkspaceSwipeGestures —
// original src/zen/spaces/ZenSpacesSwipe.mjs:85. Ground truth:
// probe b227_probe.js 14/14 (pins D1-D7). The commit sibling
// (Q2796 attachWorkspaceSwipeGestures) is covered by
// zen_spaces_swipe_attach_workspace_swipe_gestures_tests.rs.
// Complexity 5 <= 20 — the floor-7 test set (the GOAL §3 rule);
// D1-D7 pins fold into 7 tests (D7 mirror-symmetry witness runs
// BOTH halves). Cell/RefCell/Rc + join-discipline + bind-first
// applied from the start (b224/b225 lessons).
use rewritten_rust::zen::spaces::spaces_swipe::{
    attach_workspace_swipe_gestures, detach_workspace_swipe_gestures, SwipeGestureElementHandle,
    SwipeGestureHandlerHandle,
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
// the probe D6 discipline).
const EXPECTED_ORDER: &str = "MozSwipeGestureMayStart|MozSwipeGestureStart|\
MozSwipeGestureUpdate|MozSwipeGesture|MozSwipeGestureEnd";

// D1: five calls, types in ARRAY ORDER (the joined log IS the
// order witness).
#[test]
fn t1_order() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    detach_workspace_swipe_gestures(&EL, &HANDLER, type_witness(&log));
    let joined = log.borrow().join("|");
    assert_eq!(
        joined, EXPECTED_ORDER,
        "the five types ride in source order"
    );
}

// D2: the capture flag is true on EVERY call (VERBATIM literal).
#[test]
fn t2_capture() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    detach_workspace_swipe_gestures(&EL, &HANDLER, full_witness(&log));
    let entries = log.borrow().clone();
    let trues = entries.iter().filter(|e| e.ends_with(":true")).count();
    assert_eq!(trues, 5, "capture=true on all five calls");
}

// D3: the element carrier (HOST tag 700) rides EVERY call.
#[test]
fn t3_element_identity() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    detach_workspace_swipe_gestures(&EL, &HANDLER, full_witness(&log));
    let entries = log.borrow().clone();
    let with_el = entries.iter().filter(|e| e.starts_with("700:")).count();
    assert_eq!(with_el, 5, "the element tag rides every call");
}

// D4: the handler carrier (`this`, HOST tag 800) rides EVERY call.
#[test]
fn t4_handler_identity() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    detach_workspace_swipe_gestures(&EL, &HANDLER, full_witness(&log));
    let entries = log.borrow().clone();
    let with_h = entries.iter().filter(|e| e.contains(":800:")).count();
    assert_eq!(with_h, 5, "the handler tag rides every call");
}

// D5: exactly five calls — no early exit, no dedup (count pin).
#[test]
fn t5_count() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    detach_workspace_swipe_gestures(&EL, &HANDLER, type_witness(&log));
    let n = log.borrow().len();
    assert_eq!(n, 5, "exactly five leg calls");
}

// D6: PURE — two identical runs equal (bind-first applied).
#[test]
fn t6_pure() {
    let run = || {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        detach_workspace_swipe_gestures(&EL, &HANDLER, type_witness(&log));
        let joined = log.borrow().join("|");
        (joined)
    };
    let r1 = run();
    let r2 = run();
    assert_eq!(r1, r2);
    assert_eq!(r1, EXPECTED_ORDER);
}

// D7: MIRROR SYMMETRY — attach and detach fire the SAME type
// sequence (the pair shares the loop shape; probe A7 witness).
#[test]
fn t7_mirror_symmetry() {
    let la: Log = Rc::new(RefCell::new(Vec::new()));
    let ld: Log = Rc::new(RefCell::new(Vec::new()));
    attach_workspace_swipe_gestures(&EL, &HANDLER, type_witness(&la));
    detach_workspace_swipe_gestures(&EL, &HANDLER, type_witness(&ld));
    let ja = la.borrow().join("|");
    let jd = ld.borrow().join("|");
    assert_eq!(ja, jd, "attach/detach fire the SAME type sequence (mirror)");
}
