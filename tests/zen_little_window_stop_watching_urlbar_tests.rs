// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B239 (2026-12-27): backs queue Q1805 stopWatchingUrlbar --
// original src/zen/little-window/ZenLittleWindowChrome.mjs:477 (the
// private method `#stopWatchingUrlbar()`). Ground truth: probe
// b239_probe.js 28/28 (pins P4.1-P4.8). Complexity 12 <= 20 -- the
// floor-7 test set (the GOAL section 3 rule); the pins fold 1:1
// (guard, set-first, topic verbatim, order, presence gates x2,
// purity). State: Rc<RefCell> leg logs (bind-first for EVERY
// closure capture -- the E0597 lesson, b235/b236/b237/b238).
#![forbid(unsafe_code)]
use rewritten_rust::zen::little_window::stop_watching_urlbar;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P4.1: guard (not watching) -> ALL silent.
#[test]
fn t1_guard_not_watching_silent() {
    let log = state();
    stop_watching_urlbar(
        false,
        {
            let l = log.clone();
            move |_v: bool| {
                l.borrow_mut().push("set".to_string());
            }
        },
        true,
        {
            let l = log.clone();
            move |_t: &str| {
                l.borrow_mut().push("obs".to_string());
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("ctrl".to_string());
            }
        },
        {
            let l = log.clone();
            move |_e: &'static str| {
                l.borrow_mut().push("blur".to_string());
            }
        },
    );
    assert!(log.borrow().is_empty(), "t1 silent");
}

// P4.2: watching -> the set leg runs FIRST with FALSE.
#[test]
fn t2_set_first_with_false() {
    let log = state();
    stop_watching_urlbar(
        true,
        {
            let l = log.clone();
            move |v: bool| {
                l.borrow_mut().push(format!("set:{v}"));
            }
        },
        true,
        |_t: &str| {},
        || {},
        |_e: &'static str| {},
    );
    assert_eq!(*log.borrow(), vec!["set:false"], "t2 set first, false");
}

// P4.3: the observer topic is the VERBATIM literal (:30).
#[test]
fn t3_topic_verbatim() {
    let log = state();
    stop_watching_urlbar(
        true,
        |_v: bool| {},
        true,
        {
            let l = log.clone();
            move |t: &str| {
                l.borrow_mut().push(t.to_string());
            }
        },
        || {},
        |_e: &'static str| {},
    );
    assert_eq!(
        *log.borrow(),
        vec!["urlbar-user-start-navigation"],
        "t3 verbatim topic"
    );
}

// P4.4: SOURCE ORDER -- set (:481) -> obs (:482) -> ctrl (:483) ->
// blur (:484-487), arguments riding.
#[test]
fn t4_source_order_full() {
    let log = state();
    stop_watching_urlbar(
        true,
        {
            let l = log.clone();
            move |v: bool| {
                l.borrow_mut().push(format!("set:{v}"));
            }
        },
        true,
        {
            let l = log.clone();
            move |t: &str| {
                l.borrow_mut().push(format!("obs:{t}"));
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("ctrl".to_string());
            }
        },
        {
            let l = log.clone();
            move |e: &'static str| {
                l.borrow_mut().push(format!("blur:{e}"));
            }
        },
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "set:false",
            "obs:urlbar-user-start-navigation",
            "ctrl",
            "blur:blur"
        ],
        "t4 order + literals"
    );
}

// P4.5: gURLBar absent -> ctrl + blur SKIP; observer still runs.
#[test]
fn t5_urlbar_absent_skips() {
    let log = state();
    stop_watching_urlbar(
        true,
        {
            let l = log.clone();
            move |_v: bool| {
                l.borrow_mut().push("set".to_string());
            }
        },
        false,
        {
            let l = log.clone();
            move |_t: &str| {
                l.borrow_mut().push("obs".to_string());
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("ctrl".to_string());
            }
        },
        {
            let l = log.clone();
            move |_e: &'static str| {
                l.borrow_mut().push("blur".to_string());
            }
        },
    );
    assert_eq!(*log.borrow(), vec!["set", "obs"], "t5 legs skipped");
}

// P4.6: gURLBar present -> ctrl + blur both run.
#[test]
fn t6_urlbar_present_both() {
    let log = state();
    stop_watching_urlbar(
        true,
        |_v: bool| {},
        true,
        |_t: &str| {},
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("ctrl".to_string());
            }
        },
        {
            let l = log.clone();
            move |_e: &'static str| {
                l.borrow_mut().push("blur".to_string());
            }
        },
    );
    assert_eq!(*log.borrow(), vec!["ctrl", "blur"], "t6 both run");
}

// P4.7+P4.8: purity -- two runs, two sets + two obs.
#[test]
fn t7_purity_two_runs() {
    let log = state();
    for _ in 0..2 {
        stop_watching_urlbar(
            true,
            {
                let l = log.clone();
                move |_v: bool| {
                    l.borrow_mut().push("set".to_string());
                }
            },
            true,
            {
                let l = log.clone();
                move |_t: &str| {
                    l.borrow_mut().push("obs".to_string());
                }
            },
            || {},
            |_e: &'static str| {},
        );
    }
    let b = log.borrow();
    let sets = b.iter().filter(|e| *e == "set").count();
    let obs = b.iter().filter(|e| *e == "obs").count();
    assert_eq!(sets, 2, "t7 two sets");
    assert_eq!(obs, 2, "t7 two obs");
}
