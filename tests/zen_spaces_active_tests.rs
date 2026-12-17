// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get active()` —
// `src/zen/spaces/ZenSpace.mjs:336` (Q2531): the active-state
// attribute probe. Pins from probe b121_probe.js P3/P6 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::active;
use rewritten_rust::zen::spaces::space_element::handle_event;

#[test]
fn unit_attribute_present_true() {
    // P3a: the attribute present → true.
    assert!(active(|_| true));
}

#[test]
fn unit_attribute_absent_false() {
    // P3b: the attribute absent → false.
    assert!(!active(|_| false));
}

#[test]
fn unit_literal_verbatim() {
    // P3c: the attribute name is the VERBATIM "active" — the seam
    // receives EXACTLY that string (the value witness).
    let mut received = String::new();
    active(|attr| {
        received = attr.to_string();
        false
    });
    assert_eq!(received, "active");
}

#[test]
fn unit_result_mirrors_seam() {
    // The getter is a pure passthrough of the attribute read.
    assert_eq!(active(|_| true), true);
    assert_eq!(active(|_| false), false);
}

#[test]
fn unit_single_read_per_call() {
    // EXACTLY one attribute read per call (no caching).
    let reads = std::cell::Cell::new(0_usize);
    let first = active(|_| {
        reads.set(reads.get() + 1);
        true
    });
    let second = active(|_| {
        reads.set(reads.get() + 1);
        false
    });
    assert!(first);
    assert!(!second);
    assert_eq!(reads.get(), 2);
}

#[test]
fn family_guard_fact_for_handle_event() {
    // P6a: the getter's output IS the handleEvent guard fact —
    // end-to-end: the attribute state routes the delegation.
    let is_active = active(|_| true);
    let log = std::cell::RefCell::new(Vec::new());
    handle_event(42, is_active, |event| {
        log.borrow_mut().push(format!("tab:{event}"))
    });
    assert_eq!(*log.borrow(), vec!["tab:42".to_string()]);
    let is_not = active(|_| false);
    handle_event(42, is_not, |event| {
        log.borrow_mut().push(format!("tab:{event}"))
    });
    assert_eq!(log.borrow().len(), 1); // the inactive fact added nothing
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results for a fixed seam.
    for _ in 0..1000 {
        assert!(active(|_| true));
        assert!(!active(|_| false));
    }
}

#[test]
fn security_no_surface() {
    // The domain is ONE &str-in/bool-out seam: the literal is fixed
    // by the port; a hostile seam cannot alter the attribute name.
    let mut seen = String::new();
    active(|attr| {
        seen = attr.to_string();
        true
    });
    assert_eq!(seen, "active");
}
