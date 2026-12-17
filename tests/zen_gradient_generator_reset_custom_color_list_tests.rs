// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `resetCustomColorList()` —
// `src/zen/spaces/ZenGradientGenerator.mjs:2364` (Q2500 — size 3):
// `this.customColorList.innerHTML = "";` — the list handle is
// host-resolved; the VERBATIM EMPTY string lives in the port.
// Citation: ZenGradientGenerator.mjs:2364 — the queue row Q2500
// (own line, exact, no range). Pins from probe b204_probe.js P4
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::reset_custom_color_list;
use std::cell::RefCell;

/// The IN-TEST reference — an independent empty-literal model.
fn ref_reset(seen: &mut Vec<String>) {
    // JS: this.customColorList.innerHTML = ""; — ONE write.
    seen.push(String::new());
}

#[test]
fn unit_empty_html_verbatim() {
    // P4: the VERBATIM empty string reaches the set_inner_html seam
    // (the reset writes "" — no other content).
    let html = RefCell::new(String::from("unset"));
    reset_custom_color_list(1, |_, h| *html.borrow_mut() = h.to_string());
    assert_eq!(*html.borrow(), "");
}

#[test]
fn unit_list_handle_flows() {
    // The customColorList handle reaches the seam unchanged (edge
    // values).
    for list in [0u64, 42, u64::MAX] {
        let seen = std::cell::Cell::new(u64::MAX);
        reset_custom_color_list(list, |l, _| seen.set(l));
        assert_eq!(seen.get(), list);
    }
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one innerHTML write out (no duplication).
    let calls = std::cell::Cell::new(0);
    reset_custom_color_list(1, |_, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_write_is_empty_not_whitespace() {
    // P4 witness: the written value is the EMPTY string — not " ",
    // not "\n" (the JS literal is `""`).
    let html = RefCell::new(String::from("x"));
    reset_custom_color_list(1, |_, h| *html.borrow_mut() = h.to_string());
    assert!(html.borrow().is_empty());
    assert_eq!(html.borrow().len(), 0);
}

#[test]
fn unit_repeated_resets_idempotent() {
    // The port carries no state — repeated resets write the SAME
    // empty string (idempotent).
    let writes = RefCell::new(Vec::new());
    for _ in 0..3 {
        reset_custom_color_list(1, |_, h| writes.borrow_mut().push(h.to_string()));
    }
    assert_eq!(writes.borrow().len(), 3);
    assert!(writes.borrow().iter().all(|h| h.is_empty()));
}

#[test]
fn unit_security_extreme_no_panic() {
    // Security pin: extreme handles never panic (the port is pure
    // seam orchestration).
    reset_custom_color_list(u64::MAX, |_, _| ());
    // no panic — the port carries no input-dependent logic.
}

#[test]
fn family_pair_empty_literal_shape() {
    // Family pin: the DOM-write family — the B203 reset_container_style
    // port writes VERBATIM attribute/class NAMES; this port writes
    // the VERBATIM EMPTY content (witness: the seam receives "" —
    // distinct from any name literal).
    let html = RefCell::new(String::from("unset"));
    reset_custom_color_list(1, |_, h| *html.borrow_mut() = h.to_string());
    assert_eq!(*html.borrow(), "");
    assert_ne!(*html.borrow(), "zen-split");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect = Vec::new();
        ref_reset(&mut expect);
        let actual = RefCell::new(Vec::new());
        reset_custom_color_list(i as u64, |_, h| actual.borrow_mut().push(h.to_string()));
        assert_eq!(*actual.borrow(), expect, "case {i}");
    }
}
