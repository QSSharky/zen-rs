// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#resetSiteOptionsList()` —
// `src/zen/urlbar/ZenSiteDataPanel.sys.mjs:438` (Q3065 — the
// reset-half of the list-reset pair; the name is UNIQUE on the
// original side — the name-match confirms the row). The sibling
// `#updateSiteBoost` (Q3059, :283) is covered by
// zen_urlbar_site_data_panel_update_site_boost_tests.rs.
// Citations: ZenSiteDataPanel.sys.mjs:438 — the queue row Q3065
// (own line, exact, no range). Pins from probe b212_probe.js P2
// (Node host-language reimplementation; NOT original-code runs).
// Complexity 8 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::urlbar::reset_site_options_list;

// R1: both list legs fire (the settings handle and the boost handle).
#[test]
fn r1_both_legs_fire() {
    let mut seen: Vec<u64> = Vec::new();
    reset_site_options_list(111, 222, |h| seen.push(h));
    assert_eq!(seen, [111, 222]);
}

// R2: the order — settings FIRST (:442), boost SECOND (:444).
#[test]
fn r2_order_settings_then_boost() {
    let mut order: Vec<u64> = Vec::new();
    reset_site_options_list(1, 2, |h| order.push(h));
    assert_eq!(order, [1, 2]);
}

// R3: the exact handles ride through (777/888).
#[test]
fn r3_exact_handles_passthrough() {
    let mut seen: Vec<u64> = Vec::new();
    reset_site_options_list(777, 888, |h| seen.push(h));
    assert_eq!(seen, [777, 888]);
}

// R4: zero handles STILL fire both legs — the NO-null-guard
// totality (the original has no guard on either lookup).
#[test]
fn r4_zero_handles_fire_totality() {
    let mut seen: Vec<u64> = Vec::new();
    reset_site_options_list(0, 0, |h| seen.push(h));
    assert_eq!(seen, [0, 0]);
}

// R5: the clear leg fires EXACTLY twice (no third call — :442/:444).
#[test]
fn r5_clear_leg_fires_exactly_twice() {
    let mut fired = 0;
    reset_site_options_list(1, 2, |_| fired += 1);
    assert_eq!(fired, 2);
}

// The port is PURE (no hidden state): the same input twice ->
// identical outcomes.
#[test]
fn r6_same_input_twice_identical_outcome() {
    let mut seq_a: Vec<u64> = Vec::new();
    let mut seq_b: Vec<u64> = Vec::new();
    reset_site_options_list(3, 4, |h| seq_a.push(h));
    reset_site_options_list(3, 4, |h| seq_b.push(h));
    assert_eq!(seq_a, seq_b);
}

// Different inputs stay independent (the port carries no state).
#[test]
fn r7_handles_are_independent() {
    let mut seen: Vec<u64> = Vec::new();
    reset_site_options_list(10, 20, |h| seen.push(h));
    reset_site_options_list(30, 40, |h| seen.push(h));
    assert_eq!(seen, [10, 20, 30, 40]);
}
