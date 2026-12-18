// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onPickerPickedCallback(cssSelector)` —
// `src/zen/boosts/ZenBoostsEditor.mjs:621` (Q0473 — size 11):
// `this.disableAllPickers(); this.appendCode(`\n${cssSelector} {\n\n}`);
// this.#removePickerObserver();` — the THREE-leg order (disable →
// append → remove) port-side; the TEMPLATE LITERAL is VERBATIM
// (newline + selector + " {" + two newlines + "}", NO leading
// whitespace on the selector line). Pins from probe b248_probe.js
// P1–P5 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::boosts::on_picker_picked_callback;
use std::cell::RefCell;

/// The IN-TEST reference template construction — an independent
/// byte-for-byte model of the JS template literal.
fn ref_template(selector: &str) -> String {
    // JS: `\n${cssSelector} {\n\n}` — the selector line has NO leading
    // whitespace; two blank lines between "{" and "}".
    let mut out = String::new();
    out.push('\n');
    out.push_str(selector);
    out.push_str(" {\n\n}");
    out
}

#[test]
fn unit_leg_order_disable_append_remove() {
    // P1: the three legs run in the JS statement order.
    let order = RefCell::new(Vec::new());
    on_picker_picked_callback(
        ".test",
        || order.borrow_mut().push("disable"),
        |_| order.borrow_mut().push("append"),
        || order.borrow_mut().push("remove"),
    );
    assert_eq!(*order.borrow(), vec!["disable", "append", "remove"]);
}

#[test]
fn unit_template_verbatim_bytes() {
    // P2/P5: the constructed string matches the VERBATIM template —
    // "\n" + ".test" + " {\n\n}" EXACTLY (probe P5 exact bytes).
    let got = RefCell::new(String::new());
    on_picker_picked_callback(".test", || (), |s| *got.borrow_mut() = s.to_string(), || ());
    assert_eq!(got.borrow().as_str(), "\n.test {\n\n}");
}

#[test]
fn unit_template_against_reference() {
    // The port-side construction equals the independent reference
    // model byte-for-byte.
    let got = RefCell::new(String::new());
    on_picker_picked_callback("#a #b", || (), |s| *got.borrow_mut() = s.to_string(), || ());
    assert_eq!(got.borrow().as_str(), ref_template("#a #b"));
}

#[test]
fn unit_empty_selector_still_verbatim() {
    // P3: the EMPTY selector still produces the verbatim shape —
    // "\n {\n\n}" (the newline + " {" prefix survive).
    let got = RefCell::new(String::new());
    on_picker_picked_callback("", || (), |s| *got.borrow_mut() = s.to_string(), || ());
    assert_eq!(got.borrow().as_str(), "\n {\n\n}");
    assert_eq!(got.borrow().as_str(), ref_template(""));
}

#[test]
fn unit_legs_once_each() {
    // One call in — exactly one disable + one append + one remove leg.
    let calls = std::cell::Cell::new(0);
    on_picker_picked_callback(
        ".x",
        || calls.set(calls.get() + 1),
        |_| calls.set(calls.get() + 1),
        || calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 3);
}

#[test]
fn unit_disable_before_remove() {
    // The disable leg strictly PRECEDES the remove leg (order
    // witness between the two DONE-port seams).
    let order = RefCell::new(Vec::new());
    on_picker_picked_callback(
        ".x",
        || order.borrow_mut().push("d"),
        |_| (),
        || order.borrow_mut().push("r"),
    );
    assert_eq!(*order.borrow(), vec!["d", "r"]);
}

#[test]
fn purity_1000_template_reference() {
    // Purity x1000: the constructed string matches the independent
    // reference over the selector spread — stable answers, no drift.
    for i in 0..1000 {
        let selector = match i % 4 {
            0 => ".a",
            1 => "",
            2 => "#b > c",
            _ => ".d[e=\"f\"]",
        };
        let got = RefCell::new(String::new());
        on_picker_picked_callback(
            selector,
            || (),
            |s| *got.borrow_mut() = s.to_string(),
            || (),
        );
        assert_eq!(got.borrow().as_str(), ref_template(selector), "case {i}");
    }
}
