// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B236 (2026-12-27): backs queue Q1374 attachWrapperToSwipe --
// original src/zen/library/ZenLibrary.mjs:810. Ground truth: probe
// b236_probe.js 25/25 (pins P1.1-P1.6). The sibling
// (Q1375 detachWrapperOfSwipe) is covered by
// zen_library_detach_wrapper_of_swipe_tests.rs. Complexity
// 10 <= 20 -- the floor-7 test set (the GOAL section 3 rule); the
// pins fold 1:1; the leg signature (manager: u64, element:
// Option<u64>) is a COMPILE-TIME pin (recorded here, not
// runtime-assertable). The VERBATIM «zen-main-app-wrapper» id
// rides the HOST closure (the port passes no id). State:
// Rc<RefCell> leg log (bind-first for EVERY closure capture --
// the E0597 lesson, b235: the closure TAIL included).
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::attach_wrapper_to_swipe;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P1.1: attached=true -> EARLY return; legs ZERO; flag stays true.
#[test]
fn t1_attached_early_return() {
    let log = state();
    let l2 = log.clone();
    let r = attach_wrapper_to_swipe(
        true,
        Some(42),
        move || {
            l2.borrow_mut().push("get".to_string());
            Some(7)
        },
        {
            let l3 = log.clone();
            move |_, _| l3.borrow_mut().push("attach".to_string())
        },
    );
    assert_eq!(r, true, "t1 flag stays true");
    let snap = log.borrow();
    assert!(snap.is_empty(), "t1 legs silent");
}

// P1.2: attached=false -> legs run; manager Some -> attach once;
// true returned; order get-then-attach.
#[test]
fn t2_false_runs_legs() {
    let log = state();
    let l2 = log.clone();
    let r = attach_wrapper_to_swipe(
        false,
        Some(42),
        move || {
            l2.borrow_mut().push("get".to_string());
            Some(7)
        },
        {
            let l3 = log.clone();
            move |m, e| {
                l3.borrow_mut().push(format!("attach({}, {:?})", m, e));
            }
        },
    );
    assert_eq!(r, true, "t2 flag write true");
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec!["get".to_string(), "attach(42, Some(7))".to_string()],
        "t2 order+args"
    );
}

// P1.3: manager None -> the GET leg STILL runs (:814 PRECEDES the
// ?.-check :815 -- order quirk); attach SKIPPED; flag true.
#[test]
fn t3_null_manager_get_runs() {
    let log = state();
    let l2 = log.clone();
    let r = attach_wrapper_to_swipe(
        false,
        None,
        move || {
            l2.borrow_mut().push("get".to_string());
            Some(7)
        },
        {
            let l3 = log.clone();
            move |_, _| l3.borrow_mut().push("attach".to_string())
        },
    );
    assert_eq!(r, true, "t3 flag");
    let snap = log.borrow();
    assert_eq!(*snap, vec!["get".to_string()], "t3 attach skipped");
}

// P1.4: the null element RIDES into the leg (no guard on it -- the
// ?.-chain is ONLY on the manager).
#[test]
fn t4_null_element_rides() {
    let log = state();
    let l2 = log.clone();
    attach_wrapper_to_swipe(
        false,
        Some(42),
        move || {
            l2.borrow_mut().push("get".to_string());
            None
        },
        {
            let l3 = log.clone();
            move |m, e| {
                l3.borrow_mut().push(format!("attach({}, {:?})", m, e));
            }
        },
    );
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec!["get".to_string(), "attach(42, None)".to_string()],
        "t4 null rides"
    );
}

// P1.5: handle 0 is REAL -- manager 0 and element 0 both ride (the
// B358 I10 precedent: never confuse falsy with absent).
#[test]
fn t5_zero_handles_real() {
    let log = state();
    let l2 = log.clone();
    attach_wrapper_to_swipe(
        false,
        Some(0),
        move || {
            l2.borrow_mut().push("get".to_string());
            Some(0)
        },
        {
            let l3 = log.clone();
            move |m, e| {
                l3.borrow_mut().push(format!("attach({}, {:?})", m, e));
            }
        },
    );
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec!["get".to_string(), "attach(0, Some(0))".to_string()],
        "t5 zeros ride"
    );
}

// P1.6: PURE -- two identical runs produce equal logs (bind-first:
// the closures capture CLONES; the tail reads a local snapshot).
#[test]
fn t6_pure() {
    let run = || {
        let log = state();
        let l2 = log.clone();
        let l3 = log.clone();
        let r = attach_wrapper_to_swipe(
            false,
            Some(5),
            move || {
                l2.borrow_mut().push("get".to_string());
                Some(9)
            },
            move |m, e| {
                l3.borrow_mut().push(format!("attach({}, {:?})", m, e));
            },
        );
        let snap = log.borrow();
        (r, snap.clone())
    };
    let first = run();
    let second = run();
    assert_eq!(first.0, second.0, "t6 determinism flag");
    assert_eq!(first.1, second.1, "t6 determinism log");
}

// t7 (7th floor witness, sequence): attach(false) runs the legs and
// writes true; the IMMEDIATE second attach(true) EARLY-returns --
// the legs fire EXACTLY ONCE across the pair.
#[test]
fn t7_second_call_early_returns() {
    let log = state();
    let l2 = log.clone();
    let first = attach_wrapper_to_swipe(
        false,
        Some(1),
        move || {
            l2.borrow_mut().push("get".to_string());
            Some(2)
        },
        {
            let l3 = log.clone();
            move |_, _| l3.borrow_mut().push("attach".to_string())
        },
    );
    assert_eq!(first, true, "t7 first call true");
    let l4 = log.clone();
    let second = attach_wrapper_to_swipe(
        true,
        Some(1),
        move || {
            l4.borrow_mut().push("get".to_string());
            Some(2)
        },
        {
            let l5 = log.clone();
            move |_, _| l5.borrow_mut().push("attach".to_string())
        },
    );
    assert_eq!(second, true, "t7 second early true");
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec!["get".to_string(), "attach".to_string()],
        "t7 legs fired once only"
    );
}
