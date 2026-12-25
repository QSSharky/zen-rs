// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#updateSiteBoost()` —
// `src/zen/urlbar/ZenSiteDataPanel.sys.mjs:283` (Q3059 — the
// update-half of the list-reset pair; the name is UNIQUE on the
// original side — the name-match confirms the row). The sibling
// `#resetSiteOptionsList` (Q3065, :438) is covered by
// zen_urlbar_site_data_panel_reset_site_options_list_tests.rs.
// Citations: ZenSiteDataPanel.sys.mjs:283 — the queue row Q3059
// (own line, exact, no range). Pins from probe b212_probe.js P1
// (Node host-language reimplementation; NOT original-code runs).
// Complexity 6 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::urlbar::update_site_boost;
use std::cell::RefCell;

// U1: the clear leg receives the boost-list handle (:285).
#[test]
fn u1_clear_leg_receives_the_handle() {
    let mut seen: Vec<u64> = Vec::new();
    update_site_boost(111, |h| seen.push(h), || {});
    assert_eq!(seen, [111]);
}

// U2: the delegate leg fires EXACTLY once (:287 — #setSiteBoost).
#[test]
fn u2_delegate_fires_exactly_once() {
    let mut fired = 0;
    update_site_boost(1, |_| {}, || fired += 1);
    assert_eq!(fired, 1);
}

// U3: the order — clear FIRST (:285), delegate SECOND (:287).
#[test]
fn u3_order_clear_then_delegate() {
    let order = RefCell::new(Vec::<&str>::new());
    update_site_boost(
        1,
        |_| order.borrow_mut().push("clear"),
        || order.borrow_mut().push("delegate"),
    );
    assert_eq!(*order.borrow(), ["clear", "delegate"]);
}

// U4: handle 0 STILL fires both legs — the NO-null-guard totality
// (the original has no guard; the crash is deferred host-side).
#[test]
fn u4_handle_zero_fires_totality() {
    let mut cleared = 0;
    let mut delegated = 0;
    update_site_boost(0, |_| cleared += 1, || delegated += 1);
    assert_eq!((cleared, delegated), (1, 1));
}

// U5: each leg fires exactly once (no doubling — :285/:287 single calls).
#[test]
fn u5_legs_fire_exactly_once_each() {
    let mut cleared = 0;
    let mut delegated = 0;
    update_site_boost(5, |_| cleared += 1, || delegated += 1);
    assert_eq!((cleared, delegated), (1, 1));
}

// The port is PURE (no hidden state): the same input twice ->
// identical outcomes.
#[test]
fn u6_same_input_twice_identical_outcome() {
    let seq_a = RefCell::new(Vec::<i64>::new());
    let seq_b = RefCell::new(Vec::<i64>::new());
    update_site_boost(
        7,
        |h| seq_a.borrow_mut().push(h as i64),
        || seq_a.borrow_mut().push(-1),
    );
    update_site_boost(
        7,
        |h| seq_b.borrow_mut().push(h as i64),
        || seq_b.borrow_mut().push(-1),
    );
    assert_eq!(*seq_a.borrow(), *seq_b.borrow());
}

// Different handles stay independent (the port carries no state).
#[test]
fn u7_handles_are_independent() {
    let mut seen: Vec<u64> = Vec::new();
    update_site_boost(222, |h| seen.push(h), || {});
    update_site_boost(999, |h| seen.push(h), || {});
    assert_eq!(seen, [222, 999]);
}
