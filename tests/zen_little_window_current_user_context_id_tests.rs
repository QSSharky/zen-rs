// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B240 (2026-12-27): backs queue Q1820 currentUserContextId --
// original src/zen/little-window/ZenLittleWindowChrome.mjs:794 (the
// private getter `get #currentUserContextId()`). Ground truth: probe
// b240_probe.js 37/37 (pins P1.1-P1.7). Complexity 7 <= 20 -- the
// floor-7 test set (the GOAL section 3 rule); the pins fold 1:1
// (short-circuit, empty-tab gate, tab answer, ?? default, verbatim
// literal, field domain, purity). State: Rc<RefCell> leg logs
// (bind-first for EVERY closure capture -- the E0597 lesson,
// b235-b239).
#![forbid(unsafe_code)]
use rewritten_rust::zen::little_window::current_user_context_id;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P1.1: tab absent -> the field answer; the attribute seam NEVER
// runs (the || SHORT-CIRCUIT).
#[test]
fn t1_tab_absent_short_circuit() {
    let log = state();
    let q = log.clone();
    let r = current_user_context_id(
        4.0,
        false,
        move |_a: &'static str| {
            q.borrow_mut().push("attr".to_string());
            true
        },
        Some(7.0),
    );
    assert_eq!(r, 4.0, "t1 field answer");
    assert!(log.borrow().is_empty(), "t1 attribute NEVER queried");
}

// P1.2: tab present + the empty-tab attribute -> the field answer
// wins; the attribute seam ran exactly once.
#[test]
fn t2_empty_tab_gate_returns_field() {
    let log = state();
    let q = log.clone();
    let r = current_user_context_id(
        4.0,
        true,
        move |_a: &'static str| {
            q.borrow_mut().push("attr".to_string());
            true
        },
        Some(7.0),
    );
    assert_eq!(r, 4.0, "t2 field answer");
    assert_eq!(log.borrow().len(), 1, "t2 one query");
}

// P1.3: plain tab with a ucid -> the tab answer.
#[test]
fn t3_plain_tab_returns_tab_ucid() {
    let log = state();
    let q = log.clone();
    let r = current_user_context_id(
        4.0,
        true,
        move |_a: &'static str| {
            q.borrow_mut().push("attr".to_string());
            false
        },
        Some(7.0),
    );
    assert_eq!(r, 7.0, "t3 tab answer");
}

// P1.4: null/undefined tab ucid -> the ?? 0 default.
#[test]
fn t4_null_tab_ucid_defaults_to_zero() {
    let r = current_user_context_id(4.0, true, |_a: &'static str| false, None);
    assert_eq!(r, 0.0, "t4 ?? default");
}

// P1.5: the attribute id VERBATIM "zen-empty-tab".
#[test]
fn t5_attribute_id_verbatim() {
    let log = state();
    let q = log.clone();
    let r = current_user_context_id(
        4.0,
        true,
        move |a: &'static str| {
            q.borrow_mut().push(a.to_string());
            false
        },
        Some(7.0),
    );
    assert_eq!(r, 7.0, "t5 fall-through answer");
    let l = log.borrow();
    assert_eq!(l.len(), 1, "t5 one query");
    assert_eq!(l[0], "zen-empty-tab", "t5 verbatim literal");
}

// P1.6: the field domain -- a negative fractional value passes
// through untouched (the B185/Q1794 number-domain note).
#[test]
fn t6_field_domain_fractional_passthrough() {
    let r = current_user_context_id(-2.5, false, |_a: &'static str| true, None);
    assert_eq!(r, -2.5, "t6 domain passthrough");
}

// P1.7: purity -- two runs query twice (no caching).
#[test]
fn t7_purity_two_runs_two_queries() {
    let log = state();
    let q = log.clone();
    let seam = move |_a: &'static str| {
        q.borrow_mut().push("attr".to_string());
        false
    };
    let r1 = current_user_context_id(4.0, true, seam, None);
    // The seam is FnOnce -- the second run needs a fresh one.
    let q2 = log.clone();
    let seam2 = move |_a: &'static str| {
        q2.borrow_mut().push("attr".to_string());
        false
    };
    let r2 = current_user_context_id(4.0, true, seam2, Some(2.0));
    assert_eq!(r1, 0.0, "t7 first run");
    assert_eq!(r2, 2.0, "t7 second run");
    assert_eq!(log.borrow().len(), 2, "t7 two queries");
}
