// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get pinnedTabCount()` —
// `src/zen/spaces/ZenSpaceManager.mjs:3589` (Q2784 — size 3):
// `return this.pinnedTabsContainer.children.length - 1;` — the
// children length resolves host-side; the port carries the -1
// arithmetic in the JS NUMBER domain (0 → -1 observable). Citation:
// ZenSpaceManager.mjs:3589 — the queue row Q2784 (own line, exact,
// no range). Pins from probe b199_probe.js P3 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::pinned_tab_count;

/// The IN-TEST reference — an independent minus-one model.
fn ref_pinned_count(children_length: usize) -> i64 {
    // JS: children.length - 1 — the JS number keeps the negative edge.
    children_length as i64 - 1
}

#[test]
fn unit_zero_children_minus_one() {
    // P3: the minus-one edge — an empty container yields -1 (the JS
    // number domain; NOT usize underflow).
    assert_eq!(pinned_tab_count(0), -1);
}

#[test]
fn unit_one_child_zero() {
    // P3: one child → 0.
    assert_eq!(pinned_tab_count(1), 0);
}

#[test]
fn unit_many_children() {
    // P3: n children → n-1.
    for n in [2usize, 5, 12, 100] {
        assert_eq!(pinned_tab_count(n), (n - 1) as i64, "n={n}");
    }
}

#[test]
fn unit_signed_output_negative_domain() {
    // The output is SIGNED (i64) — the negative value survives the
    // port boundary (the JS number has no unsigned domain).
    let out = pinned_tab_count(0);
    assert!(out < 0);
    assert_eq!(out, -1);
}

#[test]
fn unit_security_extreme_usize_no_panic() {
    // Security pin: extreme usize inputs never panic (the cast is
    // total; the host domain is the DOM NodeList length >= 0 —
    // documented wiring).
    assert_eq!(pinned_tab_count(usize::MAX), usize::MAX as i64 - 1);
    assert_eq!(pinned_tab_count(1), 0);
    assert_eq!(pinned_tab_count(0), -1);
}

#[test]
fn family_pair_pinned_tabs_container() {
    // Family pin: the pinned-tabs family — pinned_tabs_container
    // (the container getter port) and pinned_tab_count (the count
    // over its children): the count READS the container's children
    // length host-side; the two ports coexist (witnessed by the
    // module's flat re-exports).
    let container =
        rewritten_rust::zen::spaces::pinned_tabs_container(true, true, |_| None, Some(7u64));
    assert_eq!(container, Some(7)); // the enabled path returns the active container
    assert_eq!(pinned_tab_count(3), 2);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every length matches the independent reference —
    // stable answers, no drift.
    for i in 0..1000 {
        let n = (i * 3) % 50;
        assert_eq!(pinned_tab_count(n), ref_pinned_count(n), "case {i}");
    }
}
