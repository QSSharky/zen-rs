// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get shouldBeVisible()` —
// `src/zen/media/ZenMediaController.sys.mjs:84` (Q1900): the
// card-visibility predicate consumed by refreshVisibility (Q1908).
// Pins from probe b111_probe.js P1/P5 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::media::{refresh_visibility, should_be_visible};

#[test]
fn unit_sharing_shortcircuits_true() {
    // P1a: the sharing branch returns FIRST — the pip/fullscreen
    // value is IRRELEVANT (in JS the controller is undefined for a
    // sharing card; the guard order protects the property access).
    assert!(should_be_visible(true, false, 10, 20));
    assert!(should_be_visible(true, true, 10, 10)); // pip=true would force false — NEVER reached
}

#[test]
fn unit_pip_or_fullscreen_forces_false() {
    // P1b: non-sharing + PIP/fullscreen → false.
    assert!(!should_be_visible(false, true, 10, 20));
}

#[test]
fn unit_other_tab_visible() {
    // P1c: non-sharing, non-pip, DIFFERENT browser ids → visible
    // (the card's own tab is not the selected one).
    assert!(should_be_visible(false, false, 20, 10));
}

#[test]
fn unit_same_tab_not_visible() {
    // P1d: equal browser ids → false (the card's tab IS selected).
    assert!(!should_be_visible(false, false, 10, 10));
}

#[test]
fn unit_zero_vs_max_ids() {
    // Extreme ids: any inequality is visible regardless of magnitude.
    assert!(should_be_visible(false, false, u64::MAX, 0));
    assert!(!should_be_visible(false, false, u64::MAX, u64::MAX));
    assert!(should_be_visible(false, false, u64::MIN, 1)); // MIN == 0, differs from 1
}

#[test]
fn family_feeds_refresh_visibility() {
    // P5a/P5b: refresh_visibility (Q1908) consumes the predicate as
    // setHidden(!sbv): sharing → visible (set_hidden(false));
    // pip/fullscreen → hidden (set_hidden(true)).
    let mut hidden_log = Vec::new();
    refresh_visibility(should_be_visible(true, true, 10, 20), |h| {
        hidden_log.push(h)
    });
    refresh_visibility(should_be_visible(false, true, 10, 20), |h| {
        hidden_log.push(h)
    });
    refresh_visibility(should_be_visible(false, false, 20, 10), |h| {
        hidden_log.push(h)
    });
    assert_eq!(hidden_log, vec![false, true, false]);
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results.
    for _ in 0..1000 {
        assert!(should_be_visible(true, false, 10, 20));
        assert!(!should_be_visible(false, true, 10, 20));
        assert!(should_be_visible(false, false, 1, 2));
        assert!(!should_be_visible(false, false, 2, 2));
    }
}

#[test]
fn security_no_surface() {
    // The domain is 2 bools + 2 u64 ids: no injection surface; the
    // predicate is total; hostile ids are inert data.
    assert!(should_be_visible(false, false, u64::MAX, u64::MIN));
    assert!(!should_be_visible(false, false, 0, 0));
}
