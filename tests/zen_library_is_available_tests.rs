// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B237 (2026-12-27): backs queue Q1360 isAvailable --
// original src/zen/library/ZenLibrary.mjs:505 (the static getter
// `static get isAvailable()`). Ground truth: probe b237_probe.js
// 25/25 (pins P4.1-P4.6). Complexity 6 <= 20 -- the floor-7 test
// set (the GOAL section 3 rule); the pins fold 1:1 plus t6 (the
// short-circuit with the OPPOSITE hides value) + t7 (purity). The
// && SHORT-CIRCUIT is the key pin: pref false -> the hides leg
// NEVER runs (the lazy read mirrors the JS operand order). State:
// Rc<RefCell> leg logs (bind-first for EVERY closure capture --
// the E0597 lesson, b235/b236).
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::is_available;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P4.1: enabled && !hides -> TRUE; both legs ran.
#[test]
fn t1_true_case() {
    let log = state();
    let out = is_available(
        {
            let l = log.clone();
            move |id: &str| {
                l.borrow_mut().push(format!("pref({})", id));
                true
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("hides".to_string());
                false
            }
        },
    );
    assert!(out, "t1 true");
    let snap = log.borrow();
    assert_eq!(snap.len(), 2, "t1 both legs");
}

// P4.2: pref FALSE -> SHORT-CIRCUIT: the hides leg NEVER runs
// (the && operand order -- probe P4.2).
#[test]
fn t2_short_circuit() {
    let log = state();
    let out = is_available(
        {
            let l = log.clone();
            move |id: &str| {
                l.borrow_mut().push(format!("pref({})", id));
                false
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("hides".to_string());
                true
            }
        },
    );
    assert!(!out, "t2 false");
    let snap = log.borrow();
    assert!(!snap.iter().any(|s| s == "hides"), "t2 hides leg silent");
}

// P4.3: enabled && hides -> FALSE.
#[test]
fn t3_hides_case() {
    let log = state();
    let out = is_available(
        {
            let l = log.clone();
            move |_id: &str| {
                l.borrow_mut().push("pref".to_string());
                true
            }
        },
        || true,
    );
    assert!(!out, "t3 false");
}

// P4.4: the pref id is VERBATIM "zen.library.enabled" (:507).
#[test]
fn t4_verbatim_pref() {
    let log = state();
    let _out = is_available(
        {
            let l = log.clone();
            move |id: &str| {
                l.borrow_mut().push(format!("pref({})", id));
                true
            }
        },
        || false,
    );
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec!["pref(zen.library.enabled)".to_string()],
        "t4 verbatim id"
    );
}

// P4.5: the leg order -- pref BEFORE hides.
#[test]
fn t5_leg_order() {
    let log = state();
    let _out = is_available(
        {
            let l = log.clone();
            move |_id: &str| {
                l.borrow_mut().push("pref".to_string());
                true
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("hides".to_string());
                false
            }
        },
    );
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec!["pref".to_string(), "hides".to_string()],
        "t5 order"
    );
}

// P4.6: pref FALSE with hides TRUE -> still FALSE and the hides
// leg stays silent (the short-circuit does not depend on the
// hides value).
#[test]
fn t6_short_circuit_opposite_value() {
    let log = state();
    let out = is_available(
        {
            let l = log.clone();
            move |_id: &str| {
                l.borrow_mut().push("pref".to_string());
                false
            }
        },
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("hides".to_string());
                true
            }
        },
    );
    assert!(!out, "t6 false");
    let snap = log.borrow();
    assert!(!snap.iter().any(|s| s == "hides"), "t6 hides silent");
}

// P4.7: purity -- repeated calls give the same result (no hidden
// state; the static getter re-reads both ambients each time).
#[test]
fn t7_purity() {
    let call = || is_available(|_id: &str| true, || false);
    assert!(call(), "t7 first");
    assert!(call(), "t7 second");
}
