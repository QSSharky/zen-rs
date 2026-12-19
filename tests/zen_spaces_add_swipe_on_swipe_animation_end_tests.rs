// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onSwipeAnimationEnd()` —
// `src/zen/spaces/ZenSpaceAddSwipe.mjs:197-200`
// (Q2576): the cancel-animation-end hook (the swipe-add family).
// Pins from probe b322_probe.js (57/57 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::spaces::add_swipe::on_swipe_animation_end;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_order_set_then_after() {
    // OE1: set(0) THEN after (the leg order).
    let order = RefCell::new(Vec::<String>::new());
    on_swipe_animation_end(
        |v: f64| order.borrow_mut().push(format!("set:{v}")),
        || order.borrow_mut().push("after".to_string()),
    );
    assert_eq!(order.borrow().as_slice(), ["set:0", "after"]);
}

#[test]
fn unit_set_value_plus_zero() {
    // OE2 chain: the setter receives EXACTLY +0.
    let seen = RefCell::new(Vec::<f64>::new());
    on_swipe_animation_end(|v: f64| seen.borrow_mut().push(v), || {});
    let vals = seen.borrow();
    assert_eq!(vals.len(), 1);
    assert_eq!(vals[0], 0.0);
    assert!(!vals[0].is_sign_negative());
}

#[test]
fn unit_after_once() {
    // The after leg fires EXACTLY once per call.
    let afters = RefCell::new(0usize);
    on_swipe_animation_end(|_: f64| {}, || *afters.borrow_mut() += 1);
    assert_eq!(*afters.borrow(), 1);
}

#[test]
fn unit_no_guard_unconditional() {
    // Contrast swipeReset: NO guard — the hook fires on EVERY call
    // (3 consecutive calls — 3 fires).
    let sets = RefCell::new(0usize);
    let afters = RefCell::new(0usize);
    for _ in 0..3 {
        on_swipe_animation_end(
            |_: f64| *sets.borrow_mut() += 1,
            || *afters.borrow_mut() += 1,
        );
    }
    assert_eq!(*sets.borrow(), 3);
    assert_eq!(*afters.borrow(), 3);
}

#[test]
fn unit_leg_count_two() {
    // Exactly TWO legs per call (the pair is complete).
    let order = RefCell::new(Vec::<String>::new());
    on_swipe_animation_end(
        |_: f64| order.borrow_mut().push("set".to_string()),
        || order.borrow_mut().push("after".to_string()),
    );
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn unit_no_state_dependency() {
    // The hook needs NO state — two calls behave the same.
    let n = RefCell::new(0usize);
    on_swipe_animation_end(|_: f64| {}, || *n.borrow_mut() += 1);
    on_swipe_animation_end(|_: f64| {}, || *n.borrow_mut() += 1);
    assert_eq!(*n.borrow(), 2);
}

#[test]
fn unit_purity_x1000() {
    // OE2: the hook is PURE — 1000 identical runs.
    for _ in 0..1000 {
        let n = RefCell::new(0usize);
        on_swipe_animation_end(|_: f64| {}, || *n.borrow_mut() += 1);
        assert_eq!(*n.borrow(), 1);
    }
}
