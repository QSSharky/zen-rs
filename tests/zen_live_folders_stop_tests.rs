// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::live_folders::stop;

// Pins from probe b411_probe.js S1–S3 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenLiveFolder.sys.mjs:67 — the queue row Q1829 (exact line, no
// ranges). This is the B410 `observe` stop-seam counterpart (the
// manager-side observer calls stop per folder). The `#task` handle
// rides HOST-SIDE (the refresh doc): the seam `Option<&dyn Fn()>`
// mirrors the JS null-gate.

#[test]
fn unit_some_task_disarms_once() {
    // JS :68-70 — the task present → disarm ×1 (S1).
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_disarm = Rc::clone(&log);
    let disarm = move || log_disarm.borrow_mut().push("disarm".to_owned());
    stop(Some(&disarm));
    assert_eq!(*log.borrow(), vec!["disarm".to_owned()]);
}

#[test]
fn unit_none_task_gated_no_panic() {
    // JS :68 — the null gate: None (= null task) → 0 calls, NO throw
    // (S2 — the refresh asymmetry: refresh does NOT gate — R5 quirk).
    stop(None);
}

#[test]
fn behavioral_repeated_some_disarms_per_call() {
    // S3 — stop() called N times → disarm N times (the gate is per-
    // call; no latching state).
    let log = Rc::new(RefCell::new(Vec::new()));
    for _ in 0..3 {
        let log_disarm = Rc::clone(&log);
        let disarm = move || log_disarm.borrow_mut().push("disarm".to_owned());
        stop(Some(&disarm));
    }
    assert_eq!(log.borrow().len(), 3);
}

#[test]
fn behavioral_mixed_sequence_counts() {
    // Some, None, Some → exactly 2 disarms (the gate per leg).
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_a = Rc::clone(&log);
    let disarm_a = move || log_a.borrow_mut().push("disarm".to_owned());
    stop(Some(&disarm_a));
    stop(None);
    let log_b = Rc::clone(&log);
    let disarm_b = move || log_b.borrow_mut().push("disarm".to_owned());
    stop(Some(&disarm_b));
    assert_eq!(log.borrow().len(), 2);
}

#[test]
fn unit_gate_is_option_not_bool() {
    // The facts-in contract: the JS `if (this.#task)` null-gate rides
    // Option<&dyn Fn()> — None = the absent handle (the gate leg),
    // Some = the bound disarm method (the call leg). This test pins
    // the Some-leg closure INVOCATION (the port calls the seam, does
    // not merely inspect it).
    let calls = Rc::new(RefCell::new(0usize));
    let calls_count = Rc::clone(&calls);
    let disarm = move || {
        *calls_count.borrow_mut() += 1;
    };
    stop(Some(&disarm));
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn purity_repeated_none_stays_silent() {
    // The None leg has NO observable effect — repeated calls stay
    // silent (no panic, no output — the S2 count leg).
    for _ in 0..5 {
        stop(None);
    }
}

#[test]
fn security_no_side_effects_beyond_seam() {
    // The port performs NOTHING beyond the single gated seam call
    // (the count pin — S1/S3 leg).
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_a = Rc::clone(&log);
    let disarm_a = move || log_a.borrow_mut().push("disarm".to_owned());
    stop(Some(&disarm_a));
    let log_b = Rc::clone(&log);
    let disarm_b = move || log_b.borrow_mut().push("disarm".to_owned());
    stop(Some(&disarm_b));
    stop(None);
    assert_eq!(
        *log.borrow(),
        vec!["disarm".to_owned(), "disarm".to_owned()]
    );
}
