// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B237 (2026-12-27): backs queue Q1359 cancelIdleCleanup --
// original src/zen/library/ZenLibrary.mjs:494. Ground truth: probe
// b237_probe.js 25/25 (pins P1.1-P1.6). The sibling (Q1358
// scheduleIdleCleanup) is covered by
// zen_library_schedule_idle_cleanup_tests.rs. Complexity 10 <= 20 --
// the floor-7 test set (the GOAL section 3 rule); the pins fold
// 1:1 plus t6/t7 (handle-passthrough + double-call). State:
// Rc<RefCell> leg logs (bind-first for EVERY closure capture --
// the E0597 lesson, b235/b236: re-read the draft against the
// compiler catalog BEFORE the first compile).
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::cancel_idle_cleanup;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P1.1: both present -> clear FIRST, cancel SECOND; both nulled.
#[test]
fn t1_clear_before_cancel() {
    let log = state();
    let out = cancel_idle_cleanup(
        Some(11),
        Some(22),
        {
            let l = log.clone();
            move |h: u64| l.borrow_mut().push(format!("clear({})", h))
        },
        {
            let l = log.clone();
            move |h: u64| l.borrow_mut().push(format!("cancel({})", h))
        },
    );
    assert_eq!(out, (None, None), "t1 nulled pair");
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec!["clear(11)".to_string(), "cancel(22)".to_string()],
        "t1 order"
    );
}

// P1.2: both absent -> legs silent, pair stays (None, None).
#[test]
fn t2_both_absent_silent() {
    let log = state();
    let out = cancel_idle_cleanup(
        None,
        None,
        {
            let l = log.clone();
            move |_h: u64| l.borrow_mut().push("clear".to_string())
        },
        {
            let l = log.clone();
            move |_h: u64| l.borrow_mut().push("cancel".to_string())
        },
    );
    assert_eq!(out, (None, None), "t2 pair");
    let snap = log.borrow();
    assert!(snap.is_empty(), "t2 legs silent");
}

// P1.3: timer only -> clearTimeout ONLY (the second guard skips).
#[test]
fn t3_timer_only() {
    let log = state();
    let out = cancel_idle_cleanup(
        Some(31),
        None,
        {
            let l = log.clone();
            move |h: u64| l.borrow_mut().push(format!("clear({})", h))
        },
        {
            let l = log.clone();
            move |_h: u64| l.borrow_mut().push("cancel".to_string())
        },
    );
    assert_eq!(out, (None, None), "t3 pair");
    let snap = log.borrow();
    assert_eq!(*snap, vec!["clear(31)".to_string()], "t3 clear-only");
}

// P1.4: idle only -> cancelIdleCallback ONLY (the first guard skips).
#[test]
fn t4_idle_only() {
    let log = state();
    let out = cancel_idle_cleanup(
        None,
        Some(42),
        {
            let l = log.clone();
            move |_h: u64| l.borrow_mut().push("clear".to_string())
        },
        {
            let l = log.clone();
            move |h: u64| l.borrow_mut().push(format!("cancel({})", h))
        },
    );
    assert_eq!(out, (None, None), "t4 pair");
    let snap = log.borrow();
    assert_eq!(*snap, vec!["cancel(42)".to_string()], "t4 cancel-only");
}

// P1.5: handle 0 -- PRESENCE runs the legs (Some(0) -> leg RUNS,
// the B358 I10 discipline). DIVERGENCE PIN: the JS truthiness
// guard `if (0)` SKIPS (probe P1.5) -- recorded NOT fixed.
#[test]
fn t5_zero_presence() {
    let log = state();
    let out = cancel_idle_cleanup(
        Some(0),
        Some(0),
        {
            let l = log.clone();
            move |h: u64| l.borrow_mut().push(format!("clear({})", h))
        },
        {
            let l = log.clone();
            move |h: u64| l.borrow_mut().push(format!("cancel({})", h))
        },
    );
    assert_eq!(out, (None, None), "t5 pair");
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec!["clear(0)".to_string(), "cancel(0)".to_string()],
        "t5 zero rides"
    );
}

// P1.6: the leg arguments are the EXACT input handles.
#[test]
fn t6_handles_passthrough() {
    let log = state();
    let _out = cancel_idle_cleanup(
        Some(7),
        Some(9),
        {
            let l = log.clone();
            move |h: u64| l.borrow_mut().push(format!("clear({})", h))
        },
        {
            let l = log.clone();
            move |h: u64| l.borrow_mut().push(format!("cancel({})", h))
        },
    );
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec!["clear(7)".to_string(), "cancel(9)".to_string()],
        "t6 exact handles"
    );
}

// P1.7: double call -- the FIRST output feeds the SECOND input
// (carrier round-trip): the second call is SILENT (both nulled).
#[test]
fn t7_double_call_silent() {
    let log = state();
    let first = cancel_idle_cleanup(
        Some(11),
        Some(22),
        {
            let l = log.clone();
            move |h: u64| l.borrow_mut().push(format!("clear({})", h))
        },
        {
            let l = log.clone();
            move |h: u64| l.borrow_mut().push(format!("cancel({})", h))
        },
    );
    let second = cancel_idle_cleanup(
        first.0,
        first.1,
        {
            let l = log.clone();
            move |_h: u64| l.borrow_mut().push("clear".to_string())
        },
        {
            let l = log.clone();
            move |_h: u64| l.borrow_mut().push("cancel".to_string())
        },
    );
    assert_eq!(second, (None, None), "t7 second pair");
    let snap = log.borrow();
    assert_eq!(
        snap.len(),
        2,
        "t7 second call silent (only first-call legs)"
    );
}
