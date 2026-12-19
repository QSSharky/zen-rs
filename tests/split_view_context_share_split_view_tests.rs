// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `contextShareSplitView()` —
// `src/zen/split-view/ZenViewSplitter.mjs:1296-1301` (Q2847): the
// context-menu split-view share action (the guard-then-leg shape,
// the Q2768 context_share_workspace precedent). Pins from probe
// b314_probe.js (13/13 — Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::split_view::context_share_split_view;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_group_with_attribute_shares_once() {
    // P1: the group carries the attribute — the share leg fires
    // ONCE with the VERBATIM group handle.
    let share_calls = RefCell::new(0usize);
    let shared = RefCell::new(Vec::<u64>::new());
    context_share_split_view(
        Some(42),
        |g: u64, _n: &str| g == 42,
        |g: u64| {
            *share_calls.borrow_mut() += 1;
            shared.borrow_mut().push(g);
        },
    );
    assert_eq!(*share_calls.borrow(), 1);
    assert_eq!(shared.borrow().as_slice(), [42]);
}

#[test]
fn unit_group_without_attribute_no_share() {
    // P2: the attribute read yields false — the share leg NEVER
    // runs.
    let share_calls = RefCell::new(0usize);
    context_share_split_view(
        Some(42),
        |_g: u64, _n: &str| false,
        |_g: u64| {
            *share_calls.borrow_mut() += 1;
        },
    );
    assert_eq!(*share_calls.borrow(), 0);
}

#[test]
fn unit_none_group_shortcircuit() {
    // P3/P4/P10: a None group (the host-resolved chain 1 — context
    // tab or group absent) skips BOTH legs: the attribute read is
    // NEVER called and the share NEVER runs.
    let attr_calls = RefCell::new(0usize);
    let share_calls = RefCell::new(0usize);
    context_share_split_view(
        None,
        |_g: u64, _n: &str| {
            *attr_calls.borrow_mut() += 1;
            true
        },
        |_g: u64| {
            *share_calls.borrow_mut() += 1;
        },
    );
    assert_eq!(*attr_calls.borrow(), 0, "chain 2 shortcircuit");
    assert_eq!(*share_calls.borrow(), 0);
}

#[test]
fn unit_literal_verbatim() {
    // P5: the attribute seam receives the EXACT literal
    // "split-view-group" (B115 precedent — the literal lives in
    // the port).
    let seen = RefCell::new(Vec::<String>::new());
    context_share_split_view(
        Some(7),
        |_g: u64, n: &str| {
            seen.borrow_mut().push(n.to_string());
            false
        },
        |_g: u64| {},
    );
    assert_eq!(seen.borrow().as_slice(), ["split-view-group"]);
}

#[test]
fn unit_attribute_read_exactly_once() {
    // P6: with the group present, the attribute read runs EXACTLY
    // ONCE (no loop, no double check).
    let attr_calls = RefCell::new(0usize);
    context_share_split_view(
        Some(7),
        |_g: u64, _n: &str| {
            *attr_calls.borrow_mut() += 1;
            true
        },
        |_g: u64| {},
    );
    assert_eq!(*attr_calls.borrow(), 1);
}

#[test]
fn unit_group_rides_to_attribute_seam_first() {
    // P8: the group handle rides as the FIRST argument of the
    // attribute read (the chain wiring).
    let seen = RefCell::new(Vec::<u64>::new());
    context_share_split_view(
        Some(99),
        |g: u64, _n: &str| {
            seen.borrow_mut().push(g);
            false
        },
        |_g: u64| {},
    );
    assert_eq!(seen.borrow().as_slice(), [99]);
}

#[test]
fn unit_share_at_most_once() {
    // P7: the share call happens AT MOST ONCE — there is no loop
    // in the body.
    let share_calls = RefCell::new(0usize);
    context_share_split_view(
        Some(7),
        |_g: u64, _n: &str| true,
        |_g: u64| {
            *share_calls.borrow_mut() += 1;
        },
    );
    assert!(
        *share_calls.borrow() <= 1,
        "at most one share call"
    );
}

#[test]
fn unit_purity_x1000() {
    // P9: the action is PURE — 1000 identical runs, one share each.
    for _ in 0..1000 {
        let share_calls = RefCell::new(0usize);
        context_share_split_view(
            Some(7),
            |_g: u64, _n: &str| true,
            |_g: u64| {
                *share_calls.borrow_mut() += 1;
            },
        );
        assert_eq!(*share_calls.borrow(), 1);
    }
}