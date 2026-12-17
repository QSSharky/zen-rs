// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#updateAllTabsContainers(forAnimation)`
// — `src/zen/spaces/ZenSpaceManager.mjs:3007` (Q2757 — size 6): the
// ONE-CALL composition over the pinned containers (the leading-`#`
// convention dropped, B171). Citation: ZenSpaceManager.mjs:3007 —
// the queue row Q2757 (own line, exact, no range). Pins from probe
// b200_probe.js P2 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::spaces::update_all_tabs_containers;
use std::cell::Cell;

/// The IN-TEST reference — an independent one-call model.
fn ref_update(containers: &[u64], for_animation: bool, calls: &mut usize) {
    // JS: this.onPinnedTabsResize(<mapped>, forAnimation) — ONE call.
    let _ = (containers, for_animation);
    *calls += 1;
}

#[test]
fn unit_one_call_all_handles_in_order() {
    // P2: the resize seam receives ALL container handles IN SLICE
    // ORDER in ONE call (the map's { target } wrappers resolve
    // host-side).
    let seen = std::cell::RefCell::new(Vec::new());
    update_all_tabs_containers(&[11, 22, 33], true, |containers, _| {
        seen.borrow_mut().extend_from_slice(containers);
    });
    assert_eq!(*seen.borrow(), vec![11u64, 22, 33]);
}

#[test]
fn unit_flag_passed_verbatim() {
    // P2: the forAnimation flag flows to the seam unchanged (true
    // and false cases).
    for for_animation in [true, false] {
        let flag = Cell::new(!for_animation);
        update_all_tabs_containers(&[1], for_animation, |_, anim| flag.set(anim));
        assert_eq!(flag.get(), for_animation, "for_animation={for_animation}");
    }
}

#[test]
fn unit_empty_slice_still_one_call() {
    // P2: an empty container slice — the seam STILL runs exactly
    // once (the JS composition does not guard the empty case).
    let calls = Cell::new(0);
    update_all_tabs_containers(&[], false, |_, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_seam_exactly_once_no_duplicates() {
    // One call in — one resize out (no retry loops).
    let calls = Cell::new(0);
    update_all_tabs_containers(&[1, 2, 3, 4], true, |_, _| {
        calls.set(calls.get() + 1);
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: extreme handles (0 / u64::MAX) flow through.
    let seen = std::cell::RefCell::new(Vec::new());
    update_all_tabs_containers(&[0, u64::MAX], true, |containers, _| {
        seen.borrow_mut().extend_from_slice(containers);
    });
    assert_eq!(*seen.borrow(), vec![0u64, u64::MAX]);
}

#[test]
fn family_pair_container_family() {
    // Family pin: the container family — pinned_tabs_container (the
    // container getter port) and this resizer (the containers'
    // consumer): the resize acts on what the getter family resolves
    // (witnessed by both ports coexisting at the flat level).
    let container =
        rewritten_rust::zen::spaces::pinned_tabs_container(true, true, |_| None, Some(7u64));
    assert_eq!(container, Some(7));
    let calls = Cell::new(0);
    update_all_tabs_containers(&[7], false, |_, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every (slice shape, flag) matches the
    // independent reference — stable answers, no drift.
    for i in 0..1000 {
        let len = i % 4;
        let containers: Vec<u64> = (0..len).map(|k| (i + k) as u64).collect();
        let for_animation = i % 2 == 0;
        let mut expect_calls = 0;
        ref_update(&containers, for_animation, &mut expect_calls);
        let actual_calls = Cell::new(0);
        update_all_tabs_containers(&containers, for_animation, |_, _| {
            actual_calls.set(actual_calls.get() + 1);
        });
        assert_eq!(actual_calls.get(), expect_calls, "case {i}");
    }
}
