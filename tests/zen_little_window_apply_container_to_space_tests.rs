// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B240 (2026-12-27): backs queue Q1823 applyContainerToSpace --
// original src/zen/little-window/ZenLittleWindowChrome.mjs:845 (the
// private method `#applyContainerToSpace()`). Ground truth: probe
// b240_probe.js 37/37 (pins P4.1-P4.7). Complexity 6 <= 20 -- the
// floor-7 test set (the GOAL section 3 rule); the pins fold 1:1
// (guard silent, write with the field value, zero/no-falsy-gate on
// the write, domain fidelity, exactly-once, purity, guard matrix).
// State: Rc<RefCell> leg logs (bind-first for EVERY closure capture
// -- the E0597 lesson, b235-b239).
#![forbid(unsafe_code)]
use rewritten_rust::zen::little_window::apply_container_to_space;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P4.1: the space absent -> ALL silent.
#[test]
fn t1_space_absent_silent() {
    let log = state();
    let s = log.clone();
    apply_container_to_space(false, 4.0, move |v: f64| {
        s.borrow_mut().push(format!("set:{v}"));
    });
    assert!(log.borrow().is_empty(), "t1 silent");
}

// P4.2: the space present -> the write carries the field value.
#[test]
fn t2_space_present_writes_field_value() {
    let log = state();
    let s = log.clone();
    apply_container_to_space(true, 4.0, move |v: f64| {
        s.borrow_mut().push(format!("set:{v}"));
    });
    let l = log.borrow();
    assert_eq!(l.len(), 1, "t2 one write");
    assert_eq!(l[0], "set:4", "t2 field value");
}

// P4.3: zero ucid STILL writes (no falsy gate on the write leg).
#[test]
fn t3_zero_ucid_still_writes() {
    let log = state();
    let s = log.clone();
    apply_container_to_space(true, 0.0, move |v: f64| {
        s.borrow_mut().push(format!("set:{v}"));
    });
    let l = log.borrow();
    assert_eq!(l.len(), 1, "t3 one write");
    assert_eq!(l[0], "set:0", "t3 zero value");
}

// P4.4: the negative fractional domain passes through (the B185
// number-domain note).
#[test]
fn t4_negative_fractional_domain() {
    let log = state();
    let s = log.clone();
    apply_container_to_space(true, -3.5, move |v: f64| {
        s.borrow_mut().push(format!("set:{v}"));
    });
    let l = log.borrow();
    assert_eq!(l[0], "set:-3.5", "t4 domain");
}

// P4.5: exactly once per guard pass.
#[test]
fn t5_exactly_once_per_pass() {
    let log = state();
    let s = log.clone();
    apply_container_to_space(true, 1.0, move |v: f64| {
        s.borrow_mut().push(format!("set:{v}"));
    });
    assert_eq!(log.borrow().len(), 1, "t5 once");
}

// P4.6: purity -- two runs -> two writes.
#[test]
fn t6_purity_two_runs_two_writes() {
    let log = state();
    let s = log.clone();
    let seam = move |v: f64| {
        s.borrow_mut().push(format!("set:{v}"));
    };
    apply_container_to_space(true, 1.0, seam);
    let s2 = log.clone();
    let seam2 = move |v: f64| {
        s2.borrow_mut().push(format!("set:{v}"));
    };
    apply_container_to_space(true, 1.0, seam2);
    assert_eq!(log.borrow().len(), 2, "t6 two writes");
}

// P4.7: guard matrix -- absent silent, present writes.
#[test]
fn t7_guard_matrix() {
    let log = state();
    let s = log.clone();
    apply_container_to_space(false, 1.0, move |v: f64| {
        s.borrow_mut().push(format!("set:{v}"));
    });
    let s2 = log.clone();
    apply_container_to_space(true, 1.0, move |v: f64| {
        s2.borrow_mut().push(format!("set:{v}"));
    });
    let l = log.borrow();
    assert_eq!(l.len(), 1, "t7 only the present run wrote");
    assert_eq!(l[0], "set:1", "t7 the write");
}
