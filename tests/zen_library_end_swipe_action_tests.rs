// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B238 (2026-12-27): backs queue Q1373 endSwipeAction --
// original src/zen/library/ZenLibrary.mjs:790 (the private
// `#endSwipeAction()`). Ground truth: probe b238_probe.js
// 27/27 (pins P2.1-P2.8). Complexity 14 <= 20 -- the floor-7 test
// set (the GOAL section 3 rule); the pins fold 1:1 with t5/t6
// (the spring-present / cleanup-runs split) and t7 (the carrier +
// the Some(0) port-side divergence). The && SHORT-CIRCUIT is the
// key pin: slightly-open true -> the cleanup NEVER runs. State:
// Rc<RefCell> leg logs (bind-first for EVERY closure capture --
// the E0597 lesson, b235/b236/b237).
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::end_swipe_action;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P2.1+P2.6: full case (slightly CLOSED + spring ABSENT) -- the
// legs fire in source order: style -> remove -> cleanup; the
// carrier (false, None).
#[test]
fn t1_full_sequence() {
    let log = state();
    let out = end_swipe_action(
        7,
        || false,
        None,
        {
            let l = log.clone();
            move |h: u64, p: &str, v: &str| {
                l.borrow_mut().push(format!("style({},{},{})", h, p, v));
            }
        },
        {
            let l = log.clone();
            move |h: u64, a: &'static str| {
                l.borrow_mut().push(format!("remove({},{})", h, a));
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("cleanup".to_string());
            }
        },
    );
    assert_eq!(out, (false, None), "t1 carrier");
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec![
            "style(7,pointerEvents,)".to_string(),
            "remove(7,transitioning)".to_string(),
            "cleanup".to_string(),
        ],
        "t1 order"
    );
}

// P2.2: the literals VERBATIM -- "pointerEvents" + "" +
// "transitioning".
#[test]
fn t2_verbatim_literals() {
    let log = state();
    let _out = end_swipe_action(
        1,
        || true,
        None,
        {
            let l = log.clone();
            move |_h: u64, p: &str, v: &str| {
                l.borrow_mut().push(format!("[{},{}]", p, v));
            }
        },
        {
            let l = log.clone();
            move |_h: u64, a: &'static str| {
                l.borrow_mut().push(a.to_string());
            }
        },
        || {},
    );
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec!["[pointerEvents,]".to_string(), "transitioning".to_string()],
        "t2 literals"
    );
}

// P2.3: the instance handle rides both DOM legs.
#[test]
fn t3_handle_rides() {
    let log = state();
    let _out = end_swipe_action(
        42,
        || true,
        None,
        {
            let l = log.clone();
            move |h: u64, _p: &str, _v: &str| {
                l.borrow_mut().push(format!("style-h{}", h));
            }
        },
        {
            let l = log.clone();
            move |h: u64, _a: &'static str| {
                l.borrow_mut().push(format!("remove-h{}", h));
            }
        },
        || {},
    );
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec!["style-h42".to_string(), "remove-h42".to_string()],
        "t3 handle"
    );
}

// P2.4: slightly-open TRUE -> the cleanup NEVER runs (the &&
// left short-circuit); the getter and the DOM legs still fire.
#[test]
fn t4_short_circuit() {
    let log = state();
    let _out = end_swipe_action(
        7,
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("getter".to_string());
                true
            }
        },
        None,
        {
            let l = log.clone();
            move |_h: u64, _p: &str, _v: &str| {
                l.borrow_mut().push("style".to_string());
            }
        },
        {
            let l = log.clone();
            move |_h: u64, _a: &'static str| {
                l.borrow_mut().push("remove".to_string());
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("cleanup".to_string());
            }
        },
    );
    let snap = log.borrow();
    assert!(!snap.iter().any(|s| s == "cleanup"), "t4 cleanup silent");
    assert!(snap.iter().any(|s| s == "getter"), "t4 getter ran");
    assert!(snap.iter().any(|s| s == "style"), "t4 style ran");
}

// P2.5: spring PRESENT -> the cleanup is skipped (the guard
// false -- the right operand).
#[test]
fn t5_spring_present_skips_cleanup() {
    let log = state();
    let _out = end_swipe_action(
        7,
        || false,
        Some(3),
        |_h: u64, _p: &str, _v: &str| {},
        |_h: u64, _a: &'static str| {},
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("cleanup".to_string());
            }
        },
    );
    assert!(log.borrow().is_empty(), "t5 cleanup silent");
}

// P2.6: slightly CLOSED + spring ABSENT -> the cleanup runs once.
#[test]
fn t6_cleanup_runs() {
    let log = state();
    let _out = end_swipe_action(
        7,
        || false,
        None,
        |_h: u64, _p: &str, _v: &str| {},
        |_h: u64, _a: &'static str| {},
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("cleanup".to_string());
            }
        },
    );
    let snap = log.borrow();
    assert_eq!(*snap, vec!["cleanup".to_string()], "t6 cleanup once");
}

// P2.7+P2.8: the carrier (false, None); the port side -- spring
// Some(0) SKIPS the cleanup (the JS truthy !0 divergence
// RECORDED -- the B358 I10 presence class).
#[test]
fn t7_carrier_and_zero_spring() {
    let log = state();
    let out = end_swipe_action(
        7,
        || false,
        None,
        |_h: u64, _p: &str, _v: &str| {},
        |_h: u64, _a: &'static str| {},
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("cleanup".to_string());
            }
        },
    );
    assert_eq!(out, (false, None), "t7 carrier");
    let log2 = state();
    let _out2 = end_swipe_action(
        7,
        || false,
        Some(0),
        |_h: u64, _p: &str, _v: &str| {},
        |_h: u64, _a: &'static str| {},
        {
            let l = log2.clone();
            move || {
                l.borrow_mut().push("cleanup".to_string());
            }
        },
    );
    assert!(log2.borrow().is_empty(), "t7 zero-spring skips (port side)");
}
