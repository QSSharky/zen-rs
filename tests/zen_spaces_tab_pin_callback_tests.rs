// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `tabPinCallback` (inner arrow
// function) — `src/zen/spaces/ZenSpace.mjs:317` (Q2529): the
// shared tab-pin existence check. Pins from probe b120_probe.js P4
// (Node v24 host-language reimplementation with recording harness;
// NOT original-code runs).
use rewritten_rust::zen::spaces::{tab_pin_callback, SpaceEventEffect, SpaceEventSite};

#[test]
fn unit_single_check_call() {
    // P4a: EXACTLY one checkPinsExistence call per invocation.
    let checks = std::cell::Cell::new(0_usize);
    tab_pin_callback(|| checks.set(checks.get() + 1));
    assert_eq!(checks.get(), 1);
}

#[test]
fn unit_no_payload_to_seam() {
    // The callback is zero-arg in JS (`() => {...}`) — the seam
    // receives NOTHING (the value witness).
    let h = std::cell::RefCell::new(Vec::new());
    tab_pin_callback(|| h.borrow_mut().push("check".to_string()));
    assert_eq!(*h.borrow(), vec!["check".to_string()]);
}

#[test]
fn unit_repeated_calls_scale_linearly() {
    // 1000 invocations → 1000 checks (the shared callback is
    // stateless; no dedup).
    let checks = std::cell::Cell::new(0_usize);
    for _ in 0..1000 {
        tab_pin_callback(|| checks.set(checks.get() + 1));
    }
    assert_eq!(checks.get(), 1000);
}

#[test]
fn family_shared_callback_four_listeners() {
    // P4b: the SAME callback serves TabPinned (:321), TabUnpinned
    // (:322), TabGroupRemovedFromDOM (:323, via setTimeout) and
    // TabClose (:331, behind the pinned guard) — the witness: four
    // listener sites, one callback body.
    let checks = std::cell::Cell::new(0_usize);
    for _ in 0..4 {
        tab_pin_callback(|| checks.set(checks.get() + 1));
    }
    assert_eq!(checks.get(), 4);
}

#[test]
fn family_tab_close_gate_precedes() {
    // P7b chain: the TabClose listener fires the callback ONLY
    // behind the pinned-target guard (Q2530) — end-to-end: the
    // guard effect routes to the callback; the negative path
    // never reaches it.
    let checks = std::cell::Cell::new(0_usize);
    let pinned_effect = rewritten_rust::zen::spaces::add_event_listener(
        SpaceEventSite::TabClose {
            target_pinned: true,
        },
        false,
    );
    let normal_effect = rewritten_rust::zen::spaces::add_event_listener(
        SpaceEventSite::TabClose {
            target_pinned: false,
        },
        false,
    );
    assert_eq!(pinned_effect, SpaceEventEffect::TabPinCallback);
    assert_eq!(normal_effect, SpaceEventEffect::None);
    if pinned_effect == SpaceEventEffect::TabPinCallback {
        tab_pin_callback(|| checks.set(checks.get() + 1));
    }
    assert_eq!(checks.get(), 1); // the normal target contributed nothing
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical seam firing (pure passthrough).
    let checks = std::cell::Cell::new(0_usize);
    for _ in 0..1000 {
        tab_pin_callback(|| checks.set(checks.get() + 1));
    }
    assert_eq!(checks.get(), 1000);
}

#[test]
fn security_no_surface() {
    // The domain is ONE zero-arg seam: no injection surface
    // whatsoever; the callback is total.
    let h = std::cell::RefCell::new(Vec::new());
    tab_pin_callback(|| h.borrow_mut().push("a".to_string()));
    tab_pin_callback(|| h.borrow_mut().push("b".to_string()));
    assert_eq!(*h.borrow(), vec!["a".to_string(), "b".to_string()]);
}
