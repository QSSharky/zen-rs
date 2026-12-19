// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `startSwipe()` —
// `src/zen/spaces/ZenSpaceAddSwipe.mjs:122-128`
// (Q2572): the swipe-start hook (the swipe-add family). Pins from
// probe b322_probe.js (57/57 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::spaces::add_swipe::start_swipe;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_four_legs_order() {
    // SS1: add, set(0), state, hide — the leg ORDER.
    let order = RefCell::new(Vec::<String>::new());
    let mut ongoing = false;
    start_swipe(
        || order.borrow_mut().push("add".to_string()),
        |v: f64| order.borrow_mut().push(format!("set:{v}")),
        &mut ongoing,
        || order.borrow_mut().push("hide".to_string()),
    );
    assert_eq!(order.borrow().as_slice(), ["add", "set:0", "hide"]);
}

#[test]
fn unit_state_true_after() {
    // SS1b: the ongoing state is TRUE after the call.
    let mut ongoing = false;
    start_swipe(|| {}, |_: f64| {}, &mut ongoing, || {});
    assert!(ongoing);
}

#[test]
fn unit_set_value_plus_zero() {
    // SS3 chain: the setter receives EXACTLY +0.
    let seen = RefCell::new(Vec::<f64>::new());
    let mut ongoing = false;
    start_swipe(
        || {},
        |v: f64| seen.borrow_mut().push(v),
        &mut ongoing,
        || {},
    );
    let vals = seen.borrow();
    assert_eq!(vals.len(), 1);
    assert_eq!(vals[0], 0.0);
    assert!(!vals[0].is_sign_negative());
}

#[test]
fn unit_repeat_refires_all_legs() {
    // SS2: a second call fires ALL legs again (no port-side dedup).
    let sets = RefCell::new(0usize);
    let mut ongoing = false;
    for _ in 0..2 {
        start_swipe(|| {}, |_: f64| *sets.borrow_mut() += 1, &mut ongoing, || {});
    }
    assert_eq!(*sets.borrow(), 2);
}

#[test]
fn unit_each_leg_once_per_call() {
    // Each DOM leg fires EXACTLY once per call.
    let adds = RefCell::new(0usize);
    let hides = RefCell::new(0usize);
    let mut ongoing = false;
    start_swipe(
        || *adds.borrow_mut() += 1,
        |_: f64| {},
        &mut ongoing,
        || *hides.borrow_mut() += 1,
    );
    assert_eq!(*adds.borrow(), 1);
    assert_eq!(*hides.borrow(), 1);
}

#[test]
fn unit_state_pre_false_post_true() {
    // The state transitions false -> true (the write lands).
    let mut ongoing = false;
    assert!(!ongoing);
    start_swipe(|| {}, |_: f64| {}, &mut ongoing, || {});
    assert!(ongoing);
}

#[test]
fn unit_purity_x1000() {
    // SS3: the hook shape is stable — 1000 calls.
    let mut ongoing = false;
    for _ in 0..1000 {
        start_swipe(|| {}, |_: f64| {}, &mut ongoing, || {});
        assert!(ongoing);
    }
}
