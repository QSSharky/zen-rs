// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#setAnimatingBackground(animating)`
// — `src/zen/spaces/ZenSpaceManager.mjs:2157` (Q2735 — size 9):
// the for-loop over the three ambient background elements with
// toggleAttribute("animating-background", animating). The ambient
// element handles resolve host-side (the slice input). Citation:
// ZenSpaceManager.mjs:2157 — the queue row Q2735 (own line, exact,
// no range). Pins from probe b199_probe.js P2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::set_animating_background;
use std::cell::Cell;

/// The IN-TEST reference — an independent loop model.
fn ref_set_animating(animating: bool, elements: &[u64], seen: &mut Vec<(u64, String, bool)>) {
    // JS: for (const element of [...]) { element.toggleAttribute(...) }
    for &element in elements {
        seen.push((element, "animating-background".to_string(), animating));
    }
}

#[test]
fn unit_three_elements_slice_order() {
    // P2: the elements are toggled IN SLICE ORDER (the JS array
    // order — browserBackgroundElement, toolbarBackgroundElement,
    // gNavToolbox resolve host-side; the order witness is the call
    // sequence).
    let seen = std::cell::RefCell::new(Vec::new());
    set_animating_background(true, &[11, 22, 33], |el, _, _| {
        seen.borrow_mut().push(el);
    });
    assert_eq!(*seen.borrow(), vec![11u64, 22, 33]);
}

#[test]
fn unit_literal_animating_background_verbatim() {
    // P2: the VERBATIM attribute name "animating-background" reaches
    // the seam on EVERY call.
    let seen = std::cell::RefCell::new(Vec::new());
    set_animating_background(true, &[1, 2, 3], |_, name, _| {
        seen.borrow_mut().push(name.to_string());
    });
    assert_eq!(*seen.borrow(), vec!["animating-background"; 3]);
}

#[test]
fn unit_animating_value_shared_on_every_call() {
    // P2: the SAME animating value on every element (true case and
    // false case — the flag does not vary per element).
    for animating in [true, false] {
        let seen = std::cell::RefCell::new(Vec::new());
        set_animating_background(animating, &[7, 8], |_, _, anim| {
            seen.borrow_mut().push(anim);
        });
        assert_eq!(*seen.borrow(), vec![animating; 2], "animating={animating}");
    }
}

#[test]
fn unit_empty_slice_zero_calls() {
    // P2: an empty element slice — the loop body NEVER runs.
    let calls = Cell::new(0);
    set_animating_background(true, &[], |_, _, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_single_element_one_call() {
    // One element — exactly one toggle call.
    let calls = Cell::new(0);
    set_animating_background(false, &[42], |_, _, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: extreme element handles (0 / u64::MAX) never
    // panic (the port forwards them verbatim).
    let seen = std::cell::RefCell::new(Vec::new());
    set_animating_background(true, &[0, u64::MAX], |el, _, _| {
        seen.borrow_mut().push(el);
    });
    assert_eq!(*seen.borrow(), vec![0u64, u64::MAX]);
}

#[test]
fn family_pair_toggle_customizing_shape() {
    // Family pin (B197 — toggle_customizing Q1334): the DOM
    // attribute-toggle shape (toggleAttribute with a VERBATIM name +
    // a value) — but the literals are DISTINCT per port
    // ("animating-background" here vs "customizing" there); the
    // family shares the SHAPE, not the string.
    let seen = std::cell::RefCell::new(String::new());
    set_animating_background(true, &[1], |_, name, _| {
        *seen.borrow_mut() = name.to_string();
    });
    assert_eq!(*seen.borrow(), "animating-background");
    assert_ne!(*seen.borrow(), "customizing");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every (animating, slice shape) matches the
    // independent reference — stable answers, no drift.
    for i in 0..1000 {
        let animating = i % 2 == 0;
        let len = i % 4;
        let elements: Vec<u64> = (0..len).map(|k| (i + k) as u64).collect();
        let mut expect = Vec::new();
        ref_set_animating(animating, &elements, &mut expect);
        let actual = std::cell::RefCell::new(Vec::new());
        set_animating_background(animating, &elements, |el, name, anim| {
            actual.borrow_mut().push((el, name.to_string(), anim));
        });
        assert_eq!(*actual.borrow(), expect, "case {i}");
    }
}
