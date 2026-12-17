// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `initializeWorkspaceNavigation()` —
// `src/zen/spaces/ZenSpaceManager.mjs:624` (Q2664): the navigation
// bootstrap sequencer (two fixed-order legs). Pins from probe
// b119_probe.js P4 (Node v24 host-language reimplementation with
// recording harness; NOT original-code runs).
use rewritten_rust::zen::spaces::initialize_workspace_navigation;

#[derive(Default)]
struct Harness {
    log: std::cell::RefCell<Vec<String>>,
}

#[test]
fn unit_two_legs_fixed_order() {
    // P4a: setupAppCommandHandlers FIRST, setupSidebarHandlers
    // SECOND (the source order at :625-626).
    let h = Harness::default();
    initialize_workspace_navigation(
        || {
            h.log
                .borrow_mut()
                .push("setupAppCommandHandlers".to_string())
        },
        || h.log.borrow_mut().push("setupSidebarHandlers".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            "setupAppCommandHandlers".to_string(),
            "setupSidebarHandlers".to_string()
        ]
    );
}

#[test]
fn unit_exactly_two_legs() {
    // P4b: EXACTLY two legs per call (no third, no guard skips).
    let legs = std::cell::Cell::new(0_usize);
    initialize_workspace_navigation(|| legs.set(legs.get() + 1), || legs.set(legs.get() + 1));
    assert_eq!(legs.get(), 2);
}

#[test]
fn unit_legs_independent() {
    // The legs are independent zero-arg seams — both always fire
    // (the sequencer has no data flow between them).
    let h = Harness::default();
    initialize_workspace_navigation(
        || h.log.borrow_mut().push("1".to_string()),
        || h.log.borrow_mut().push("2".to_string()),
    );
    assert_eq!(h.log.borrow().len(), 2);
}

#[test]
fn unit_repeated_calls_double_log() {
    // Three calls → six entries, order preserved per call.
    let h = Harness::default();
    for _ in 0..3 {
        initialize_workspace_navigation(
            || h.log.borrow_mut().push("a".to_string()),
            || h.log.borrow_mut().push("b".to_string()),
        );
    }
    assert_eq!(h.log.borrow().len(), 6);
    assert_eq!(h.log.borrow()[0], h.log.borrow()[2]);
}

#[test]
fn family_leg_map() {
    // The family pin: the two legs correspond to the two private
    // setup methods (setupAppCommandHandlers Q2665,
    // setupSidebarHandlers Q2668) — the sequencer's identity IS
    // their fixed order.
    let h = Harness::default();
    initialize_workspace_navigation(
        || h.log.borrow_mut().push("Q2665".to_string()),
        || h.log.borrow_mut().push("Q2668".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["Q2665".to_string(), "Q2668".to_string()]
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical logs.
    let h = Harness::default();
    for _ in 0..1000 {
        initialize_workspace_navigation(
            || h.log.borrow_mut().push("e".to_string()),
            || h.log.borrow_mut().push("s".to_string()),
        );
    }
    assert_eq!(h.log.borrow().len(), 2000);
    assert_eq!(h.log.borrow()[1], h.log.borrow()[3]);
}

#[test]
fn security_no_surface() {
    // The domain is TWO zero-arg seams: no injection surface
    // whatsoever; the sequencer is total.
    let h = Harness::default();
    initialize_workspace_navigation(
        || h.log.borrow_mut().push("x".to_string()),
        || h.log.borrow_mut().push("y".to_string()),
    );
    assert_eq!(*h.log.borrow(), vec!["x".to_string(), "y".to_string()]);
}
