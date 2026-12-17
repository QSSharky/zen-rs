// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get _hoveringSidebar()` —
// `src/zen/spaces/ZenSpaceManager.mjs:644` (Q2666): the sidebar
// hover probe (gNavToolbox attribute read). Pins from probe
// b119_probe.js P5 (Node v24 host-language reimplementation with
// recording harness; NOT original-code runs).
use rewritten_rust::zen::spaces::_hovering_sidebar;

#[test]
fn unit_attribute_present_true() {
    // P5a: the attribute present → true.
    assert!(_hovering_sidebar(|_| true));
}

#[test]
fn unit_attribute_absent_false() {
    // P5b: the attribute absent → false.
    assert!(!_hovering_sidebar(|_| false));
}

#[test]
fn unit_literal_verbatim() {
    // The attribute-name literal is the VERBATIM
    // "zen-has-implicit-hover" — the seam receives EXACTLY that
    // string (the value witness, not just the call).
    let mut received = String::new();
    _hovering_sidebar(|attr| {
        received = attr.to_string();
        false
    });
    assert_eq!(received, "zen-has-implicit-hover");
}

#[test]
fn unit_result_mirrors_seam() {
    // The getter is a pure passthrough of the attribute read — the
    // result equals the seam's return for both values.
    assert_eq!(_hovering_sidebar(|_| true), true);
    assert_eq!(_hovering_sidebar(|_| false), false);
}

#[test]
fn unit_single_read_per_call() {
    // EXACTLY one attribute read per call (no caching, no double
    // query).
    let reads = std::cell::Cell::new(0_usize);
    let first = _hovering_sidebar(|_| {
        reads.set(reads.get() + 1);
        true
    });
    let second = _hovering_sidebar(|_| {
        reads.set(reads.get() + 1);
        false
    });
    assert!(first);
    assert!(!second);
    assert_eq!(reads.get(), 2);
}

#[test]
fn family_consumer_avoids_the_getter() {
    // P7b + the :648 QUIRK witness: _handleAppCommand's comment says
    // «Dont use this._hoveringSidebar as it's not as reliable as
    // checking for :hover» — the getter EXISTS but the consumer
    // deliberately uses `gNavToolbox.matches(":hover")` instead.
    // The pin: the getter is a plain attribute read (the seam's
    // identity), independent of the consumer's guard.
    let hovering = _hovering_sidebar(|_| true);
    assert!(hovering); // the attribute state — whatever the consumer does with it
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results for a fixed seam.
    for _ in 0..1000 {
        assert!(_hovering_sidebar(|_| true));
        assert!(!_hovering_sidebar(|_| false));
    }
}

#[test]
fn security_no_surface() {
    // The domain is ONE &str-in/bool-out seam: the literal is fixed
    // by the port; a hostile seam cannot alter the attribute name.
    let mut seen = String::new();
    _hovering_sidebar(|attr| {
        seen = attr.to_string();
        true
    });
    assert_eq!(seen, "zen-has-implicit-hover");
}
