// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B244 (2026-12-27): backs queue Q1587 tabLabel --
// original src/zen/library/sections/ZenLibraryHistorySection.mjs:119
// (the static getter `tabLabel`). Ground truth: probe b244_probe.js
// 7/7 (this file backs pins P1.1-P1.7). Complexity 5 <= 20 -- the
// floor-7 test set (the GOAL section 3 rule); the pins fold 1:1
// (pref true -> archive, pref false -> section label, the verbatim
// literals + exactly-once seam, the default false witness, purity,
// totality + distinctness, stability).
// State: Rc<RefCell> seam log (bind-first per capture -- ONE closure,
// the E0597 lesson b235-b243).
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::sections::tab_label;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<(String, bool)>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

/// Runs the port with a logging bool-pref seam; returns (result, log).
fn run_port(pref_value: bool, log: &Log) -> &'static str {
    // Bind-first for the closure capture (the E0597 lesson,
    // b235-b243): the seam gets its OWN clone.
    let log_pref = Rc::clone(log);
    tab_label(move |name, default| {
        log_pref.borrow_mut().push((name.to_string(), default));
        pref_value
    })
}

#[test]
fn t1_pref_true_archive_label() {
    // P1.1: pref TRUE -- the archive branch (:121).
    let log = state();
    let ret = run_port(true, &log);
    assert_eq!(ret, "library-archive-section-title");
}

#[test]
fn t2_pref_false_section_label() {
    // P1.2: pref FALSE -- the default branch (:122 -- this.label).
    let log = state();
    let ret = run_port(false, &log);
    assert_eq!(ret, "library-history-section-title");
}

#[test]
fn t3_verbatim_literals_exactly_once() {
    // P1.3: the seam receives EXACTLY ("zen.library.history.closed-tabs",
    // false) -- the :48/:120 literals VERBATIM -- exactly once.
    let log = state();
    run_port(true, &log);
    assert_eq!(
        *log.borrow(),
        vec![("zen.library.history.closed-tabs".to_string(), false)]
    );
}

#[test]
fn t4_default_false_not_true() {
    // P1.4: the DEFAULT is false (NOT true -- the conflicts_enabled
    // precedent reads default true; the JS :120 reads false).
    let log = state();
    run_port(false, &log);
    let entries = log.borrow();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].1, false);
}

#[test]
fn t5_exactly_once_and_purity() {
    // P1.5: per call the seam fires ONCE; two independent calls on
    // the SAME log double the count (no hidden state inside the port).
    let log = state();
    run_port(true, &log);
    run_port(false, &log);
    assert_eq!(log.borrow().len(), 2);
    for entry in log.borrow().iter() {
        assert_eq!(entry.0, "zen.library.history.closed-tabs");
    }
}

#[test]
fn t6_totality_distinct_literals() {
    // P1.6: both branches yield NON-EMPTY and DISTINCT literals (the
    // ternary covers the whole bool domain; the two answers never
    // coincide).
    let log_a = state();
    let log_b = state();
    let a = run_port(true, &log_a);
    let b = run_port(false, &log_b);
    assert!(!a.is_empty() && !b.is_empty());
    assert_ne!(a, b);
}

#[test]
fn t7_stability_identical_literal() {
    // P1.7: repeated calls with the SAME pref value give the
    // IDENTICAL literal (string equality); the literals are stable
    // across calls (no per-call state).
    let log1 = state();
    let log2 = state();
    let r1 = run_port(true, &log1);
    let r2 = run_port(true, &log2);
    assert_eq!(r1, r2);
    assert_eq!(r1, "library-archive-section-title");
    let log3 = state();
    let log4 = state();
    let f1 = run_port(false, &log3);
    let f2 = run_port(false, &log4);
    assert_eq!(f1, f2);
    assert_eq!(f1, "library-history-section-title");
}
