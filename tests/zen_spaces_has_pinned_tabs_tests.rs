// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get hasPinnedTabs()` —
// `src/zen/spaces/ZenSpace.mjs:349` (Q2533): the pinned-tabs
// attribute probe. Pins from probe b120_probe.js P6/P7 (Node v24
// host-language reimplementation with recording harness; NOT
// original-code runs).
use rewritten_rust::zen::spaces::{add_event_listener, has_pinned_tabs, SpaceEventEffect};

#[test]
fn unit_attribute_present_true() {
    // P6a: the attribute present → true.
    assert!(has_pinned_tabs(|_| true));
}

#[test]
fn unit_attribute_absent_false() {
    // P6b: the attribute absent → false.
    assert!(!has_pinned_tabs(|_| false));
}

#[test]
fn unit_literal_verbatim_no_hyphens() {
    // P6c: the attribute name is the VERBATIM "haspinnedtabs" —
    // NO hyphens (not "has-pinned-tabs"); the seam receives
    // EXACTLY that string (the value witness).
    let mut received = String::new();
    has_pinned_tabs(|attr| {
        received = attr.to_string();
        false
    });
    assert_eq!(received, "haspinnedtabs");
    assert!(!received.contains('-')); // the no-hyphen spelling witness
}

#[test]
fn unit_result_mirrors_seam() {
    // The getter is a pure passthrough of the attribute read.
    assert_eq!(has_pinned_tabs(|_| true), true);
    assert_eq!(has_pinned_tabs(|_| false), false);
}

#[test]
fn unit_single_read_per_call() {
    // EXACTLY one attribute read per call (no caching).
    let reads = std::cell::Cell::new(0_usize);
    let first = has_pinned_tabs(|_| {
        reads.set(reads.get() + 1);
        true
    });
    let second = has_pinned_tabs(|_| {
        reads.set(reads.get() + 1);
        false
    });
    assert!(first);
    assert!(!second);
    assert_eq!(reads.get(), 2);
}

#[test]
fn family_guard_fact_for_dispatch() {
    // P7a: the getter's output IS the guard fact consumed by the
    // Q2526/Q2527/Q2528 handlers — end-to-end: the attribute state
    // routes the dispatch effects.
    let pinned = has_pinned_tabs(|_| true);
    assert_eq!(
        add_event_listener(
            rewritten_rust::zen::spaces::SpaceEventSite::IndicatorIconDblclick,
            pinned
        ),
        SpaceEventEffect::None // early return
    );
    let unpinned = has_pinned_tabs(|_| false);
    assert_eq!(
        add_event_listener(
            rewritten_rust::zen::spaces::SpaceEventSite::IndicatorIconDblclick,
            unpinned
        ),
        SpaceEventEffect::StopPropagationAndChangeIcon
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results for a fixed seam.
    for _ in 0..1000 {
        assert!(has_pinned_tabs(|_| true));
        assert!(!has_pinned_tabs(|_| false));
    }
}

#[test]
fn security_no_surface() {
    // The domain is ONE &str-in/bool-out seam: the literal is fixed
    // by the port; a hostile seam cannot alter the attribute name.
    let mut seen = String::new();
    has_pinned_tabs(|attr| {
        seen = attr.to_string();
        true
    });
    assert_eq!(seen, "haspinnedtabs");
}
