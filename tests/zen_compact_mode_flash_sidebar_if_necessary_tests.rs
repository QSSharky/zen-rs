// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B231 (2026-12-27): backs queue Q0964 flashSidebarIfNecessary —
// original src/zen/compact-mode/ZenCompactMode.mjs:241. Ground truth:
// probe b231_probe.js 14/14 (pins P1.1-P1.8). The commit sibling
// (Q0984 flashSidebar) is covered by zen_compact_mode_flash_sidebar_tests.rs.
// Complexity 15 <= 20 — the floor-7 test set (the GOAL §3 rule);
// the 8 P1 pins fold into 7 tests. Rc/RefCell shared ordered leg log
// (b224-b230 lessons).
use rewritten_rust::zen::compact_mode::flash::flash_sidebar_if_necessary;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn run(log: &Log, a_instant: bool, preference: bool, flash_enabled: bool, animating: bool) {
    let l1 = log.clone();
    let l2 = log.clone();
    flash_sidebar_if_necessary(
        a_instant,
        preference,
        flash_enabled,
        animating,
        move || l1.borrow_mut().push("recalc".to_string()),
        move || l2.borrow_mut().push("flash".to_string()),
    );
}

// P1.1: aInstant=true -> recalc leg ONLY (the second if short-circuits
// on !aInstant — MUTUAL EXCLUSION by the guard).
#[test]
fn t1_instant_exclusive() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    run(&log, true, true, true, false);
    assert_eq!(*log.borrow(), vec!["recalc".to_string()]);
}

// P1.2: aInstant=false + ALL conditions pass -> flash leg ONLY.
#[test]
fn t2_all_pass_flash() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    run(&log, false, true, true, false);
    assert_eq!(*log.borrow(), vec!["flash".to_string()]);
}

// P1.3 + P1.4: the SECOND and THIRD gates — preference=false or
// flashEnabled=false -> COMPLETE silence.
#[test]
fn t3_preference_and_enabled_gates() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    run(&log, false, false, true, false);
    assert!(log.borrow().is_empty(), "preference=false -> silence");
    run(&log, false, true, false, false);
    assert!(log.borrow().is_empty(), "flashEnabled=false -> silence");
}

// P1.5: the FOURTH gate — animating=true -> silence (negated).
#[test]
fn t5_animating_gate() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    run(&log, false, true, true, true);
    assert!(log.borrow().is_empty(), "animating=true -> silence");
}

// P1.6: aInstant=true with ALL other conditions false -> recalc ONLY
// (the first if is INDEPENDENT — no else-if chain).
#[test]
fn t6_independent_first_if() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    run(&log, true, false, false, true);
    assert_eq!(*log.borrow(), vec!["recalc".to_string()]);
}

// P1.7: aInstant=false + all conditions false -> TOTAL silence.
#[test]
fn t7_total_silence() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    run(&log, false, false, false, false);
    assert!(log.borrow().is_empty(), "all-false -> silence");
}

// P1.8: PURE — two identical runs equal (logs + witness).
#[test]
fn t8_pure() {
    let a: Log = Rc::new(RefCell::new(Vec::new()));
    run(&a, false, true, true, false);
    let b: Log = Rc::new(RefCell::new(Vec::new()));
    run(&b, false, true, true, false);
    assert_eq!(*a.borrow(), *b.borrow(), "PURE — two identical runs equal");
    assert_eq!(*a.borrow(), vec!["flash".to_string()]);
}
