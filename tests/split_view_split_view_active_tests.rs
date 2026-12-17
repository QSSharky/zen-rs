// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the `splitViewActive` getter —
// `src/zen/split-view/ZenViewSplitter.mjs:1239` (Q2843 —
// size 3): `currentView >= 0` — the INCLUSIVE boundary (0 IS
// active; the initializer -1 is inactive). Pins from probe
// b144_probe.js P2a–P2d (Node v24 host-language
// reimplementation; NOT original-code runs). The accessor-
// cluster siblings (tabBrowserPanel, canSplit,
// splitViewBrowsers) are NAME-ONLY per the B138 lesson — the
// splitViewBrowsers guard is the EXACT COMPLEMENT (its own
// binary pins the pair). Citation: ZenViewSplitter.mjs:1239 —
// the queue row Q2843 (exact line, no ranges).
use rewritten_rust::zen::split_view::ZenViewSplitter;

fn with_cv(cv: i64) -> ZenViewSplitter {
    let mut s = ZenViewSplitter::new();
    s.current_view = cv;
    s
}

/// Independent reference: the JS comparison `currentView >= 0`
/// (inclusive lower boundary).
fn reference(cv: i64) -> bool {
    cv >= 0
}

#[test]
fn unit_initializer_minus_one_inactive() {
    // P2a: the FRESH splitter — current_view = -1 (the
    // initializer literal) → INACTIVE.
    let s = ZenViewSplitter::new();
    assert!(!s.split_view_active());
}

#[test]
fn unit_zero_boundary_active() {
    // P2b: 0 IS ACTIVE — the boundary is INCLUSIVE (>=).
    let s = with_cv(0);
    assert!(s.split_view_active());
}

#[test]
fn unit_negative_values_inactive() {
    // P2c: every negative — -1, -2, -7, i64::MIN.
    for cv in [-1_i64, -2, -7, i64::MIN] {
        let s = with_cv(cv);
        assert!(!s.split_view_active(), "cv={cv}");
    }
}

#[test]
fn unit_positive_values_active() {
    // P2d: positives — 1, 5, 42, i64::MAX.
    for cv in [1_i64, 5, 42, i64::MAX] {
        let s = with_cv(cv);
        assert!(s.split_view_active(), "cv={cv}");
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The cv matrix against the independent reference.
    for cv in [i64::MIN, -7, -1, 0, 1, 5, 42, i64::MAX] {
        let s = with_cv(cv);
        assert_eq!(s.split_view_active(), reference(cv), "cv={cv}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls per value — identical (pure field read).
    for cv in [-1_i64, 0, 1] {
        let s = with_cv(cv);
        for i in 0..1000 {
            assert_eq!(s.split_view_active(), reference(cv), "cv={cv} i={i}");
        }
    }
}

#[test]
fn security_pure_read_state_untouched() {
    // The getter is a PURE READ: 100 calls leave the state
    // untouched (no seam exists to observe — the purity IS the
    // security pin).
    let mut s = with_cv(0);
    s.max_tabs = 9;
    for _ in 0..100 {
        assert!(s.split_view_active());
    }
    assert_eq!(s.current_view, 0);
    assert_eq!(s.max_tabs, 9);
}
