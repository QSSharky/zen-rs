// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B239 (2026-12-27): backs queue Q1801 onUrlbarBlur --
// original src/zen/little-window/ZenLittleWindowChrome.mjs:431 (the
// private method `#onUrlbarBlur(aEvent)`). Ground truth: probe
// b239_probe.js 28/28 (pins P1.1-P1.6). Complexity 8 <= 20 -- the
// floor-7 test set (the GOAL section 3 rule); the pins fold 1:1
// plus t7 (full gate matrix). State: Rc<RefCell> leg logs
// (bind-first for EVERY closure capture -- the E0597 lesson,
// b235/b236/b237/b238).
#![forbid(unsafe_code)]
use rewritten_rust::zen::little_window::on_urlbar_blur;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P1.1: contains=true -> the && SHORT-CIRCUIT: the pref leg NEVER
// reads, no close.
#[test]
fn t1_short_circuit_no_pref_read() {
    let log = state();
    on_urlbar_blur(
        true,
        {
            let l = log.clone();
            move |_n: &str, _d: bool| {
                l.borrow_mut().push("pref".to_string());
                false
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("close".to_string());
            }
        },
    );
    assert!(log.borrow().is_empty(), "t1 both legs silent");
}

// P1.2: contains=false + pref=false -> the gate passes, close once.
#[test]
fn t2_gate_pass_closes() {
    let log = state();
    on_urlbar_blur(
        false,
        {
            let l = log.clone();
            move |_n: &str, _d: bool| {
                l.borrow_mut().push("pref".to_string());
                false
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("close".to_string());
            }
        },
    );
    assert_eq!(*log.borrow(), vec!["pref", "close"], "t2 order");
}

// P1.3: contains=false + pref=true -> NO close (autohide disabled).
#[test]
fn t3_pref_true_blocks() {
    let log = state();
    on_urlbar_blur(
        false,
        {
            let l = log.clone();
            move |_n: &str, _d: bool| {
                l.borrow_mut().push("pref".to_string());
                true
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("close".to_string());
            }
        },
    );
    assert_eq!(*log.borrow(), vec!["pref"], "t3 pref only, no close");
}

// P1.4: the pref id + default are VERBATIM port-owned literals.
#[test]
fn t4_pref_id_and_default_verbatim() {
    let log = state();
    on_urlbar_blur(
        false,
        {
            let l = log.clone();
            move |n: &str, d: bool| {
                l.borrow_mut().push(format!("{n}:{d}"));
                true
            }
        },
        || {},
    );
    assert_eq!(
        *log.borrow(),
        vec!["ui.popup.disable_autohide:false"],
        "t4 verbatim"
    );
}

// P1.5: close runs EXACTLY once per gate pass.
#[test]
fn t5_close_exactly_once() {
    let log = state();
    on_urlbar_blur(false, |_n: &str, _d: bool| false, {
        let l = log.clone();
        move || {
            l.borrow_mut().push("close".to_string());
        }
    });
    let closes = log.borrow().iter().filter(|e| *e == "close").count();
    assert_eq!(closes, 1, "t5 exactly once");
}

// P1.6: purity -- two runs, two closes.
#[test]
fn t6_purity_two_runs() {
    let log = state();
    for _ in 0..2 {
        on_urlbar_blur(false, |_n: &str, _d: bool| false, {
            let l = log.clone();
            move || {
                l.borrow_mut().push("close".to_string());
            }
        });
    }
    let closes = log.borrow().iter().filter(|e| *e == "close").count();
    assert_eq!(closes, 2, "t6 two closes");
}

// P1.7 (matrix): contains=true is silent REGARDLESS of the pref
// answer; the close fires ONLY on (false, false).
#[test]
fn t7_gate_matrix() {
    for contains in [true, false] {
        for pref in [false, true] {
            let log = state();
            on_urlbar_blur(contains, move |_, _| pref, {
                let l = log.clone();
                move || {
                    l.borrow_mut().push("close".to_string());
                }
            });
            let closed = log.borrow().iter().any(|e| e == "close");
            let expect = !contains && !pref;
            assert_eq!(closed, expect, "t7 contains={contains} pref={pref}");
            if contains {
                assert!(log.borrow().is_empty(), "t7 short-circuit silent");
            }
        }
    }
}
