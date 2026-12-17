// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `back()` —
// `src/zen/welcome/ZenWelcome.mjs:283` (Q3155): the page BACK
// (the INCLUSIVE guard `this.#index <= 0` returns WITHOUT the
// show call — QUIRK: index 0 ALSO returns; otherwise the show
// seam with direction -1). Family import: next (Q3154 — the
// pair; the B128 family-pair scheme). Pins from probe
// b138_probe.js P4/P5/P6/P7 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenWelcome.mjs:283 — the queue row Q3155 (exact line, no
// ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::welcome::{back, next};

/// Run the port; the record lands in `log`.
fn run(index: i32, log: &Rc<RefCell<Vec<String>>>) {
    let log_s = Rc::clone(log);
    back(index, move |index, direction| {
        log_s.borrow_mut().push(format!("show:{index}:{direction}"));
    });
}

/// Independent reference (ZenWelcome.mjs:284-288) — the
/// guard-then-call formulation: the show fires ONLY for index > 0
/// (STRICTLY), with (index-1, -1).
fn reference(index: i32) -> Vec<String> {
    if index > 0 {
        vec![format!("show:{}:-1", index - 1)]
    } else {
        Vec::new()
    }
}

#[test]
fn unit_positive_shows() {
    // P4a: index 3 -> show(2, -1).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(3, &log);
    assert_eq!(log.borrow().clone(), vec!["show:2:-1"]);
}

#[test]
fn unit_zero_guard_inclusive() {
    // P4b/P4d: QUIRK — the guard is INCLUSIVE (<= 0): index 0
    // returns WITHOUT the show call (NOT just negative indices).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(0, &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_negative_guard() {
    // P4c: the negative index — the guard returns.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(-2, &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_direction_minus_one_verbatim() {
    // P4e: the direction literal -1 (the pair's opposite of
    // next's +1).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(7, &log);
    assert!(log.borrow().iter().any(|e| e == "show:6:-1"));
}

#[test]
fn unit_boundary_index_one() {
    // Edge: index 1 PASSES the guard (1 > 0) -> show(0, -1) —
    // the show receives the ZERO index (the first page).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(1, &log);
    assert_eq!(log.borrow().clone(), vec!["show:0:-1"]);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The index matrix against the independent guard reference.
    for index in [i32::MIN / 2, -1000, -1, 0, 1, 2, 1000, 1_000_000] {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(index, &log);
        assert_eq!(log.borrow().clone(), reference(index), "index={index}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P5: 1000 calls — the identical record each time (both
    // guard sides).
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(3, &log);
        assert_eq!(log.borrow().clone(), vec!["show:2:-1"], "i={i}");
        let log = Rc::new(RefCell::new(Vec::new()));
        run(0, &log);
        assert!(log.borrow().is_empty(), "i={i}");
    }
}

#[test]
fn security_index_is_the_only_arithmetic() {
    // P6b: the index arithmetic (index-1) is the pinned
    // behavior; NO handle domain exists here (the show seam
    // receives pure index math + the direction literal).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(1_000_000, &log);
    assert_eq!(log.borrow().clone(), vec!["show:999999:-1"]);
}

#[test]
fn family_link_next_pair_asymmetry() {
    // P7a: the next<->back pair — SAME show seam, OPPOSITE
    // directions (+1/-1); the ASYMMETRY (guard): back at index 0
    // is SILENT, next at index 0 fires show(1, 1) — the guard
    // belongs to back ONLY.
    let log_b = Rc::new(RefCell::new(Vec::new()));
    run(0, &log_b);
    assert!(log_b.borrow().is_empty());
    let log_n = Rc::new(RefCell::new(Vec::new()));
    let log_s = Rc::clone(&log_n);
    next(&[10], 0, 77, None, move |index, direction| {
        log_s.borrow_mut().push(format!("show:{index}:{direction}"));
    });
    assert_eq!(log_n.borrow().clone(), vec!["show:1:1"]);
}
