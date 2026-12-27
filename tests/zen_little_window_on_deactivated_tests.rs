// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B242 (2026-12-27): backs queue Q1803 onDeactivated --
// original src/zen/little-window/ZenLittleWindowChrome.mjs:451 (the
// private method `#onDeactivated()`). Ground truth: probe
// b242_probe.js 7/7 (this file backs pins P1.1-P1.7). Complexity
// 7 <= 20 -- the floor-7 test set (the GOAL section 3 rule): the
// pins fold 1:1 (gate fires + write-before-clear order, the
// unconditional write on absent active, the same-window no-clear,
// the verbatim false literal, the gate matrix x4, exactly-once +
// purity, no-carrier + independence). State: Rc<RefCell> leg logs
// (bind-first for EVERY closure capture -- the E0597 lesson,
// b235-b241).
#![forbid(unsafe_code)]
use rewritten_rust::zen::little_window::on_deactivated;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

/// Runs the port with logging seams; the legs push into `log`.
fn run_port(active_present: bool, active_is_window: bool, log: &Log) {
    // Bind-first for EVERY closure capture (the E0597 lesson,
    // b235-b241): each closure gets its OWN clone.
    let log_set = Rc::clone(log);
    let log_clear = Rc::clone(log);
    on_deactivated(
        active_present,
        active_is_window,
        {
            let l = log_set;
            move |value| l.borrow_mut().push(format!("set_active:{}", value))
        },
        {
            let l = log_clear;
            move || l.borrow_mut().push("clear".to_string())
        },
    );
}

fn count_prefix(log: &Log, prefix: &str) -> usize {
    log.borrow()
        .iter()
        .filter(|x| x.starts_with(prefix))
        .count()
}

#[test]
fn t1_gate_fires_write_before_clear() {
    // P1.1: active truthy + different window -> write (false) FIRST,
    // then clear; the log equals the oracle log exactly (order).
    let log = state();
    run_port(true, false, &log);
    assert_eq!(
        *log.borrow(),
        vec!["set_active:false".to_string(), "clear".to_string()]
    );
}

#[test]
fn t2_absent_active_unconditional_write() {
    // P1.2: nullish active (host-extracts false) -- the write STILL
    // happens (the :452 member-write is unconditional, BEFORE the
    // gate), the clear does NOT.
    let log = state();
    run_port(false, false, &log);
    assert_eq!(*log.borrow(), vec!["set_active:false".to_string()]);
}

#[test]
fn t3_same_window_write_no_clear() {
    // P1.3: active == window (host-extracts true; the port inverts)
    // -- the write happens, the clear does NOT (the != leg fails).
    let log = state();
    run_port(true, true, &log);
    assert_eq!(*log.borrow(), vec!["set_active:false".to_string()]);
}

#[test]
fn t4_verbatim_false_literal_all_combos() {
    // P1.4: the set_active VALUE is verbatim false in EVERY
    // combination (the :452 literal; never true).
    for (present, is_window) in [(true, false), (true, true), (false, false), (false, true)] {
        let log = state();
        run_port(present, is_window, &log);
        let entries = log.borrow().clone();
        assert_eq!(
            entries.first().map(String::as_str),
            Some("set_active:false"),
            "combo ({}, {}): the first leg is the verbatim false write",
            present,
            is_window
        );
        assert_eq!(
            count_prefix(&log, "set_active:"),
            1,
            "combo ({}, {}): exactly one set_active",
            present,
            is_window
        );
        // Any remainder is the clear leg and NOTHING else.
        for e in &entries[1..] {
            assert_eq!(e, "clear");
        }
    }
}

#[test]
fn t5_gate_matrix_clear_counts() {
    // P1.5: the clear fires ONLY for (present, !is_window):
    // (T,F)->1, (T,T)->0, (F,F)->0, (F,T)->0. The (F,F) combo is a
    // PORT-DOMAIN combination only (the JS domain excludes a
    // nullish active that == window; recorded -- the port accepts
    // unconstrained host-extracted bools; the gate result
    // coincides with the JS falsy-active result anyway).
    let cases = [
        ((true, false), 1usize),
        ((true, true), 0),
        ((false, false), 0),
        ((false, true), 0),
    ];
    for ((present, is_window), expected) in cases {
        let log = state();
        run_port(present, is_window, &log);
        assert_eq!(
            count_prefix(&log, "clear"),
            expected,
            "combo ({}, {})",
            present,
            is_window
        );
    }
}

#[test]
fn t6_exactly_once_and_purity() {
    // P1.6: per call each seam fires at most ONCE; two independent
    // calls on the SAME log double the counts (no hidden state
    // inside the port).
    let log = state();
    run_port(true, false, &log);
    run_port(true, false, &log);
    assert_eq!(count_prefix(&log, "set_active:"), 2);
    assert_eq!(count_prefix(&log, "clear"), 2);
    assert_eq!(log.borrow().len(), 4);
}

#[test]
fn t7_no_carrier_and_independent_state() {
    // P1.7: the port returns () -- no carrier (the JS method
    // returns undefined); separate runs keep independent state.
    let log1 = state();
    let log2 = state();
    run_port(false, true, &log1); // port-domain combo: write only
    run_port(true, false, &log2); // firing combo: write + clear
    assert_eq!(*log1.borrow(), vec!["set_active:false".to_string()]);
    assert_eq!(
        *log2.borrow(),
        vec!["set_active:false".to_string(), "clear".to_string()]
    );
    // Explicit unit binding (the compile-time carrier check).
    let _ret: () = on_deactivated(true, false, |_| {}, || {});
}
