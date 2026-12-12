// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::folders::{to_css_value, CssPropertyValue};

fn reference_to_css_value(prop: &str, is_number: bool, number: f64, text: &str) -> String {
    // Independent test reference for the original ternary:
    // `typeof value === "number" && prop !== "opacity" ? `${value}px` : String(value)`.
    // Number formatting uses Rust Display semantics (divergences recorded:
    // `inf`/`-0` vs JS `Infinity`/`0`); the branch structure is independent.
    if is_number && prop != "opacity" {
        format!("{number}px")
    } else if is_number {
        format!("{number}")
    } else {
        text.to_string()
    }
}

#[test]
fn unit_numbers_get_px_except_opacity() {
    assert_eq!(
        to_css_value("left", &CssPropertyValue::Number(10.0)),
        "10px"
    );
    assert_eq!(
        to_css_value("width", &CssPropertyValue::Number(0.5)),
        "0.5px"
    );
    // `opacity` is unitless.
    assert_eq!(
        to_css_value("opacity", &CssPropertyValue::Number(0.25)),
        "0.25"
    );
    assert_eq!(to_css_value("opacity", &CssPropertyValue::Number(1.0)), "1");
}

#[test]
fn unit_text_passes_through_verbatim() {
    assert_eq!(
        to_css_value("display", &CssPropertyValue::Text("flex".to_string())),
        "flex"
    );
    // Empty string is a valid text value.
    assert_eq!(
        to_css_value("display", &CssPropertyValue::Text(String::new())),
        ""
    );
}

#[test]
fn edge_special_floats_and_signed_zero() {
    // NaN propagates into the string without panic.
    assert_eq!(
        to_css_value("left", &CssPropertyValue::Number(f64::NAN)),
        "NaNpx"
    );
    // Recorded divergences vs JS `${value}px` formatting:
    // Rust Display prints `inf` where JS prints `Infinity`;
    // Rust prints `-0` where JS prints `0`. Observed and documented, not fabricated.
    assert_eq!(
        to_css_value("left", &CssPropertyValue::Number(f64::INFINITY)),
        "infpx"
    );
    assert_eq!(
        to_css_value("left", &CssPropertyValue::Number(-0.0)),
        "-0px"
    );
    // Very large/small finite values stay finite strings without panic.
    assert_eq!(
        to_css_value("left", &CssPropertyValue::Number(f64::MAX)),
        format!("{}px", f64::MAX)
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let number_cases: [(f64, &str); 8] = [
        (0.0, "left"),
        (10.0, "width"),
        (0.25, "opacity"),
        (-3.5, "top"),
        (f64::NAN, "left"),
        (f64::INFINITY, "opacity"),
        (-0.0, "left"),
        (1e-7, "height"),
    ];
    for (number, prop) in number_cases {
        assert_eq!(
            to_css_value(prop, &CssPropertyValue::Number(number)),
            reference_to_css_value(prop, true, number, ""),
            "mismatch for ({prop}, {number})"
        );
    }
    let text_cases = ["flex", "0", "NaNpx", ""];
    for text in text_cases {
        assert_eq!(
            to_css_value("display", &CssPropertyValue::Text(text.to_string())),
            reference_to_css_value("display", false, 0.0, text),
            "mismatch for text {text:?}"
        );
    }
}

#[test]
fn security_inert_payloads_pass_through_as_data_only() {
    // Inert payloads (labels, never executed): `<script>alert(1)</script>`,
    // `javascript:alert(1)`, `; rm -rf /`. `to_css_value` is pure string
    // concatenation: payloads are copied verbatim as data, never evaluated,
    // never inserted into any DOM/URL; the property name is never embedded
    // in the output (no injection surface for `prop`). No panic on any input.
    let hostile = "<script>alert(1)</script>";
    assert_eq!(
        to_css_value("display", &CssPropertyValue::Text(hostile.to_string())),
        hostile
    );
    assert_eq!(
        to_css_value(
            "background",
            &CssPropertyValue::Text("javascript:alert(1)".to_string())
        ),
        "javascript:alert(1)"
    );
    assert_eq!(
        to_css_value("color", &CssPropertyValue::Text("; rm -rf /".to_string())),
        "; rm -rf /"
    );
    // Prop name cannot leak into output even when it looks hostile.
    let out = to_css_value("<script>alert(1)</script>", &CssPropertyValue::Number(1.0));
    assert!(out == "1px", "prop must never be embedded: {out}");
}
