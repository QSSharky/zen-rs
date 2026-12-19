// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `handle_windowDragEnter(event)` —
// `src/zen/drag-and-drop/ZenDragAndDrop.js:1043-1053` (Q1055 — size 11):
// the guard-then-reset window-drag-enter handler. Citation:
// ZenDragAndDrop.js:1043 — the queue row Q1055 (own line, exact, no
// range). LESSON-80 NOTE: the legs capture their OWN RefCell — the
// `&mut bool` state is observed AFTER the call (a live read inside the
// leg would be E0502). Pins from probe b324_probe.js (74/74 — Node v24
// host-language reimplementation).
use rewritten_rust::zen::drag_and_drop::zen_drag_and_drop::handle_window_drag_enter;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_guard_not_moving() {
    // W1: the moving-tab probe false — early return, state UNCHANGED,
    // no legs.
    let mut out_of_window = true;
    let seq = RefCell::new(Vec::new());
    handle_window_drag_enter(
        false,
        &mut out_of_window,
        Some(vec![1]),
        |x| seq.borrow_mut().push(format!("r{x}")),
        || seq.borrow_mut().push("u".to_string()),
    );
    assert!(out_of_window);
    assert!(seq.borrow().is_empty());
}

#[test]
fn unit_guard_in_window() {
    // W2: the out-of-window flag false — early return, no legs.
    let mut out_of_window = false;
    let seq = RefCell::new(Vec::new());
    handle_window_drag_enter(
        true,
        &mut out_of_window,
        Some(vec![1]),
        |x| seq.borrow_mut().push(format!("r{x}")),
        || seq.borrow_mut().push("u".to_string()),
    );
    assert!(!out_of_window);
    assert!(seq.borrow().is_empty());
}

#[test]
fn unit_guard_pass_full_flow() {
    // W3: both guards pass — the state resets, the extras restore in
    // order, the update fires LAST.
    let mut out_of_window = true;
    let seq = RefCell::new(Vec::new());
    handle_window_drag_enter(
        true,
        &mut out_of_window,
        Some(vec![10, 20]),
        |x| seq.borrow_mut().push(format!("r{x}")),
        || seq.borrow_mut().push("u".to_string()),
    );
    assert!(!out_of_window);
    assert_eq!(*seq.borrow(), vec!["r10", "r20", "u"]);
}

#[test]
fn unit_extras_null() {
    // W4: the `?? []` nullish domain — None iterates NOTHING, the
    // update still fires, the state writes.
    let mut out_of_window = true;
    let seq = RefCell::new(Vec::new());
    handle_window_drag_enter(
        true,
        &mut out_of_window,
        None,
        |x| seq.borrow_mut().push(format!("r{x}")),
        || seq.borrow_mut().push("u".to_string()),
    );
    assert!(!out_of_window);
    assert_eq!(*seq.borrow(), vec!["u"]);
}

#[test]
fn unit_extras_empty() {
    // W5: the empty extras — no restore, the update fires.
    let mut out_of_window = true;
    let seq = RefCell::new(Vec::new());
    handle_window_drag_enter(
        true,
        &mut out_of_window,
        Some(vec![]),
        |x| seq.borrow_mut().push(format!("r{x}")),
        || seq.borrow_mut().push("u".to_string()),
    );
    assert_eq!(*seq.borrow(), vec!["u"]);
}

#[test]
fn unit_state_write_with_empty_extras() {
    // W7: the state write happens even with empty extras.
    let mut out_of_window = true;
    handle_window_drag_enter(true, &mut out_of_window, Some(vec![]), |_| {}, || {});
    assert!(!out_of_window);
}

#[test]
fn unit_three_extras_order() {
    // W8: three extras — the order preserved, the update last.
    let mut out_of_window = true;
    let seq = RefCell::new(Vec::new());
    handle_window_drag_enter(
        true,
        &mut out_of_window,
        Some(vec![1, 2, 3]),
        |x| seq.borrow_mut().push(x),
        || seq.borrow_mut().push(u64::MAX),
    );
    assert_eq!(*seq.borrow(), vec![1, 2, 3, u64::MAX]);
}

#[test]
fn unit_update_fires_once() {
    // W-chain: the update leg fires EXACTLY once on the pass path.
    let mut out_of_window = true;
    let updates = RefCell::new(0usize);
    handle_window_drag_enter(
        true,
        &mut out_of_window,
        Some(vec![5, 6, 7]),
        |_| {},
        || *updates.borrow_mut() += 1,
    );
    assert_eq!(*updates.borrow(), 1);
}
