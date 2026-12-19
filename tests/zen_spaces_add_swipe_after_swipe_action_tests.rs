// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#afterSwipeAction()` —
// `src/zen/spaces/ZenSpaceAddSwipe.mjs:202-210`
// (Q2577): the post-swipe cleaner (the swipe-add family). Pins
// from probe b322_probe.js (57/57 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::spaces::add_swipe::after_swipe_action;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_guard_false_silent() {
    // AF1: ongoing=false — the early return; ZERO legs fire.
    let legs = RefCell::new(Vec::<String>::new());
    let mut ongoing = false;
    after_swipe_action(
        &mut ongoing,
        || legs.borrow_mut().push("destroy".to_string()),
        || legs.borrow_mut().push("restore".to_string()),
    );
    assert!(legs.borrow().is_empty());
}

#[test]
fn unit_order_write_before_legs() {
    // AF2: ongoing=true — the legs fire in order (destroy THEN
    // restore) and the state write lands (false after — the
    // zen_sessionstore_init_tests observation pattern: the legs
    // capture their OWN RefCell; the &mut state is observed AFTER
    // the call — a live read from inside a leg would conflict with
    // the &mut borrow).
    let order = RefCell::new(Vec::<String>::new());
    let mut ongoing = true;
    after_swipe_action(
        &mut ongoing,
        || order.borrow_mut().push("destroy".to_string()),
        || order.borrow_mut().push("restore".to_string()),
    );
    assert_eq!(order.borrow().as_slice(), ["destroy", "restore"]);
    assert!(!ongoing);
}

#[test]
fn unit_state_false_after() {
    // AF3: the state is FALSE after the call.
    let mut ongoing = true;
    after_swipe_action(&mut ongoing, || {}, || {});
    assert!(!ongoing);
}

#[test]
fn unit_refire_when_rearmed() {
    // AF4 chain: a second call with the state re-true fires again
    // (the port does not persist).
    let n = RefCell::new(0usize);
    let mut ongoing = true;
    after_swipe_action(&mut ongoing, || *n.borrow_mut() += 1, || {});
    assert_eq!(*n.borrow(), 1);
    ongoing = true;
    after_swipe_action(&mut ongoing, || *n.borrow_mut() += 1, || {});
    assert_eq!(*n.borrow(), 2);
}

#[test]
fn unit_guard_zero_legs_strict() {
    // The guard path fires EXACTLY zero legs (strict count).
    let mut ongoing = false;
    let fired = RefCell::new(0usize);
    after_swipe_action(
        &mut ongoing,
        || *fired.borrow_mut() += 1,
        || *fired.borrow_mut() += 1,
    );
    assert_eq!(*fired.borrow(), 0);
}

#[test]
fn unit_state_pre_post() {
    // The state transitions true -> false (the write visible).
    let mut ongoing = true;
    assert!(ongoing);
    after_swipe_action(&mut ongoing, || {}, || {});
    assert!(!ongoing);
}

#[test]
fn unit_purity_x1000() {
    // AF4: the hook shape is stable — 1000 re-armed runs.
    for _ in 0..1000 {
        let mut ongoing = true;
        let mut n = 0usize;
        after_swipe_action(&mut ongoing, || n += 1, || {});
        assert_eq!(n, 1);
        assert!(!ongoing);
    }
}
