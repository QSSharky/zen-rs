// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `endSwipe()` —
// `src/zen/spaces/ZenSpaceAddSwipe.mjs:130-133`
// (Q2573): the swipe-end hook (the swipe-add family). Pins from
// probe b322_probe.js (57/57 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::spaces::add_swipe::end_swipe;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_order_set_then_open() {
    // ES1: set(0) THEN open (the leg order).
    let order = RefCell::new(Vec::<String>::new());
    end_swipe(
        |v: f64| order.borrow_mut().push(format!("set:{v}")),
        || order.borrow_mut().push("open".to_string()),
    );
    assert_eq!(order.borrow().as_slice(), ["set:0", "open"]);
}

#[test]
fn unit_set_value_plus_zero() {
    // ES2 chain: the setter receives EXACTLY +0.
    let seen = RefCell::new(Vec::<f64>::new());
    end_swipe(|v: f64| seen.borrow_mut().push(v), || {});
    let vals = seen.borrow();
    assert_eq!(vals.len(), 1);
    assert_eq!(vals[0], 0.0);
    assert!(!vals[0].is_sign_negative());
}

#[test]
fn unit_open_once() {
    // The manager leg fires EXACTLY once per call.
    let opens = RefCell::new(0usize);
    end_swipe(|_: f64| {}, || *opens.borrow_mut() += 1);
    assert_eq!(*opens.borrow(), 1);
}

#[test]
fn unit_both_legs_every_call() {
    // Both legs fire on EVERY call (no guard — unlike swipeReset).
    let sets = RefCell::new(0usize);
    let opens = RefCell::new(0usize);
    for _ in 0..3 {
        end_swipe(
            |_: f64| *sets.borrow_mut() += 1,
            || *opens.borrow_mut() += 1,
        );
    }
    assert_eq!(*sets.borrow(), 3);
    assert_eq!(*opens.borrow(), 3);
}

#[test]
fn unit_no_state_dependency() {
    // The hook needs NO state — two consecutive calls behave the
    // same (contrast startSwipe/afterSwipeAction).
    let n = RefCell::new(0usize);
    end_swipe(|_: f64| {}, || *n.borrow_mut() += 1);
    end_swipe(|_: f64| {}, || *n.borrow_mut() += 1);
    assert_eq!(*n.borrow(), 2);
}

#[test]
fn unit_leg_count_two() {
    // Exactly TWO legs per call (the pair is complete).
    let order = RefCell::new(Vec::<String>::new());
    end_swipe(
        |_: f64| order.borrow_mut().push("set".to_string()),
        || order.borrow_mut().push("open".to_string()),
    );
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn unit_purity_x1000() {
    // ES2: the hook is PURE — 1000 identical runs.
    for _ in 0..1000 {
        let n = RefCell::new(0usize);
        end_swipe(|_: f64| {}, || *n.borrow_mut() += 1);
        assert_eq!(*n.borrow(), 1);
    }
}
