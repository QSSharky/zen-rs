// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B238 (2026-12-27): backs queue Q1331 getInstance --
// original src/zen/library/ZenLibrary.mjs:52 (the static method
// `static getInstance()`). Ground truth: probe b238_probe.js
// 27/27 (pins P1.1-P1.6). Complexity 4 <= 20 -- the floor-7 test
// set (the GOAL section 3 rule); the pins fold 1:1 plus t7
// (purity). The ??= NULLISH semantics is the key pin: Some(0) is
// NOT nullish -> the leg is SKIPPED (no truthiness divergence
// here -- ??= checks null/undefined, NOT falsy). State:
// Rc<RefCell> leg logs (bind-first for EVERY closure capture --
// the E0597 lesson, b235/b236/b237).
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::get_instance;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P1.1: Some instance -> the leg is SKIPPED, the value rides.
#[test]
fn t1_some_keeps_value() {
    let log = state();
    let out = get_instance(Some(7), {
        let l = log.clone();
        move |_s: &str| {
            l.borrow_mut().push("query".to_string());
            Some(42)
        }
    });
    assert_eq!(out, Some(7), "t1 keeps");
    assert!(log.borrow().is_empty(), "t1 leg silent");
}

// P1.2: null instance -> the leg runs, the answer rides.
#[test]
fn t2_null_queries() {
    let log = state();
    let out = get_instance(None, {
        let l = log.clone();
        move |_s: &str| {
            l.borrow_mut().push("query".to_string());
            Some(42)
        }
    });
    assert_eq!(out, Some(42), "t2 answer");
    assert_eq!(log.borrow().len(), 1, "t2 leg once");
}

// P1.3: null answer stays null (the field keeps null).
#[test]
fn t3_null_answer() {
    let out = get_instance(None, |_| None);
    assert_eq!(out, None, "t3 null");
}

// P1.4: the absence is NOT cached -- the next call re-queries
// (the ??= re-evaluates the right side while nullish).
#[test]
fn t4_not_cached() {
    let log = state();
    let _a = get_instance(None, {
        let l = log.clone();
        move |_s: &str| {
            l.borrow_mut().push("query".to_string());
            None
        }
    });
    let _b = get_instance(None, {
        let l = log.clone();
        move |_s: &str| {
            l.borrow_mut().push("query".to_string());
            None
        }
    });
    assert_eq!(log.borrow().len(), 2, "t4 re-query x2");
}

// P1.5: Some(0) is NOT nullish -- the leg is SKIPPED, 0 rides.
#[test]
fn t5_zero_not_nullish() {
    let log = state();
    let out = get_instance(Some(0), {
        let l = log.clone();
        move |_s: &str| {
            l.borrow_mut().push("query".to_string());
            Some(42)
        }
    });
    assert_eq!(out, Some(0), "t5 zero rides");
    assert!(log.borrow().is_empty(), "t5 leg silent");
}

// P1.6: the selector literal is VERBATIM "zen-library" (:53).
#[test]
fn t6_verbatim_literal() {
    let log = state();
    let _out = get_instance(None, {
        let l = log.clone();
        move |s: &str| {
            l.borrow_mut().push(s.to_string());
            None
        }
    });
    let snap = log.borrow();
    assert_eq!(*snap, vec!["zen-library".to_string()], "t6 verbatim");
}

// P1.7: purity -- the same input gives the same result; a null
// instance re-queries every time (no hidden cache).
#[test]
fn t7_purity() {
    assert_eq!(get_instance(Some(3), |_| Some(9)), Some(3), "t7 some");
    assert_eq!(get_instance(None, |_| Some(9)), Some(9), "t7 null");
}
