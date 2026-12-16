// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `init()` —
// `src/zen/glance/ZenGlanceManager.mjs:47` (Q1204): the bootstrap
// sequencer with four fixed-order legs. Pins from probe b117_probe.js
// P1 (Node v24 host-language reimplementation with recording
// harness; NOT original-code runs). Canonical path import: the flat
// re-export is deliberately withheld (mods-collision, B089
// precedent — see `src/zen/glance/mod.rs`).
use rewritten_rust::zen::glance::manager_lifecycle::init;
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_four_legs_fixed_order() {
    // P1a: setupEventListeners, setupPreferences, setupObservers,
    // insertIntoContextMenu — the source order at :48-51.
    let h = Harness::default();
    init(
        || h.log.borrow_mut().push("setupEventListeners".to_string()),
        || h.log.borrow_mut().push("setupPreferences".to_string()),
        || h.log.borrow_mut().push("setupObservers".to_string()),
        || h.log.borrow_mut().push("insertIntoContextMenu".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            "setupEventListeners".to_string(),
            "setupPreferences".to_string(),
            "setupObservers".to_string(),
            "insertIntoContextMenu".to_string()
        ]
    );
}

#[test]
fn unit_exactly_four_legs() {
    // P1b: EXACTLY four legs per call (no fifth, no guard skips).
    let legs = std::cell::Cell::new(0_usize);
    init(
        || legs.set(legs.get() + 1),
        || legs.set(legs.get() + 1),
        || legs.set(legs.get() + 1),
        || legs.set(legs.get() + 1),
    );
    assert_eq!(legs.get(), 4);
}

#[test]
fn unit_legs_independent() {
    // The legs are independent zero-arg seams — every leg fires
    // (the sequencer has no data flow between them).
    let h = Harness::default();
    init(
        || h.log.borrow_mut().push("1".to_string()),
        || h.log.borrow_mut().push("2".to_string()),
        || h.log.borrow_mut().push("3".to_string()),
        || h.log.borrow_mut().push("4".to_string()),
    );
    assert_eq!(h.log.borrow().len(), 4);
}

#[test]
fn unit_repeated_calls_triple_log() {
    // Three calls → twelve entries, order preserved per call.
    let h = Harness::default();
    for _ in 0..3 {
        init(
            || h.log.borrow_mut().push("1".to_string()),
            || h.log.borrow_mut().push("2".to_string()),
            || h.log.borrow_mut().push("3".to_string()),
            || h.log.borrow_mut().push("4".to_string()),
        );
    }
    assert_eq!(h.log.borrow().len(), 12);
    assert_eq!(h.log.borrow()[0], h.log.borrow()[4]);
}

#[test]
fn family_bootstrap_leg_map() {
    // The family pin: the four legs correspond to the four private
    // setup methods of the manager (setupEventListeners Q1205,
    // setupPreferences Q1210, setupObservers Q1211,
    // insertIntoContextMenu Q1212) — the sequencer's identity IS
    // their fixed order.
    let fired = std::cell::RefCell::new(Vec::new());
    init(
        || fired.borrow_mut().push("Q1205"),
        || fired.borrow_mut().push("Q1210"),
        || fired.borrow_mut().push("Q1211"),
        || fired.borrow_mut().push("Q1212"),
    );
    assert_eq!(*fired.borrow(), vec!["Q1205", "Q1210", "Q1211", "Q1212"]);
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical logs.
    let h = Harness::default();
    for _ in 0..1000 {
        init(
            || h.log.borrow_mut().push("e".to_string()),
            || h.log.borrow_mut().push("p".to_string()),
            || h.log.borrow_mut().push("o".to_string()),
            || h.log.borrow_mut().push("c".to_string()),
        );
    }
    assert_eq!(h.log.borrow().len(), 4000);
    assert_eq!(h.log.borrow()[3], h.log.borrow()[7]);
}

#[test]
fn security_no_surface() {
    // The domain is FOUR zero-arg seams: no injection surface
    // whatsoever; the sequencer is total.
    let h = Harness::default();
    init(
        || h.log.borrow_mut().push("a".to_string()),
        || h.log.borrow_mut().push("b".to_string()),
        || h.log.borrow_mut().push("c".to_string()),
        || h.log.borrow_mut().push("d".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            "a".to_string(),
            "b".to_string(),
            "c".to_string(),
            "d".to_string()
        ]
    );
}
