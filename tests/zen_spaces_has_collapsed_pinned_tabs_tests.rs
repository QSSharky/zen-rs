// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get hasCollapsedPinnedTabs()` —
// `src/zen/spaces/ZenSpace.mjs:353` (Q2534): the
// collapsed-pinned-tabs attribute probe. Pins from probe
// b121_probe.js P4 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::spaces::{has_collapsed_pinned_tabs, has_pinned_tabs};

#[test]
fn unit_attribute_present_true() {
    // P4a: the attribute present → true.
    assert!(has_collapsed_pinned_tabs(|_| true));
}

#[test]
fn unit_attribute_absent_false() {
    // P4b: the attribute absent → false.
    assert!(!has_collapsed_pinned_tabs(|_| false));
}

#[test]
fn unit_literal_verbatim_no_hyphens() {
    // P4c: the attribute name is the VERBATIM "collapsedpinnedtabs"
    // — NO hyphens (the hasPinnedTabs sibling's spelling family);
    // the seam receives EXACTLY that string.
    let mut received = String::new();
    has_collapsed_pinned_tabs(|attr| {
        received = attr.to_string();
        false
    });
    assert_eq!(received, "collapsedpinnedtabs");
    assert!(!received.contains('-'));
}

#[test]
fn unit_result_mirrors_seam() {
    // The getter is a pure passthrough of the attribute read.
    assert_eq!(has_collapsed_pinned_tabs(|_| true), true);
    assert_eq!(has_collapsed_pinned_tabs(|_| false), false);
}

#[test]
fn unit_single_read_per_call() {
    // EXACTLY one attribute read per call (no caching).
    let reads = std::cell::Cell::new(0_usize);
    let first = has_collapsed_pinned_tabs(|_| {
        reads.set(reads.get() + 1);
        true
    });
    let second = has_collapsed_pinned_tabs(|_| {
        reads.set(reads.get() + 1);
        false
    });
    assert!(first);
    assert!(!second);
    assert_eq!(reads.get(), 2);
}

#[test]
fn family_sibling_literal_spellings() {
    // The sibling contrast (Q2533): BOTH attribute literals are
    // no-hyphen compounds — "haspinnedtabs" and
    // "collapsedpinnedtabs" — the two getters differ ONLY in the
    // literal; the witnesses pin each spelling.
    let mut collapsed = String::new();
    has_collapsed_pinned_tabs(|attr| {
        collapsed = attr.to_string();
        true
    });
    let mut pinned = String::new();
    has_pinned_tabs(|attr| {
        pinned = attr.to_string();
        true
    });
    assert_eq!(collapsed, "collapsedpinnedtabs");
    assert_eq!(pinned, "haspinnedtabs");
    assert!(collapsed.ends_with("pinnedtabs"));
    assert!(pinned.ends_with("pinnedtabs"));
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results for a fixed seam.
    for _ in 0..1000 {
        assert!(has_collapsed_pinned_tabs(|_| true));
        assert!(!has_collapsed_pinned_tabs(|_| false));
    }
}

#[test]
fn security_no_surface() {
    // The domain is ONE &str-in/bool-out seam: the literal is fixed
    // by the port; a hostile seam cannot alter the attribute name.
    let mut seen = String::new();
    has_collapsed_pinned_tabs(|attr| {
        seen = attr.to_string();
        true
    });
    assert_eq!(seen, "collapsedpinnedtabs");
}
