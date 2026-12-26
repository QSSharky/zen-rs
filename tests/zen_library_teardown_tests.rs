// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B238 (2026-12-27): backs queue Q1384 teardown --
// original src/zen/library/ZenLibrary.mjs:966 (the private
// `#teardown()`). Ground truth: probe b238_probe.js 27/27 (pins
// P4.1-P4.8). Complexity 8 <= 20 -- the floor-7 test set (the
// GOAL section 3 rule); the pins fold 1:1 with t6 (the carrier +
// the activeTab verbatim) and t7 (the observer-0 rides -- no
// presence guard). The leg order is the key pin: observer ->
// cleanup -> cancelIdle -> replace. State: Rc<RefCell> leg logs
// (bind-first for EVERY closure capture -- the E0597 lesson,
// b235/b236/b237).
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::teardown;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P4.1: the legs fire in source order: observer -> cleanup ->
// cancelIdle -> replace; the carrier (false, [activeTab]).
#[test]
fn t1_full_sequence() {
    let log = state();
    let out = teardown(
        4,
        {
            let l = log.clone();
            move |h: u64, t: &str| {
                l.borrow_mut().push(format!("observer({},{})", h, t));
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("cleanup".to_string());
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("cancelIdle".to_string());
            }
        },
        "tab-7",
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("get_content".to_string());
                Some(5)
            }
        },
        {
            let l = log.clone();
            move |h: u64| {
                l.borrow_mut().push(format!("replace({})", h));
            }
        },
    );
    assert_eq!(out, (false, vec!["tab-7".to_string()]), "t1 carrier");
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec![
            "observer(4,zen.library.hidden-tabs)".to_string(),
            "cleanup".to_string(),
            "cancelIdle".to_string(),
            "get_content".to_string(),
            "replace(5)".to_string(),
        ],
        "t1 order"
    );
}

// P4.2: the pref literal VERBATIM "zen.library.hidden-tabs" (:38
// -- the hidden_tabs in-file precedent) + the observer handle.
#[test]
fn t2_pref_verbatim() {
    let log = state();
    let _out = teardown(
        4,
        {
            let l = log.clone();
            move |_h: u64, t: &str| {
                l.borrow_mut().push(t.to_string());
            }
        },
        || {},
        || {},
        "tab-1",
        || None,
        |_h: u64| {},
    );
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec!["zen.library.hidden-tabs".to_string()],
        "t2 verbatim"
    );
}

// P4.3: cleanup once + cancelIdle once (the B237 port seam).
#[test]
fn t3_seams_once() {
    let log = state();
    let _out = teardown(
        4,
        |_h: u64, _t: &str| {},
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("cleanup".to_string());
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("cancelIdle".to_string());
            }
        },
        "tab-1",
        || None,
        |_h: u64| {},
    );
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec!["cleanup".to_string(), "cancelIdle".to_string()],
        "t3 once each"
    );
}

// P4.4: content Some -> replace_children runs.
#[test]
fn t4_content_replaces() {
    let log = state();
    let _out = teardown(
        4,
        |_h: u64, _t: &str| {},
        || {},
        || {},
        "tab-1",
        || Some(5),
        {
            let l = log.clone();
            move |h: u64| {
                l.borrow_mut().push(format!("replace({})", h));
            }
        },
    );
    let snap = log.borrow();
    assert_eq!(*snap, vec!["replace(5)".to_string()], "t4 replace");
}

// P4.5: content NULL -> replace SKIPPED (the ?. is genuinely
// optional in JS -- no divergence, unlike the clear case).
#[test]
fn t5_content_null_skips() {
    let log = state();
    let _out = teardown(4, |_h: u64, _t: &str| {}, || {}, || {}, "tab-1", || None, {
        let l = log.clone();
        move |_h: u64| {
            l.borrow_mut().push("replace".to_string());
        }
    });
    assert!(log.borrow().is_empty(), "t5 replace silent");
}

// P4.6+P4.7: the carrier (false, [activeTab]) -- the mounted
// single element rides VERBATIM (the Set shape host-side).
#[test]
fn t6_carrier_active_tab() {
    let out = teardown(
        4,
        |_h: u64, _t: &str| {},
        || {},
        || {},
        "zen-library-tab-42",
        || None,
        |_h: u64| {},
    );
    assert_eq!(
        out,
        (false, vec!["zen-library-tab-42".to_string()]),
        "t6 carrier"
    );
}

// P4.8: the observer handle 0 RIDES (no presence guard -- the
// field is always an object).
#[test]
fn t7_observer_zero_rides() {
    let log = state();
    let _out = teardown(
        0,
        {
            let l = log.clone();
            move |h: u64, _t: &str| {
                l.borrow_mut().push(format!("observer({})", h));
            }
        },
        || {},
        || {},
        "tab-1",
        || None,
        |_h: u64| {},
    );
    let snap = log.borrow();
    assert_eq!(*snap, vec!["observer(0)".to_string()], "t7 zero rides");
}
