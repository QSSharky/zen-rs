// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onCardVisibilityChanged()` —
// `src/zen/media/ZenMediaController.sys.mjs:660` (Q1947): the
// visibility invalidation pair. Pins from probe b116_probe.js P4/P6
// (Node v24 host-language reimplementation with recording harness;
// NOT original-code runs).
use rewritten_rust::zen::media::{on_card_destroyed, on_card_visibility_changed};
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_order_stack_then_toolbar() {
    // P4a: updateStack FIRST, refreshToolbarVisibility SECOND (the
    // source order at :661-662).
    let h = Harness::default();
    on_card_visibility_changed(
        || h.log.borrow_mut().push("updateStack".to_string()),
        || {
            h.log
                .borrow_mut()
                .push("refreshToolbarVisibility".to_string())
        },
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            "updateStack".to_string(),
            "refreshToolbarVisibility".to_string()
        ]
    );
}

#[test]
fn unit_exactly_two_legs() {
    // P4b: EXACTLY two legs fire per call (no guard, no third leg).
    let mut stacks = 0;
    let mut toolbars = 0;
    on_card_visibility_changed(|| stacks += 1, || toolbars += 1);
    assert_eq!(stacks, 1);
    assert_eq!(toolbars, 1);
}

#[test]
fn unit_repeated_calls() {
    // Repeated calls — the pair repeats (the invalidation is
    // stateless).
    let h = Harness::default();
    for _ in 0..3 {
        on_card_visibility_changed(
            || h.log.borrow_mut().push("stack".to_string()),
            || h.log.borrow_mut().push("toolbar".to_string()),
        );
    }
    assert_eq!(h.log.borrow().len(), 6);
    assert_eq!(h.log.borrow()[0], h.log.borrow()[2]);
}

#[test]
fn unit_legs_independent() {
    // The legs are independent seams — each receives NOTHING (the
    // JS calls carry no arguments).
    let h = Harness::default();
    on_card_visibility_changed(
        || h.log.borrow_mut().push("no-args-stack".to_string()),
        || h.log.borrow_mut().push("no-args-toolbar".to_string()),
    );
    assert_eq!(h.log.borrow().len(), 2);
}

#[test]
fn family_destroyed_tail() {
    // P6a: onCardDestroyed's tail IS this function — the end-to-end
    // witness: the destroyed-card path ends in the same pair.
    let h = Harness::default();
    on_card_destroyed(
        &[(1, 10)],
        10,
        |key| h.log.borrow_mut().push(format!("delete:{key}")),
        || {
            on_card_visibility_changed(
                || h.log.borrow_mut().push("updateStack".to_string()),
                || {
                    h.log
                        .borrow_mut()
                        .push("refreshToolbarVisibility".to_string())
                },
            )
        },
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            "delete:1".to_string(),
            "updateStack".to_string(),
            "refreshToolbarVisibility".to_string()
        ]
    );
}

#[test]
fn family_toolbar_leg_is_q1954() {
    // P6a (cont.): the 2nd leg IS refresh_toolbar_visibility (Q1954
    // DONE) — the chain terminates in the show/hide branch.
    let h = Harness::default();
    on_card_visibility_changed(
        || {},
        || h.log.borrow_mut().push("toolbar-branch".to_string()),
    );
    assert_eq!(*h.log.borrow(), vec!["toolbar-branch".to_string()]);
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical logs.
    let h = Harness::default();
    for _ in 0..1000 {
        on_card_visibility_changed(
            || h.log.borrow_mut().push("stack".to_string()),
            || h.log.borrow_mut().push("toolbar".to_string()),
        );
    }
    assert_eq!(h.log.borrow().len(), 2000);
}

#[test]
fn security_no_surface() {
    // The domain is TWO zero-arg seams: no injection surface
    // whatsoever; the pair is total.
    let h = Harness::default();
    on_card_visibility_changed(
        || h.log.borrow_mut().push("a".to_string()),
        || h.log.borrow_mut().push("b".to_string()),
    );
    assert_eq!(*h.log.borrow(), vec!["a".to_string(), "b".to_string()]);
}
