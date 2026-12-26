// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B237 (2026-12-27): backs queue Q1354 clearStyleProperties --
// original src/zen/library/ZenLibrary.mjs:396. Ground truth: probe
// b237_probe.js 25/25 (pins P3.1-P3.7). Complexity 6 <= 20 -- the
// floor-7 test set (the GOAL section 3 rule); the pins fold 1:1
// plus t6/t7 (null-combinations). The null-ELEMENT divergence: the
// JS throws TypeError (:397-400 -- no guard; probe P3.5-P3.7), the
// port SKIPS (the B133 no-throw-path discipline) -- recorded NOT
// fixed. State: Rc<RefCell> leg logs (bind-first for EVERY closure
// capture -- the E0597 lesson, b235/b236). Element handles: app=1,
// toast=2, nav=3 (the legs map the ambient getters to handles).
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::clear_style_properties;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P3.1+P3.2+P3.3: all present -> the FULL sequence: get app ->
// rm(1, transform) -> get toast -> rm(2, transform) -> get nav ->
// rm(3, transform) -> rm(3, opacity) -- the statement order
// (:397-400) with the VERBATIM property literals.
#[test]
fn t1_full_sequence() {
    let log = state();
    clear_style_properties(
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("get:app".to_string());
                Some(1)
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("get:toast".to_string());
                Some(2)
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("get:nav".to_string());
                Some(3)
            }
        },
        {
            let l = log.clone();
            move |e: u64, p: &'static str| l.borrow_mut().push(format!("rm({}, {})", e, p))
        },
    );
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec![
            "get:app".to_string(),
            "rm(1, transform)".to_string(),
            "get:toast".to_string(),
            "rm(2, transform)".to_string(),
            "get:nav".to_string(),
            "rm(3, transform)".to_string(),
            "rm(3, opacity)".to_string()
        ],
        "t1 full order"
    );
}

// P3.2: the get-leg order -- app BEFORE toast BEFORE nav.
#[test]
fn t2_get_order() {
    let log = state();
    let _out = clear_style_properties(
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("get:app".to_string());
                Some(1)
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("get:toast".to_string());
                Some(2)
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("get:nav".to_string());
                Some(3)
            }
        },
        {
            let l = log.clone();
            move |_e: u64, _p: &'static str| l.borrow_mut().push("rm".to_string())
        },
    );
    let snap = log.borrow();
    let gets: Vec<&String> = snap.iter().filter(|s| s.starts_with("get:")).collect();
    assert_eq!(
        gets,
        vec![
            &"get:app".to_string(),
            &"get:toast".to_string(),
            &"get:nav".to_string()
        ],
        "t2 get order"
    );
}

// P3.3: the property literals are VERBATIM -- "transform" x3 then
// "opacity" x1 (the Latin x-notation; the multiplication sign is
// forbidden in repo text).
#[test]
fn t3_verbatim_props() {
    let log = state();
    let _out = clear_style_properties(|| Some(1), || Some(2), || Some(3), {
        let l = log.clone();
        move |_e: u64, p: &'static str| l.borrow_mut().push(p.to_string())
    });
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec![
            "transform".to_string(),
            "transform".to_string(),
            "transform".to_string(),
            "opacity".to_string()
        ],
        "t3 props verbatim"
    );
}

// P3.4: gNavToolbox -- ONE get, TWO removes (transform then
// opacity; :399-400 -- the stable host-injected handle).
#[test]
fn t4_nav_double() {
    let log = state();
    let _out = clear_style_properties(
        || Some(1),
        || Some(2),
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("get:nav".to_string());
                Some(3)
            }
        },
        {
            let l = log.clone();
            move |e: u64, p: &'static str| l.borrow_mut().push(format!("rm({}, {})", e, p))
        },
    );
    let snap = log.borrow();
    let nav_gets = snap.iter().filter(|s| *s == "get:nav").count();
    let nav_rms: Vec<&String> = snap.iter().filter(|s| s.starts_with("rm(3")).collect();
    assert_eq!(nav_gets, 1, "t4 one get");
    assert_eq!(nav_rms.len(), 2, "t4 two removes");
}

// P3.5: null app -> the app remove SKIPS (JS throws -- the B133
// divergence pin); the REST still runs (3 removes).
#[test]
fn t5_null_app_skip() {
    let log = state();
    let _out = clear_style_properties(|| None, || Some(2), || Some(3), {
        let l = log.clone();
        move |e: u64, p: &'static str| l.borrow_mut().push(format!("rm({}, {})", e, p))
    });
    let snap = log.borrow();
    let rms: Vec<&String> = snap.iter().filter(|s| s.starts_with("rm")).collect();
    assert_eq!(rms.len(), 3, "t5 three removes remain");
    assert!(
        !snap.iter().any(|s| s.starts_with("rm(1")),
        "t5 app remove skipped"
    );
}

// P3.6: null toast AND null nav -> only the app remove runs (1).
#[test]
fn t6_null_toast_and_nav() {
    let log = state();
    let _out = clear_style_properties(|| Some(1), || None, || None, {
        let l = log.clone();
        move |e: u64, p: &'static str| l.borrow_mut().push(format!("rm({}, {})", e, p))
    });
    let snap = log.borrow();
    assert_eq!(*snap, vec!["rm(1, transform)".to_string()], "t6 only app");
}

// P3.7: ALL null -> three gets, ZERO removes (the JS would throw
// at :397 -- probe P3.5; the port stays silent).
#[test]
fn t7_all_null_silent() {
    let log = state();
    let _out = clear_style_properties(
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("get:app".to_string());
                None
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("get:toast".to_string());
                None
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("get:nav".to_string());
                None
            }
        },
        {
            let l = log.clone();
            move |_e: u64, _p: &'static str| l.borrow_mut().push("rm".to_string())
        },
    );
    let snap = log.borrow();
    assert!(!snap.iter().any(|s| s.starts_with("rm")), "t7 no removes");
    assert_eq!(snap.len(), 3, "t7 three gets logged");
}
