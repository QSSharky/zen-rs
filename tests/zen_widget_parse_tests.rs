// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#parse(markup)` — the leading-`#`
// private convention DROPPED (B171) —
// `src/zen/library/ZenLibraryWidget.sys.mjs:137` (Q1467 — size 3):
// `return this.#window.MozXULElement.parseXULToFragment(markup);` —
// the MozXULElement resolution is host-side; the markup passthrough
// is the port's leg. Citation: ZenLibraryWidget.sys.mjs:137 — the
// queue row Q1467 (own line, exact, no range). Pins from probe
// b206_probe.js P3 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::parse;
use std::cell::RefCell;

/// The IN-TEST reference — an independent passthrough model.
fn ref_parse(markup: &str) -> String {
    // JS: MozXULElement.parseXULToFragment(markup) — the host parses.
    markup.to_string()
}

#[test]
fn unit_markup_passthrough() {
    // P3: the markup string reaches the seam VERBATIM (the port
    // performs no rewriting/validation).
    let seen = RefCell::new(String::new());
    parse("<fragment/>", |m| {
        *seen.borrow_mut() = m.to_string();
        1
    });
    assert_eq!(*seen.borrow(), "<fragment/>");
}

#[test]
fn unit_result_forwards() {
    // The seam's fragment handle returns unchanged.
    assert_eq!(parse("m", |_| 42), 42);
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one parse out (no duplication).
    let calls = std::cell::Cell::new(0);
    parse("m", |_| {
        calls.set(calls.get() + 1);
        0
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_empty_markup_forwards() {
    // The empty markup (edge) reaches the seam as "" (the port
    // performs no emptiness check).
    let seen = RefCell::new(String::from("unset"));
    parse("", |m| {
        *seen.borrow_mut() = m.to_string();
        0
    });
    assert_eq!(*seen.borrow(), "");
}

#[test]
fn unit_max_handle_forwards() {
    // The extreme fragment handle (u64::MAX) forwards cleanly.
    assert_eq!(parse("m", |_| u64::MAX), u64::MAX);
}

#[test]
fn unit_security_long_unicode_markup_no_panic() {
    // Security pin: long/unicode markup never panics (the port
    // forwards verbatim).
    let long = "<x>".repeat(5000);
    assert_eq!(parse(&long, |m| m.len() as u64), long.len() as u64);
    let unicode = "тест".repeat(1000);
    assert_eq!(parse(&unicode, |m| m.len() as u64), unicode.len() as u64);
}

#[test]
fn family_pair_passthrough_shape() {
    // Family pin: the ambient-utility passthrough family — the B205
    // `now` port forwards the f64 clock value; this port forwards
    // the markup string + fragment handle (witness: both return the
    // seam's answer unchanged in their domains).
    let clock = rewritten_rust::zen::common::now(|| 3.5);
    assert_eq!(clock, 3.5);
    let fragment = parse("m", |_| 9);
    assert_eq!(fragment, 9);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every markup shape matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let markup = format!("<f{}{}>", i, i % 50);
        let expect = ref_parse(&markup);
        let seen = RefCell::new(String::new());
        parse(&markup, |m| {
            *seen.borrow_mut() = m.to_string();
            0
        });
        assert_eq!(*seen.borrow(), expect, "case {i}");
    }
}
