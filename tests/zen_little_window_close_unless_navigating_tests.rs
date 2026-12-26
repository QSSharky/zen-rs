// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B239 (2026-12-27): backs queue Q1804 closeUnlessNavigating --
// original src/zen/little-window/ZenLittleWindowChrome.mjs:459 (the
// private method `#closeUnlessNavigating()`). Ground truth: probe
// b239_probe.js 28/28 (pins P3.1-P3.8). Complexity 17 <= 20 -- the
// floor-7 test set (the GOAL section 3 rule); the pins fold 1:1
// (guards x3, order, visibility arg, delay arg, purity). The
// setTimeout CALLBACK BODY is HOST-SIDE (the B205/B237 precedent)
// -- the port-side pins stop at the schedule seam + its delay.
// State: Rc<RefCell> leg logs (bind-first for EVERY closure
// capture -- the E0597 lesson, b235/b236/b237/b238).
#![forbid(unsafe_code)]
use rewritten_rust::zen::little_window::close_unless_navigating;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P3.1: guard leg 1 (!urlbarOnly) -> ALL silent.
#[test]
fn t1_guard_urlbar_only_false() {
    let log = state();
    close_unless_navigating(
        false,
        false,
        false,
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("prev".to_string());
            }
        },
        {
            let l = log.clone();
            move |_v: bool| {
                l.borrow_mut().push("vis".to_string());
            }
        },
        {
            let l = log.clone();
            move |_d: u64| {
                l.borrow_mut().push("sched".to_string());
            }
        },
    );
    assert!(log.borrow().is_empty(), "t1 silent");
}

// P3.2: guard leg 2 (isNavigating) -> ALL silent.
#[test]
fn t2_guard_navigating() {
    let log = state();
    close_unless_navigating(
        true,
        true,
        false,
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("prev".to_string());
            }
        },
        {
            let l = log.clone();
            move |_v: bool| {
                l.borrow_mut().push("vis".to_string());
            }
        },
        {
            let l = log.clone();
            move |_d: u64| {
                l.borrow_mut().push("sched".to_string());
            }
        },
    );
    assert!(log.borrow().is_empty(), "t2 silent");
}

// P3.3: guard leg 3 (isWaitingToShow) -> ALL silent.
#[test]
fn t3_guard_waiting() {
    let log = state();
    close_unless_navigating(
        true,
        false,
        true,
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("prev".to_string());
            }
        },
        {
            let l = log.clone();
            move |_v: bool| {
                l.borrow_mut().push("vis".to_string());
            }
        },
        {
            let l = log.clone();
            move |_d: u64| {
                l.borrow_mut().push("sched".to_string());
            }
        },
    );
    assert!(log.borrow().is_empty(), "t3 silent");
}

// P3.4+P3.5: gate pass -> SOURCE ORDER: returnPrev (:463) ->
// visibility (:464) -> schedule (:465).
#[test]
fn t4_source_order() {
    let log = state();
    close_unless_navigating(
        true,
        false,
        false,
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("prev".to_string());
            }
        },
        {
            let l = log.clone();
            move |_v: bool| {
                l.borrow_mut().push("vis".to_string());
            }
        },
        {
            let l = log.clone();
            move |_d: u64| {
                l.borrow_mut().push("sched".to_string());
            }
        },
    );
    assert_eq!(*log.borrow(), vec!["prev", "vis", "sched"], "t4 order");
}

// P3.6: the visibility write argument is FALSE.
#[test]
fn t5_visibility_false_arg() {
    let log = state();
    close_unless_navigating(
        true,
        false,
        false,
        || {},
        {
            let l = log.clone();
            move |v: bool| {
                l.borrow_mut().push(format!("vis:{v}"));
            }
        },
        |_d: u64| {},
    );
    assert_eq!(*log.borrow(), vec!["vis:false"], "t5 false arg");
}

// P3.7: the schedule delay is the VERBATIM 0.
#[test]
fn t6_schedule_delay_zero() {
    let log = state();
    close_unless_navigating(true, false, false, || {}, |_v: bool| {}, {
        let l = log.clone();
        move |d: u64| {
            l.borrow_mut().push(format!("sched:{d}"));
        }
    });
    assert_eq!(*log.borrow(), vec!["sched:0"], "t6 delay 0");
}

// P3.8: purity -- two passes, two returnPrev calls.
#[test]
fn t7_purity_two_passes() {
    let log = state();
    for _ in 0..2 {
        close_unless_navigating(
            true,
            false,
            false,
            {
                let l = log.clone();
                move || {
                    l.borrow_mut().push("prev".to_string());
                }
            },
            |_v: bool| {},
            |_d: u64| {},
        );
    }
    let prevs = log.borrow().iter().filter(|e| *e == "prev").count();
    assert_eq!(prevs, 2, "t7 two prev");
}
