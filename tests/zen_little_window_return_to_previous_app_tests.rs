// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B239 (2026-12-27): backs queue Q1802 returnToPreviousApp --
// original src/zen/little-window/ZenLittleWindowChrome.mjs:440 (the
// private method `#returnToPreviousApp()`). Ground truth: probe
// b239_probe.js 28/28 (pins P2.1-P2.6). Complexity 10 <= 20 -- the
// floor-7 test set (the GOAL section 3 rule); the pins fold 1:1
// plus t7 (full gate matrix). State: Rc<RefCell> leg logs
// (bind-first for EVERY closure capture -- the E0597 lesson,
// b235/b236/b237/b238).
#![forbid(unsafe_code)]
use rewritten_rust::zen::little_window::return_to_previous_app;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P2.1: flag=false -> NO seams even when active+focus are true.
#[test]
fn t1_flag_false_silent() {
    let log = state();
    return_to_previous_app(
        false,
        true,
        true,
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("clear".to_string());
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("ret".to_string());
            }
        },
    );
    assert!(log.borrow().is_empty(), "t1 silent");
}

// P2.2: flag=true but inactive + not-focus -> NO seams.
#[test]
fn t2_inactive_not_focus_silent() {
    let log = state();
    return_to_previous_app(
        true,
        false,
        false,
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("clear".to_string());
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("ret".to_string());
            }
        },
    );
    assert!(log.borrow().is_empty(), "t2 silent");
}

// P2.3: flag=true + active -> both legs run.
#[test]
fn t3_active_runs_both() {
    let log = state();
    return_to_previous_app(
        true,
        true,
        false,
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("clear".to_string());
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("ret".to_string());
            }
        },
    );
    assert_eq!(*log.borrow(), vec!["clear", "ret"], "t3 both");
}

// P2.4: flag=true + focus-only (inactive) -> both legs run.
#[test]
fn t4_focus_only_runs_both() {
    let log = state();
    return_to_previous_app(
        true,
        false,
        true,
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("clear".to_string());
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("ret".to_string());
            }
        },
    );
    assert_eq!(*log.borrow(), vec!["clear", "ret"], "t4 both");
}

// P2.5: SOURCE ORDER -- clear (:445) BEFORE ret (:447).
#[test]
fn t5_source_order() {
    let log = state();
    return_to_previous_app(
        true,
        true,
        true,
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("clear".to_string());
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("ret".to_string());
            }
        },
    );
    let b = log.borrow();
    assert_eq!(b[0], "clear", "t5 clear first");
    assert_eq!(b[1], "ret", "t5 ret second");
}

// P2.6: purity -- two runs, two clears + two rets.
#[test]
fn t6_purity_two_runs() {
    let log = state();
    for _ in 0..2 {
        return_to_previous_app(
            true,
            true,
            false,
            {
                let l = log.clone();
                move || {
                    l.borrow_mut().push("clear".to_string());
                }
            },
            {
                let l = log.clone();
                move || {
                    l.borrow_mut().push("ret".to_string());
                }
            },
        );
    }
    let b = log.borrow();
    let clears = b.iter().filter(|e| *e == "clear").count();
    let rets = b.iter().filter(|e| *e == "ret").count();
    assert_eq!(clears, 2, "t6 two clears");
    assert_eq!(rets, 2, "t6 two rets");
}

// P2.7 (matrix): the legs run ONLY on flag && (active || focus) --
// all 8 combinations.
#[test]
fn t7_gate_matrix() {
    for flag in [false, true] {
        for active in [false, true] {
            for focus in [false, true] {
                let log = state();
                return_to_previous_app(
                    flag,
                    active,
                    focus,
                    {
                        let l = log.clone();
                        move || {
                            l.borrow_mut().push("clear".to_string());
                        }
                    },
                    {
                        let l = log.clone();
                        move || {
                            l.borrow_mut().push("ret".to_string());
                        }
                    },
                );
                let expect = flag && (active || focus);
                let ran = !log.borrow().is_empty();
                assert_eq!(ran, expect, "t7 flag={flag} active={active} focus={focus}");
            }
        }
    }
}
