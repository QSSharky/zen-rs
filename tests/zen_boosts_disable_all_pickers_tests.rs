// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `disableAllPickers()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:636` (Q0474 — size 4):
// `Services.obs.notifyObservers(null, "zen-boosts-disable-zap");
// Services.obs.notifyObservers(null, "zen-boosts-disable-picker");`
// — TWO notify legs, order zap BEFORE picker. Citation:
// ZenBoostsEditor.mjs:636 — the queue row Q0474 (own line, exact,
// no range). Pins from probe b207_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::disable_all_pickers;
use std::cell::RefCell;

/// The IN-TEST reference — an independent two-leg model.
fn ref_disable(seen: &mut Vec<(Option<u64>, String)>) {
    // JS: notifyObservers(null, "zen-boosts-disable-zap");
    seen.push((None, "zen-boosts-disable-zap".to_string()));
    // JS: notifyObservers(null, "zen-boosts-disable-picker");
    seen.push((None, "zen-boosts-disable-picker".to_string()));
}

#[test]
fn unit_topics_verbatim_in_order() {
    // P1: the TWO VERBATIM topics reach the seam in the JS order
    // (zap FIRST, picker SECOND — exact suffixes).
    let seen = RefCell::new(Vec::new());
    disable_all_pickers(|subject, topic| {
        seen.borrow_mut().push((subject, topic.to_string()));
    });
    assert_eq!(
        *seen.borrow(),
        vec![
            (None, "zen-boosts-disable-zap".to_string()),
            (None, "zen-boosts-disable-picker".to_string())
        ]
    );
}

#[test]
fn unit_order_zap_before_picker() {
    // P1 order witness: at the SECOND call the first topic was
    // already delivered (the counters interleave in order).
    let first_done = std::cell::Cell::new(false);
    let second_at = std::cell::Cell::new(-1);
    disable_all_pickers(|_, topic| {
        if topic == "zen-boosts-disable-zap" {
            first_done.set(true);
        } else if first_done.get() {
            second_at.set(0);
        } else {
            second_at.set(1);
        }
    });
    assert_eq!(second_at.get(), 0);
}

#[test]
fn unit_subjects_none_both_legs() {
    // The subject is the literal NULL on BOTH legs (the seam
    // receives None — the kill_other_editor_instances shape).
    let subjects = RefCell::new(Vec::new());
    disable_all_pickers(|subject, _| subjects.borrow_mut().push(subject));
    assert_eq!(*subjects.borrow(), vec![None, None]);
}

#[test]
fn unit_each_leg_exactly_once() {
    // One call in — two notify legs out (no duplication, no retry).
    let calls = std::cell::Cell::new(0);
    disable_all_pickers(|_, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 2);
}

#[test]
fn unit_topics_distinct() {
    // The two topics differ (shared prefix "zen-boosts-disable-",
    // different suffixes — no duplicate broadcast).
    let topics = RefCell::new(Vec::new());
    disable_all_pickers(|_, t| topics.borrow_mut().push(t.to_string()));
    assert_ne!(topics.borrow()[0], topics.borrow()[1]);
}

#[test]
fn unit_repeated_calls_stable() {
    // The port carries no state — repeated calls deliver the same
    // two legs in the same order.
    for _ in 0..3 {
        let seen = RefCell::new(Vec::new());
        disable_all_pickers(|subject, topic| {
            seen.borrow_mut().push((subject, topic.to_string()));
        });
        assert_eq!(seen.borrow().len(), 2);
        assert_eq!(seen.borrow()[0].1, "zen-boosts-disable-zap");
    }
}

#[test]
fn unit_security_no_input_surface_no_panic() {
    // Security pin: the method takes NOTHING — the port has no
    // input surface to abuse; every invocation is identical.
    let calls = std::cell::Cell::new(0);
    for _ in 0..100 {
        disable_all_pickers(|_, _| calls.set(calls.get() + 1));
    }
    assert_eq!(calls.get(), 200);
}

#[test]
fn family_pair_notify_shape() {
    // Family pin: the observer-broadcast family WITHIN the boosts
    // editor — kill_other_editor_instances (B169) carries ONE leg
    // (None + «zen-boosts-kill-editor»); this port carries TWO legs
    // (same seam shape — witness: both deliver (Option<u64>, &str)
    // pairs with a None subject).
    let kill_seen = RefCell::new(Vec::new());
    rewritten_rust::zen::boosts::kill_other_editor_instances(|subject, topic| {
        kill_seen.borrow_mut().push((subject, topic.to_string()));
    });
    assert_eq!(
        kill_seen.borrow()[0],
        (None, "zen-boosts-kill-editor".to_string())
    );
    let seen = RefCell::new(Vec::new());
    disable_all_pickers(|subject, topic| seen.borrow_mut().push((subject, topic.to_string())));
    assert_eq!(seen.borrow().len(), 2);
    assert!(seen.borrow().iter().all(|(s, _)| s.is_none()));
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect = Vec::new();
        ref_disable(&mut expect);
        let seen = RefCell::new(Vec::new());
        disable_all_pickers(|subject, topic| seen.borrow_mut().push((subject, topic.to_string())));
        assert_eq!(*seen.borrow(), expect, "case {i}");
    }
}
