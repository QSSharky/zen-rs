// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `static close()` —
// `src/zen/library/ZenLibrary.mjs:622-627` (Q1365 — size 6):
// the instance-guarded close. Citation: ZenLibrary.mjs:622 —
// the queue row Q1365 (own line, exact, no range). Pins from
// probe b323_probe.js (54/54 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::library::zen_library::close;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_null_instance_silent() {
    // CL1: lib absent (None) — the guard holds; NO leg fires.
    let fired = RefCell::new(0usize);
    close(None, |_: f64| *fired.borrow_mut() += 1);
    assert_eq!(*fired.borrow(), 0);
}

#[test]
fn unit_nonzero_fires_once() {
    // CL2: lib present (handle 7) — animate(0) EXACTLY once.
    let seen = RefCell::new(Vec::<f64>::new());
    close(Some(7), |v: f64| seen.borrow_mut().push(v));
    assert_eq!(seen.borrow().len(), 1);
}

#[test]
fn unit_fired_value_plus_zero() {
    // CL2b: the value is EXACTLY +0 (Object.is).
    let seen = RefCell::new(Vec::<f64>::new());
    close(Some(7), |v: f64| seen.borrow_mut().push(v));
    let vals = seen.borrow();
    assert_eq!(vals[0], 0.0);
    assert!(!vals[0].is_sign_negative());
}

#[test]
fn unit_zero_handle_falsy_silent() {
    // CL3: lib = 0 — FALSY — the guard HOLDS (the B320 DA4
    // truthiness precedent — 0 never fires).
    let fired = RefCell::new(0usize);
    close(Some(0), |_: f64| *fired.borrow_mut() += 1);
    assert_eq!(*fired.borrow(), 0);
}

#[test]
fn unit_smallest_truthy_handle_fires() {
    // CL2 chain: handle 1 — the SMALLEST truthy — fires.
    let fired = RefCell::new(0usize);
    close(Some(1), |_: f64| *fired.borrow_mut() += 1);
    assert_eq!(*fired.borrow(), 1);
}

#[test]
fn unit_max_handle_fires() {
    // CL2 chain: u64::MAX fires (the domain is total).
    let fired = RefCell::new(0usize);
    close(Some(u64::MAX), |_: f64| *fired.borrow_mut() += 1);
    assert_eq!(*fired.borrow(), 1);
}

#[test]
fn unit_purity_x1000() {
    // CL4: the guard is PURE per input — 1000 alternating runs.
    for i in 0..1000 {
        let fired = RefCell::new(0usize);
        close(None, |_: f64| *fired.borrow_mut() += 1);
        assert_eq!(*fired.borrow(), 0);
        if i % 2 == 0 {
            close(Some(3), |_: f64| *fired.borrow_mut() += 1);
            assert_eq!(*fired.borrow(), 1);
        }
    }
}
