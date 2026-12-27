// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B245 (2026-12-27): backs queue Q2598 spaceSwitchDuration --
// original src/zen/spaces/ZenSpaceCreation.mjs:99 (the private
// getter `get #spaceSwitchDuration()`). Ground truth: probe
// b245_probe.js 7/7 (this file backs pins P1.1-P1.7).
// Complexity 6 <= 20 -- the floor-7 test set (the GOAL section 3
// rule); the pins fold 1:1 (300 -> 0.3 seconds, the zero pass-
// through, the verbatim literal + arity-1 seam, the float-division
// witness, purity, linearity, stability + negative-unclamped).
// NOTE (t3): the ARITY-1 witness is STATIC in Rust -- the closure
// signature `impl FnOnce(&str) -> i32` accepts ONLY the one-arg
// call (the 2-arg migration_version shape would not compile); the
// log carries the name + the exactly-once count.
// State: Rc<RefCell> seam log (bind-first per capture -- ONE closure,
// the E0597 lesson b235-b244).
#![forbid(unsafe_code)]
use rewritten_rust::zen::spaces::space_switch_duration;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

/// Runs the port with a logging int-pref seam; returns (result, log).
fn run_port(pref_value: i32, log: &Log) -> f64 {
    // Bind-first for the closure capture (the E0597 lesson,
    // b235-b244): the seam gets its OWN clone.
    let log_pref = Rc::clone(log);
    space_switch_duration(move |name| {
        log_pref.borrow_mut().push(name.to_string());
        pref_value
    })
}

#[test]
fn t1_pref_300_seconds() {
    // P1.1: pref 300 -> 0.3 seconds (the float division witness).
    let log = state();
    let ret = run_port(300, &log);
    assert_eq!(ret, 0.3);
}

#[test]
fn t2_pref_zero_passes() {
    // P1.2: pref 0 -> 0.0 (zero passes through as-is; no special
    // case in the JS).
    let log = state();
    let ret = run_port(0, &log);
    assert_eq!(ret, 0.0);
}

#[test]
fn t3_verbatim_literal_exactly_once() {
    // P1.3: the seam receives EXACTLY ("zen.workspaces.switch-
    // animation-duration") -- the :101 literal VERBATIM -- exactly
    // once. The ARITY-1 witness is static (the closure signature
    // allows only the one-arg call).
    let log = state();
    run_port(300, &log);
    assert_eq!(
        *log.borrow(),
        vec!["zen.workspaces.switch-animation-duration".to_string()]
    );
}

#[test]
fn t4_float_division_witness() {
    // P1.4: FLOAT division semantics: pref 1 -> 0.001 (NOT integer
    // division 0 -- the JS `/` yields a number; recorded quirk).
    let log = state();
    let ret = run_port(1, &log);
    assert_eq!(ret, 0.001);
}

#[test]
fn t5_exactly_once_and_purity() {
    // P1.5: per call the seam fires ONCE; two independent calls on
    // the SAME log double the count (no hidden state inside the port).
    let log = state();
    run_port(300, &log);
    run_port(500, &log);
    assert_eq!(log.borrow().len(), 2);
    for entry in log.borrow().iter() {
        assert_eq!(entry, "zen.workspaces.switch-animation-duration");
    }
}

#[test]
fn t6_linearity_exact_division() {
    // P1.6: linearity (exact-division witnesses): f(1000) == 1.0
    // and f(2500) == 2.5 -- the division is a plain scaling.
    let log_a = state();
    let log_b = state();
    assert_eq!(run_port(1000, &log_a), 1.0);
    assert_eq!(run_port(2500, &log_b), 2.5);
}

#[test]
fn t7_stability_and_negative_unclamped() {
    // P1.7: repeated calls with the SAME pref give the IDENTICAL
    // result; a NEGATIVE pref passes through UNCLAMPED (no
    // clamping in the JS -- recorded quirk).
    let log1 = state();
    let log2 = state();
    let r1 = run_port(300, &log1);
    let r2 = run_port(300, &log2);
    assert_eq!(r1, r2);
    assert_eq!(r1, 0.3);
    let log_neg = state();
    assert_eq!(run_port(-500, &log_neg), -0.5);
}
