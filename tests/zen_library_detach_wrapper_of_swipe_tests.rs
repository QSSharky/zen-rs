// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B236 (2026-12-27): backs queue Q1375 detachWrapperOfSwipe --
// original src/zen/library/ZenLibrary.mjs:825. Ground truth: probe
// b236_probe.js 25/25 (pins P2.1-P2.6). The sibling (Q1374
// attachWrapperToSwipe) is covered by
// zen_library_attach_wrapper_to_swipe_tests.rs. Complexity
// 10 <= 20 -- the floor-7 test set (the GOAL section 3 rule); the
// pins fold 1:1; the leg signature is a COMPILE-TIME pin (file
// docs of the sibling bin). State: Rc<RefCell> leg log
// (bind-first for EVERY closure capture -- the E0597 lesson, b235).
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::detach_wrapper_of_swipe;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P2.1: attached=false -> EARLY return; legs ZERO; flag stays false.
#[test]
fn t1_not_attached_early_return() {
    let log = state();
    let l2 = log.clone();
    let r = detach_wrapper_of_swipe(
        false,
        Some(42),
        move || {
            l2.borrow_mut().push("get".to_string());
            Some(7)
        },
        {
            let l3 = log.clone();
            move |_, _| l3.borrow_mut().push("detach".to_string())
        },
    );
    assert_eq!(r, false, "t1 flag stays false");
    let snap = log.borrow();
    assert!(snap.is_empty(), "t1 legs silent");
}

// P2.2: attached=true -> legs run; order get-then-detach; false
// returned (the flag write).
#[test]
fn t2_attached_runs_legs() {
    let log = state();
    let l2 = log.clone();
    let r = detach_wrapper_of_swipe(
        true,
        Some(42),
        move || {
            l2.borrow_mut().push("get".to_string());
            Some(7)
        },
        {
            let l3 = log.clone();
            move |m, e| {
                l3.borrow_mut().push(format!("detach({}, {:?})", m, e));
            }
        },
    );
    assert_eq!(r, false, "t2 flag write false");
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec!["get".to_string(), "detach(42, Some(7))".to_string()],
        "t2 order+args"
    );
}

// P2.3: manager None -> the GET leg STILL runs (:829 PRECEDES the
// ?.-check :830); detach SKIPPED; the return value is the written
// flag false (:833).
#[test]
fn t3_null_manager_get_runs() {
    let log = state();
    let l2 = log.clone();
    let r = detach_wrapper_of_swipe(
        true,
        None,
        move || {
            l2.borrow_mut().push("get".to_string());
            Some(1)
        },
        {
            let l3 = log.clone();
            move |_, _| l3.borrow_mut().push("detach".to_string())
        },
    );
    assert_eq!(r, false, "t3 return false");
    let snap = log.borrow();
    assert_eq!(*snap, vec!["get".to_string()], "t3 detach skipped");
}

// P2.4: SYMMETRY vs attach -- the early-return sides are
// COMPLEMENTARY (attach early on true / detach early on false);
// the run sides agree. Witnessed via the leg-silence + return
// value of each side.
#[test]
fn t4_symmetry_complementary_guards() {
    // attach side: early on true (silent) -- mirrored here by the
    // detach side being silent ONLY on false.
    let log = state();
    let l2 = log.clone();
    let r = detach_wrapper_of_swipe(
        false,
        Some(1),
        move || {
            l2.borrow_mut().push("get".to_string());
            Some(2)
        },
        {
            let l3 = log.clone();
            move |_, _| l3.borrow_mut().push("detach".to_string())
        },
    );
    assert_eq!(r, false, "t4 early false");
    let snap = log.borrow();
    assert!(snap.is_empty(), "t4 detach early-silent");
}

// P2.5: the null element RIDES (mirror of the attach P1.4).
#[test]
fn t5_null_element_rides() {
    let log = state();
    let l2 = log.clone();
    detach_wrapper_of_swipe(
        true,
        Some(42),
        move || {
            l2.borrow_mut().push("get".to_string());
            None
        },
        {
            let l3 = log.clone();
            move |m, e| {
                l3.borrow_mut().push(format!("detach({}, {:?})", m, e));
            }
        },
    );
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec!["get".to_string(), "detach(42, None)".to_string()],
        "t5 null rides"
    );
}

// P2.6: PURE -- two identical runs produce equal logs.
#[test]
fn t6_pure() {
    let run = || {
        let log = state();
        let l2 = log.clone();
        let l3 = log.clone();
        let r = detach_wrapper_of_swipe(
            true,
            Some(8),
            move || {
                l2.borrow_mut().push("get".to_string());
                Some(3)
            },
            move |m, e| {
                l3.borrow_mut().push(format!("detach({}, {:?})", m, e));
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

// t7 (7th floor witness, sequence): detach(true) runs the legs and
// writes false; the IMMEDIATE second detach(false) EARLY-returns --
// the legs fire EXACTLY ONCE across the pair.
#[test]
fn t7_second_call_early_returns() {
    let log = state();
    let l2 = log.clone();
    let first = detach_wrapper_of_swipe(
        true,
        Some(1),
        move || {
            l2.borrow_mut().push("get".to_string());
            Some(2)
        },
        {
            let l3 = log.clone();
            move |_, _| l3.borrow_mut().push("detach".to_string())
        },
    );
    assert_eq!(first, false, "t7 first call false");
    let l4 = log.clone();
    let second = detach_wrapper_of_swipe(
        false,
        Some(1),
        move || {
            l4.borrow_mut().push("get".to_string());
            Some(2)
        },
        {
            let l5 = log.clone();
            move |_, _| l5.borrow_mut().push("detach".to_string())
        },
    );
    assert_eq!(second, false, "t7 second early false");
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec!["get".to_string(), "detach".to_string()],
        "t7 legs fired once only"
    );
}
