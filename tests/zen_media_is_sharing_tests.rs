// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::media::is_sharing;

#[test]
fn unit_absent_controller_is_sharing() {
    // The original `return !this.controller;` — an absent controller
    // (undefined/null at the constructor, :35) reads as sharing.
    assert!(is_sharing(None));
}

#[test]
fn unit_present_controller_not_sharing() {
    // A present controller (the host MediaController object, modeled
    // as an opaque handle) reads as not sharing.
    assert!(!is_sharing(Some(7)));
}

#[test]
fn domain_exhaustive_option_domain() {
    // Exhaustive over the modeled domain: only the absent side is
    // sharing; every present handle is not.
    for controller in [None, Some(0), Some(1), Some(u64::MAX)] {
        let expected = controller.is_none();
        assert_eq!(is_sharing(controller), expected);
    }
}

#[test]
fn edge_handle_value_irrelevant() {
    // The handle is opaque — its value never enters the transition:
    // extremes behave like any other present value.
    for handle in [0u64, 1, 42, u64::MAX] {
        assert!(!is_sharing(Some(handle)));
    }
    assert!(is_sharing(None));
}

#[test]
fn purity_repeated_calls_stable() {
    // A pure presence→bool transition — no state, no side effects:
    // repeated reads of the same field value agree.
    for _ in 0..3 {
        assert!(is_sharing(None));
        assert!(!is_sharing(Some(7)));
    }
}

#[test]
fn family_consumer_guard_shape() {
    // Family pin: the observed consumer :85 (shouldBeVisible) guards
    // with `if (this.isSharing) { return true; }` — the bool result
    // composes as a guard first-branch (the PIP/fullscreen/browserId
    // branches are separate positions, not fabricated here).
    fn guard_first_branch(controller: Option<u64>) -> bool {
        if is_sharing(controller) {
            return true;
        }
        false
    }
    assert!(guard_first_branch(None));
    assert!(!guard_first_branch(Some(1)));
}

#[test]
fn security_total_no_panic_transition() {
    // The port is total over Option<u64> — a pure is_none() check,
    // no unwrap/panic path for any handle value; the dead-tree draft
    // semantic (src/zen/tests/media_tests.rs, not compiled) expected
    // the same None→true result — pinned here for the live unit.
    let handles: Vec<Option<u64>> = (0..=5).map(Some).collect();
    for controller in std::iter::once(None).chain(handles) {
        let result = is_sharing(controller);
        assert_eq!(result, controller.is_none());
    }
}
