// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B240 (2026-12-27): backs queue Q1824 setContainer -- original
// src/zen/little-window/ZenLittleWindowChrome.mjs:852 (the private
// method `#setContainer(aEvent)`). Ground truth: probe b240_probe.js
// 37/37 (pins P5.1-P5.7). Complexity 20 <= 20 (the floor-7
// boundary) -- the floor-7 test set (the GOAL section 3 rule); the
// pins fold 1:1 (NaN guard x2, PREFIX parse quirk, equal-id skip,
// mismatch full order, verbatim literal, purity + guard matrix).
// State: Rc<RefCell> leg logs via the run_set harness (bind-first
// for EVERY closure capture -- the E0597 lesson, b235-b239).
#![forbid(unsafe_code)]
use rewritten_rust::zen::little_window::set_container;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// The 8-seam harness -- every leg logs into the shared Vec (the
// attribute-get leg does NOT log; t6 pins the literal directly).
fn run_set(attribute: Option<&'static str>, tab_ucid: f64, log: &Log) {
    let field_set = log.clone();
    let apply_log = log.clone();
    let tabs = log.clone();
    let reopen = log.clone();
    let remove = log.clone();
    let pill = log.clone();
    set_container(
        move |_a: &'static str| attribute.map(|s| s.to_string()),
        tab_ucid,
        move |v: f64| {
            field_set.borrow_mut().push(format!("set-field:{v}"));
        },
        move || {
            apply_log.borrow_mut().push("apply".to_string());
        },
        move |b: bool| {
            tabs.borrow_mut().push(format!("tabs:{b}"));
        },
        move || {
            reopen.borrow_mut().push("reopen".to_string());
        },
        move |a: bool| {
            remove.borrow_mut().push(format!("remove:{a}"));
        },
        move || {
            pill.borrow_mut().push("pill".to_string());
        },
    );
}

// P5.1: the null attribute -> the NaN guard ALL silent.
#[test]
fn t1_null_attribute_nan_guard_silent() {
    let log = state();
    run_set(None, 0.0, &log);
    assert!(log.borrow().is_empty(), "t1 silent");
}

// P5.2: the digitless attribute -> the NaN guard ALL silent.
#[test]
fn t2_digitless_attribute_nan_guard_silent() {
    let log = state();
    run_set(Some("abc"), 0.0, &log);
    assert!(log.borrow().is_empty(), "t2 silent");
}

// P5.3: the PREFIX parse quirk -- "12abc" -> 12 (the B178
// parse_int_10 semantics, recorded NOT fixed).
#[test]
fn t3_prefix_parse_quirk() {
    let log = state();
    run_set(Some("12abc"), 12.0, &log);
    let l = log.borrow();
    assert!(l.iter().any(|c| c == "set-field:12"), "t3 prefix parse 12");
}

// P5.4: equal ids -> the tab block SKIPPED; order set -> apply ->
// pill.
#[test]
fn t4_equal_ids_skip_tab_block() {
    let log = state();
    run_set(Some("12"), 12.0, &log);
    let l = log.borrow();
    assert_eq!(l.len(), 3, "t4 three legs");
    assert_eq!(l[0], "set-field:12", "t4 field first");
    assert_eq!(l[1], "apply", "t4 apply second");
    assert_eq!(l[2], "pill", "t4 pill third");
}

// P5.5: mismatch -> the FULL order set -> apply -> tabs(true) ->
// reopen -> tabs(false) -> remove(false) -> pill.
#[test]
fn t5_mismatch_full_order() {
    let log = state();
    run_set(Some("12"), 3.0, &log);
    let l = log.borrow();
    assert_eq!(l.len(), 7, "t5 seven legs");
    assert_eq!(l[0], "set-field:12", "t5 field");
    assert_eq!(l[1], "apply", "t5 apply");
    assert_eq!(l[2], "tabs:true", "t5 contextTabs singleton");
    assert_eq!(l[3], "reopen", "t5 reopen");
    assert_eq!(l[4], "tabs:false", "t5 contextTabs null");
    assert_eq!(l[5], "remove:false", "t5 removeTab animate false");
    assert_eq!(l[6], "pill", "t5 pill last");
}

// P5.6: the attribute id VERBATIM "data-usercontextid".
#[test]
fn t6_attribute_id_verbatim() {
    let log = state();
    let a = log.clone();
    set_container(
        move |attr: &'static str| {
            a.borrow_mut().push(attr.to_string());
            Some("5".to_string())
        },
        5.0,
        |_v: f64| {},
        || {},
        |_b: bool| {},
        || {},
        |_a: bool| {},
        || {},
    );
    let l = log.borrow();
    assert_eq!(l.len(), 1, "t6 one get");
    assert_eq!(l[0], "data-usercontextid", "t6 verbatim literal");
}

// P5.7: purity + guard matrix -- two valid runs, the NaN run adds
// nothing.
#[test]
fn t7_purity_and_guard_matrix() {
    let log = state();
    run_set(Some("7"), 7.0, &log);
    run_set(Some("7"), 7.0, &log);
    run_set(Some("x"), 0.0, &log);
    assert_eq!(
        log.borrow().iter().filter(|c| *c == "set-field:7").count(),
        2,
        "t7 two field writes"
    );
    assert_eq!(
        log.borrow().iter().filter(|c| *c == "apply").count(),
        2,
        "t7 two applies"
    );
    assert_eq!(
        log.borrow().iter().filter(|c| *c == "pill").count(),
        2,
        "t7 two pills"
    );
}
