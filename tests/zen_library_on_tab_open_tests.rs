// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onTabOpen()` —
// `src/zen/library/ZenLibrary.mjs:975-979` (Q1385 — size 5):
// the tab-open guard (the double bool gate + the static
// animateProgress call). Citation: ZenLibrary.mjs:975 — the
// queue row Q1385 (own line, exact, no range). Pins from probe
// b323_probe.js (54/54 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::library::zen_library::on_tab_open;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_open_not_keeping_fires() {
    // OT1: isOpen + not keepingOpen — animate(0) fires.
    let seen = RefCell::new(Vec::<f64>::new());
    on_tab_open(true, false, |v: f64| seen.borrow_mut().push(v));
    assert_eq!(seen.borrow().len(), 1);
}

#[test]
fn unit_closed_silent() {
    // OT2: isOpen=false — the guard holds; NO leg fires.
    let fired = RefCell::new(0usize);
    on_tab_open(false, false, |_: f64| *fired.borrow_mut() += 1);
    assert_eq!(*fired.borrow(), 0);
}

#[test]
fn unit_keeping_open_silent() {
    // OT3: keepingOpen=true — the guard HOLDS (the open-from-
    // inside exception); NO leg fires.
    let fired = RefCell::new(0usize);
    on_tab_open(true, true, |_: f64| *fired.borrow_mut() += 1);
    assert_eq!(*fired.borrow(), 0);
}

#[test]
fn unit_fired_value_plus_zero() {
    // OT1 chain: the value is EXACTLY +0 (Object.is).
    let seen = RefCell::new(Vec::<f64>::new());
    on_tab_open(true, false, |v: f64| seen.borrow_mut().push(v));
    let vals = seen.borrow();
    assert_eq!(vals[0], 0.0);
    assert!(!vals[0].is_sign_negative());
}

#[test]
fn unit_leg_once_per_open() {
    // OT1 chain: EXACTLY once per guard-open; the closed call
    // adds nothing.
    let fired = RefCell::new(0usize);
    on_tab_open(true, false, |_: f64| *fired.borrow_mut() += 1);
    on_tab_open(false, false, |_: f64| *fired.borrow_mut() += 1);
    assert_eq!(*fired.borrow(), 1);
}

#[test]
fn unit_both_flags_true_silent() {
    // OT3 chain: open AND keeping — still silent (the ! gate).
    let fired = RefCell::new(0usize);
    on_tab_open(true, true, |_: f64| *fired.borrow_mut() += 1);
    assert_eq!(*fired.borrow(), 0);
}

#[test]
fn unit_purity_x1000() {
    // OT4: the guard is PURE — 1000 alternating runs.
    for _ in 0..1000 {
        let fired = RefCell::new(0usize);
        on_tab_open(true, false, |_: f64| *fired.borrow_mut() += 1);
        assert_eq!(*fired.borrow(), 1);
        on_tab_open(true, true, |_: f64| *fired.borrow_mut() += 1);
        assert_eq!(*fired.borrow(), 1);
    }
}
