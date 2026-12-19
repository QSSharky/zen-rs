// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B362 (2026-12-19): backs queue Q3042 cssValue — original
// src/zen/tokens/tokens.mjs:85. Ground truth: probe
// b362_probe.js 18/18 (pins V1-V8). The elements sibling
// (Q2593) is name-only (the B348 self-citation discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::tokens::css_ops::{css_value, TokenValue};

#[test]
fn unit_plain_as_is() {
    // V1 — the plain leg: "16px" rides as-is (:89).
    assert_eq!(css_value(TokenValue::Plain("16px")), "16px".to_string());
}

#[test]
fn unit_theme_format() {
    // V2 — the theme leg: the light-dark() format (:86-87).
    assert_eq!(
        css_value(TokenValue::Theme {
            light: "#fff",
            dark: "#000"
        }),
        "light-dark(#fff, #000)".to_string()
    );
}

#[test]
fn behavioral_separator_verbatim() {
    // V3 — the VERBATIM separator: exactly comma-SPACE (the
    // double-space and bare-comma forms are absent).
    let out = css_value(TokenValue::Theme {
        light: "a",
        dark: "b",
    });
    assert!(out.contains(", "));
    assert!(!out.contains(",  "));
    assert!(!out.contains("a,b"));
}

#[test]
fn behavioral_empty_legs() {
    // V4 — the empty legs: "light-dark(, )" — the
    // interpolation has NO guards (the empty strings ride raw).
    assert_eq!(
        css_value(TokenValue::Theme {
            light: "",
            dark: ""
        }),
        "light-dark(, )".to_string()
    );
}

#[test]
fn edge_plain_empty() {
    // V5 — the plain empty string: "" rides as-is.
    assert_eq!(css_value(TokenValue::Plain("")), "".to_string());
}

#[test]
fn behavioral_no_escaping() {
    // V6 — NO escaping: the raw characters interpolate (the
    // template never escapes — VERBATIM).
    assert_eq!(
        css_value(TokenValue::Theme {
            light: "a)b",
            dark: "c(d"
        }),
        "light-dark(a)b, c(d)".to_string()
    );
}

#[test]
fn purity_deterministic() {
    // V7 — purity: identical inputs, identical outputs (x2).
    let run = || {
        css_value(TokenValue::Theme {
            light: "#fff",
            dark: "#000",
        })
    };
    let expected = "light-dark(#fff, #000)".to_string();
    assert_eq!(run(), expected);
    assert_eq!(run(), run());
}

#[test]
fn behavioral_leg_independence() {
    // V8 — leg independence: plain -> theme -> plain stays
    // stable (no shared state between the legs).
    let a = css_value(TokenValue::Plain("1px"));
    let b = css_value(TokenValue::Theme {
        light: "x",
        dark: "y",
    });
    let c = css_value(TokenValue::Plain("1px"));
    assert_eq!(a, "1px".to_string());
    assert_eq!(b, "light-dark(x, y)".to_string());
    assert_eq!(c, a);
}

#[test]
fn behavioral_light_dark_roles() {
    // V9 (contract-derived, stricter than the probe) — the
    // light/dark ROLES are preserved: the format puts light
    // FIRST and dark SECOND (no sorting, no normalization —
    // the swapped inputs answer the swapped template).
    let out = css_value(TokenValue::Theme {
        light: "L",
        dark: "D",
    });
    assert_eq!(out, "light-dark(L, D)".to_string());
    let swapped = css_value(TokenValue::Theme {
        light: "D",
        dark: "L",
    });
    assert_eq!(swapped, "light-dark(D, L)".to_string());
}
