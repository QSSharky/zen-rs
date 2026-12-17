// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `finishedAnimating(group)` —
// `src/zen/folders/ZenFolders.mjs:583` (Q1138): the
// animation-complete announcer (the CustomEvent construction
// with the VERBATIM name "TabGroupAnimationComplete" + the
// bubbles:true option, THEN the dispatch on the group).
// Family import: on_tab_group_collapse (Q1132 — the B140
// handler whose finishedAnimating seam IS this port; the B128
// family-pair scheme closes the loop). Pins from probe
// b141_probe.js P1/P5/P6/P7 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenFolders.mjs:583 — the queue row Q1138 (exact line, no
// ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::{finished_animating, on_tab_group_collapse};

/// Run the port; the record lands in `log`.
fn run(group: u64, log: &Rc<RefCell<Vec<String>>>) {
    let log_c = Rc::clone(log);
    let log_d = Rc::clone(log);
    finished_animating(
        group,
        move |name, bubbles| {
            log_c
                .borrow_mut()
                .push(format!("construct:{name}:{bubbles}"));
            900 // event handle (host-resolved)
        },
        move |g, event| {
            log_d.borrow_mut().push(format!("dispatch:{g}:{event}"));
        },
    );
}

/// Independent reference (ZenFolders.mjs:584-586): the
/// construct-then-dispatch sequence.
fn reference(group: u64) -> Vec<String> {
    vec![
        "construct:TabGroupAnimationComplete:true".to_string(),
        format!("dispatch:{group}:900"),
    ]
}

#[test]
fn unit_sequence_construct_then_dispatch() {
    // P1a: the construction FIRST, the dispatch SECOND.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(30, &log);
    assert_eq!(log.borrow().clone(), reference(30));
}

#[test]
fn unit_event_name_verbatim() {
    // P1b: the VERBATIM event name.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(30, &log);
    assert_eq!(log.borrow()[0], "construct:TabGroupAnimationComplete:true");
}

#[test]
fn unit_bubbles_literal_true() {
    // P1c: the options literal bubbles: true.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(30, &log);
    assert!(log.borrow()[0].ends_with(":true"));
}

#[test]
fn unit_dispatch_receives_the_constructed_event() {
    // The dispatch carries the group handle AND the event
    // handle from the construction (identity chain).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(77, &log);
    assert_eq!(log.borrow()[1], "dispatch:77:900");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The group matrix against the independent reference.
    for group in [1_u64, 30, 77, u64::MAX] {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(group, &log);
        assert_eq!(log.borrow().clone(), reference(group), "group={group}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P5: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(30, &log);
        assert_eq!(log.borrow().clone(), reference(30), "i={i}");
    }
}

#[test]
fn security_name_fixed_handles_opaque() {
    // P6a/P6b: the event name + bubbles are FIXED literals (the
    // port owns them); the group/event handles are OPAQUE
    // (u64::MAX travels verbatim).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(u64::MAX, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "construct:TabGroupAnimationComplete:true".to_string(),
            format!("dispatch:{}:900", u64::MAX)
        ]
    );
}

#[test]
fn family_link_b140_handler_seam() {
    // P7a: the B140 handler (on_tab_group_collapse) calls the
    // finishedAnimating seam — this port IS that seam: wiring
    // the real port into the handler proves the composition.
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_a = Rc::clone(&log);
    let log_f = Rc::clone(&log);
    on_tab_group_collapse(
        30,
        |_| true,
        move |_| {
            log_a.borrow_mut().push("animateCollapse:30".to_string());
        },
        move |group| {
            // the REAL finished_animating port as the seam:
            let log_c = Rc::clone(&log_f);
            let log_d = Rc::clone(&log_f);
            finished_animating(
                group,
                move |name, bubbles| {
                    log_c
                        .borrow_mut()
                        .push(format!("construct:{name}:{bubbles}"));
                    900
                },
                move |g, event| {
                    log_d.borrow_mut().push(format!("dispatch:{g}:{event}"));
                },
            );
        },
    );
    assert_eq!(
        log.borrow().clone(),
        vec![
            "animateCollapse:30".to_string(),
            "construct:TabGroupAnimationComplete:true".to_string(),
            "dispatch:30:900".to_string()
        ]
    );
}
