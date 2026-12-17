// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `styleContainer(container)` —
// `src/zen/split-view/ZenViewSplitter.mjs:1889` (Q2869 — size 3):
// `container.addEventListener("mousedown", this.handleTabEvent);` —
// the VERBATIM event name lives in the port. Citation:
// ZenViewSplitter.mjs:1889 — the queue row Q2869 (own line, exact,
// no range). Pins from probe b203_probe.js P3 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::split_view::style_container;
use std::cell::RefCell;

/// The IN-TEST reference — an independent single-literal model.
fn ref_style_container(seen: &mut Vec<String>) {
    // JS: container.addEventListener("mousedown", ...) — ONE call.
    seen.push("mousedown".to_string());
}

#[test]
fn unit_mousedown_literal_verbatim() {
    // P3: the VERBATIM event name "mousedown" reaches the seam
    // (lowercase, single word — no hyphen).
    let seen = RefCell::new(String::new());
    style_container(7, |_, name| *seen.borrow_mut() = name.to_string());
    assert_eq!(*seen.borrow(), "mousedown");
}

#[test]
fn unit_container_handle_flows() {
    // The container handle reaches the seam unchanged (edge values).
    for container in [0u64, 42, u64::MAX] {
        let seen = std::cell::Cell::new(u64::MAX);
        style_container(container, |c, _| seen.set(c));
        assert_eq!(seen.get(), container);
    }
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one listener attach out (no duplication).
    let calls = std::cell::Cell::new(0);
    style_container(1, |_, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_no_other_events_attached() {
    // P3: the seam sees EXACTLY "mousedown" — no second event
    // (mousemove/click etc. are NOT attached by this port).
    let names = RefCell::new(Vec::new());
    style_container(1, |_, name| names.borrow_mut().push(name.to_string()));
    assert_eq!(*names.borrow(), vec!["mousedown".to_string()]);
    assert_eq!(names.borrow().len(), 1);
}

#[test]
fn unit_security_extreme_no_panic() {
    // Security pin: extreme handles never panic (the port is pure
    // seam orchestration).
    let seen = std::cell::Cell::new(0u64);
    style_container(u64::MAX, |c, _| seen.set(c));
    assert_eq!(seen.get(), u64::MAX);
}

#[test]
fn family_pair_single_literal_shape() {
    // Family pin: the DOM-listener family — the B202 hide family
    // ports carry TWO pref literals per port; this port carries ONE
    // event literal (witness: the seam sees a single name).
    let names = RefCell::new(Vec::new());
    style_container(1, |_, name| names.borrow_mut().push(name.to_string()));
    assert_eq!(names.borrow().len(), 1);
    assert_eq!(names.borrow()[0], "mousedown");
    // the literal is distinct from the B202 pref literals:
    assert_ne!(names.borrow()[0], "zen.view.compact.hide-tabbar");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect = Vec::new();
        ref_style_container(&mut expect);
        let actual = RefCell::new(Vec::new());
        style_container(i as u64, |_, name| {
            actual.borrow_mut().push(name.to_string());
        });
        assert_eq!(*actual.borrow(), expect, "case {i}");
    }
}
