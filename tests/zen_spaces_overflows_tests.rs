// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get overflows()` —
// `src/zen/spaces/ZenSpace.mjs:372` (Q2537): the overflowing read
// (`this.scrollbox.overflowing`). Pins from probe b124_probe.js
// P3/P7/P8 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::spaces::overflows;

#[test]
fn unit_true_passthrough() {
    // P3a: the seam's true fact returns as true.
    assert!(overflows(|| true));
}

#[test]
fn unit_false_passthrough() {
    // P3b: the seam's false fact returns as false — NO defaulting
    // (the port never invents a value).
    assert!(!overflows(|| false));
}

#[test]
fn unit_seam_fires_once() {
    // The field read happens EXACTLY once per getter call.
    let calls = std::cell::Cell::new(0_usize);
    let value = overflows(|| {
        calls.set(calls.get() + 1);
        true
    });
    assert!(value);
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_result_is_the_seam_fact() {
    // The return value IS the seam result — the port adds no
    // transformation (bool identity on both legs).
    assert_eq!(overflows(|| false), false);
    assert_eq!(overflows(|| true), true);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:373): the field read is
    // the whole getter — modeled as identity.
    let reference = |fact: bool| fact;
    for fact in [false, true] {
        assert_eq!(overflows(|| fact), reference(fact));
    }
}

#[test]
fn family_fact_feeds_update_overflow() {
    // P7a: the getter's fact routes the Q2535 branch —
    // end-to-end: overflowing → "overflow", else "underflow".
    use rewritten_rust::zen::spaces::update_overflow;
    let ov = overflows(|| true);
    let log = std::cell::RefCell::new(Vec::new());
    update_overflow(true, ov, |t| log.borrow_mut().push(t.to_string()));
    assert_eq!(*log.borrow(), vec!["overflow".to_string()]);
    let under = overflows(|| false);
    let log2 = std::cell::RefCell::new(Vec::new());
    update_overflow(true, under, |t| log2.borrow_mut().push(t.to_string()));
    assert_eq!(*log2.borrow(), vec!["underflow".to_string()]);
}

#[test]
fn purity_repeated_calls_identical() {
    // P8: 1000 calls — each returns its seam's fact unchanged.
    for i in 0..1000 {
        let fact = i % 3 != 0;
        assert_eq!(overflows(|| fact), fact, "i={i}");
    }
}

#[test]
fn security_no_surface() {
    // The domain is a bool through a read seam: no injection
    // surface; every seam result is returned as-is (total).
    for fact in [false, true] {
        assert_eq!(overflows(|| fact), fact);
    }
}
