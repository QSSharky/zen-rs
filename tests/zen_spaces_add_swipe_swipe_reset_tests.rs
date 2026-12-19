// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `swipeReset()` —
// `src/zen/spaces/ZenSpaceAddSwipe.mjs:112-117`
// (Q2571): the swipe-reset hook (the swipe-add family). Pins from
// probe b322_probe.js (57/57 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::spaces::add_swipe::swipe_reset;
use std::cell::RefCell;

fn is_neg_zero(f: f64) -> bool {
    f == 0.0 && f.is_sign_negative()
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_guard_zero_silent() {
    // SR1: progress=0 — the guard holds; NO leg fires.
    let sets = RefCell::new(0usize);
    let afters = RefCell::new(0usize);
    swipe_reset(
        0.0,
        |_: f64| *sets.borrow_mut() += 1,
        || *afters.borrow_mut() += 1,
    );
    assert_eq!(*sets.borrow(), 0);
    assert_eq!(*afters.borrow(), 0);
}

#[test]
fn unit_order_set_then_after() {
    // SR2: a non-zero progress — set(0) THEN after (the order).
    let order = RefCell::new(Vec::<String>::new());
    swipe_reset(
        0.5,
        |v: f64| order.borrow_mut().push(format!("set:{v}")),
        || order.borrow_mut().push("after".to_string()),
    );
    assert_eq!(order.borrow().as_slice(), ["set:0", "after"]);
}

#[test]
fn unit_neg_zero_guard_silent() {
    // SR3: negative zero — `-0 != 0` is false — the guard HOLDS.
    let sets = RefCell::new(0usize);
    swipe_reset(-0.0, |_: f64| *sets.borrow_mut() += 1, || {});
    assert_eq!(*sets.borrow(), 0);
}

#[test]
fn unit_nan_fires() {
    // SR4: NaN — `NaN != 0` is true — the guard OPENS.
    let sets = RefCell::new(0usize);
    swipe_reset(f64::NAN, |_: f64| *sets.borrow_mut() += 1, || {});
    assert_eq!(*sets.borrow(), 1);
}

#[test]
fn unit_set_value_plus_zero() {
    // SR5: the setter receives EXACTLY +0 (Object.is).
    let seen = RefCell::new(Vec::<f64>::new());
    swipe_reset(0.5, |v: f64| seen.borrow_mut().push(v), || {});
    let vals = seen.borrow();
    assert_eq!(vals.len(), 1);
    assert_eq!(vals[0], 0.0);
    assert!(!vals[0].is_sign_negative());
}

#[test]
fn unit_after_once_per_fire() {
    // SR6 chain: the after leg fires EXACTLY once per open guard.
    let afters = RefCell::new(0usize);
    swipe_reset(0.25, |_: f64| {}, || *afters.borrow_mut() += 1);
    assert_eq!(*afters.borrow(), 1);
    swipe_reset(0.0, |_: f64| {}, || *afters.borrow_mut() += 1);
    assert_eq!(*afters.borrow(), 1);
}

#[test]
fn unit_purity_x1000() {
    // SR6: the hook is PURE per input — 1000 alternating runs.
    for i in 0..1000 {
        let sets = RefCell::new(0usize);
        swipe_reset(0.0, |_: f64| *sets.borrow_mut() += 1, || {});
        assert_eq!(*sets.borrow(), 0);
        if i % 2 == 0 {
            swipe_reset(1.0, |_: f64| *sets.borrow_mut() += 1, || {});
            assert_eq!(*sets.borrow(), 1);
        }
    }
}
