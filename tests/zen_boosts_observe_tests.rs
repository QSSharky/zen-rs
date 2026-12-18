// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `observe(subject, topic)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:44` (Q0524 — size
// 10): the two-literal topic dispatch + the silent fall-through.
// NAME COLLISION: the canonical `observe` is flat-exported by
// zen::mods — this binary imports the FULL module path (the
// store_path / glance-observe precedent). Citation:
// ZenBoostsManager.sys.mjs:44 — the queue row Q0524 (own line,
// exact, no range). Pins from probe b241_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::manager_ops::observe;
use std::cell::RefCell;

fn run_obs(order: &RefCell<Vec<String>>, subject: u64, topic: &str) {
    observe(
        subject,
        topic,
        |subj| {
            order.borrow_mut().push(format!("apply:{subj}"));
        },
        || {
            order.borrow_mut().push("sync".to_string());
        },
    );
}

fn reference_obs(order: &RefCell<Vec<String>>, subject: u64, topic: &str) {
    // Independent test reference for the original body
    // (ZenBoostsManager.sys.mjs:44-53): the switch on the TWO
    // literals; NO default — silent fall-through.
    if topic == "zen-boost-applied" {
        order.borrow_mut().push(format!("apply:{subject}"));
    } else if topic == "zen-space-gradient-update" {
        order.borrow_mut().push("sync".to_string());
    }
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (topic
    // matrix: both literals + unknown + empty).
    let cases: [(u64, &str); 5] = [
        (42, "zen-boost-applied"),
        (42, "zen-space-gradient-update"),
        (42, "zen-unknown-topic"),
        (0, "zen-boost-applied"),
        (7, ""),
    ];
    for (subject, topic) in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_obs(&port, subject, topic);
        reference_obs(&reference, subject, topic);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn apply_literal_dispatch() {
    // The «zen-boost-applied» literal — the apply leg with the
    // subject (probe P1 apply witness).
    let order = RefCell::new(Vec::new());
    run_obs(&order, 42, "zen-boost-applied");
    assert_eq!(*order.borrow(), vec!["apply:42".to_string()]);
}

#[test]
fn sync_literal_dispatch() {
    // The «zen-space-gradient-update» literal — the sync leg
    // (probe P1 sync witness).
    let order = RefCell::new(Vec::new());
    run_obs(&order, 42, "zen-space-gradient-update");
    assert_eq!(*order.borrow(), vec!["sync".to_string()]);
}

#[test]
fn unknown_topic_silent() {
    // The unknown topic — NO default arm: SILENT fall-through
    // (0 legs; probe P1 fallthrough witness).
    let order = RefCell::new(Vec::new());
    run_obs(&order, 42, "zen-unknown-topic");
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn subject_verbatim() {
    // The subject rides the apply leg VERBATIM (u64::MAX — the
    // plain-value passthrough).
    let order = RefCell::new(Vec::new());
    run_obs(&order, u64::MAX, "zen-boost-applied");
    assert_eq!(order.borrow()[0], format!("apply:{}", u64::MAX));
}

#[test]
fn literal_leg_counts() {
    // The counts: dispatch 1; dispatch 1; unknown 0.
    let apply = RefCell::new(Vec::new());
    run_obs(&apply, 1, "zen-boost-applied");
    assert_eq!(apply.borrow().len(), 1);
    let sync = RefCell::new(Vec::new());
    run_obs(&sync, 1, "zen-space-gradient-update");
    assert_eq!(sync.borrow().len(), 1);
    let unknown = RefCell::new(Vec::new());
    run_obs(&unknown, 1, "other");
    assert_eq!(unknown.borrow().len(), 0);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the dispatch stable (no drift).
    for i in 0..1000u64 {
        let topic = if i % 3 == 0 {
            "zen-boost-applied"
        } else if i % 3 == 1 {
            "zen-space-gradient-update"
        } else {
            "other"
        };
        let order = RefCell::new(Vec::new());
        run_obs(&order, i, topic);
        let expected = if i % 3 == 2 { 0 } else { 1 };
        assert_eq!(order.borrow().len(), expected, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX subject + a 4096-char unknown topic — the
    // extremes flow (the unknown topic stays silent).
    let long = "z".repeat(4096);
    let order = RefCell::new(Vec::new());
    run_obs(&order, u64::MAX, &long);
    assert_eq!(order.borrow().len(), 0);
    let order2 = RefCell::new(Vec::new());
    run_obs(&order2, u64::MAX, "zen-boost-applied");
    assert_eq!(order2.borrow()[0], format!("apply:{}", u64::MAX));
}
