// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getMostDominantColor` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1981` (Q2489): the primary
// colour; a STRING `.c` (custom) is REPLACED by the native accent colour;
// an array `.c` passes through; empty → `undefined`. Probe pins: string
// primary/middle → native stub [11,22,33]; array primary/middle → the
// array; empty → undefined. SEAM: `getNativeAccentColor` (Q2499 COMPLEX,
// not started) as `&dyn Fn() -> [f64; 3]` — BOTH original paths return RGB
// triples (:2359 blend dark / :2361 [...rgb] light). Result
// `Option<[f64; 3]>` never carries Css. Expected values pinned by local
// Node v24 host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::{get_most_dominant_color, GradientColor, GradientColorValue};
use std::cell::Cell;

fn css(s: &str) -> GradientColor {
    GradientColor {
        c: GradientColorValue::Css(s.to_string()),
        is_primary: false,
        is_custom: false,
        algorithm: String::new(),
        lightness: 50.0,
    }
}

fn css_value(s: &str) -> GradientColorValue {
    GradientColorValue::Css(s.to_string())
}

fn rgb_entry(r: f64, g: f64, b: f64, is_primary: bool) -> GradientColor {
    GradientColor {
        c: GradientColorValue::Rgb([r, g, b]),
        is_primary,
        is_custom: false,
        algorithm: String::new(),
        lightness: 50.0,
    }
}

fn native_stub() -> [f64; 3] {
    [11.0, 22.0, 33.0]
}

#[test]
fn unit_primary_string_replaced_by_native() {
    // Probe: primary .c string → getNativeAccentColor() (stub [11,22,33]).
    let string_primary = vec![
        css("a"),
        GradientColor {
            c: css_value("custom"),
            is_primary: true,
            is_custom: true,
            algorithm: String::new(),
            lightness: 50.0,
        },
    ];
    assert_eq!(
        get_most_dominant_color(&string_primary, &native_stub),
        Some([11.0, 22.0, 33.0])
    );
    // An ARRAY primary instead passes through unchanged (contrast).
    let array_primary = vec![rgb_entry(4.0, 5.0, 6.0, true)];
    assert_eq!(
        get_most_dominant_color(&array_primary, &native_stub),
        Some([4.0, 5.0, 6.0])
    );
}

#[test]
fn middle_string_replaced_by_native() {
    // Probe: no primary, middle .c string (len 3 → idx 1) → native.
    let colors = vec![css("a"), css("b"), css("c")];
    assert_eq!(
        get_most_dominant_color(&colors, &native_stub),
        Some([11.0, 22.0, 33.0])
    );
    // Probe: len 2 → middle idx 1 ("b") → native too.
    let len2 = vec![css("a"), css("b")];
    assert_eq!(
        get_most_dominant_color(&len2, &native_stub),
        Some([11.0, 22.0, 33.0])
    );
}

#[test]
fn array_passthrough() {
    // Probe: primary array → the array UNCHANGED (native NOT consulted).
    let primary_rgb = vec![rgb_entry(4.0, 5.0, 6.0, true)];
    assert_eq!(
        get_most_dominant_color(&primary_rgb, &native_stub),
        Some([4.0, 5.0, 6.0])
    );
    // Probe: middle array (len 3 → idx 1) → [0,1,0].
    let middle_rgb = vec![
        rgb_entry(1.0, 0.0, 0.0, false),
        rgb_entry(0.0, 1.0, 0.0, false),
        rgb_entry(0.0, 0.0, 7.0, false),
    ];
    assert_eq!(
        get_most_dominant_color(&middle_rgb, &native_stub),
        Some([0.0, 1.0, 0.0])
    );
}

#[test]
fn empty_returns_none() {
    // Probe: getMostDominantColor([]) → undefined — getPrimaryColor's
    // undefined passes through (`typeof undefined !== "string"`).
    assert_eq!(get_most_dominant_color(&[], &native_stub), None);
}

#[test]
fn resolver_called_only_for_strings() {
    // The native resolver fires EXACTLY on the string path (once) and NOT
    // on the array/empty paths (zero times).
    let calls = Cell::new(0usize);
    let counting = || {
        calls.set(calls.get() + 1);
        native_stub()
    };
    let string_case = vec![GradientColor {
        c: css_value("custom"),
        is_primary: true,
        is_custom: true,
        algorithm: String::new(),
        lightness: 50.0,
    }];
    assert_eq!(
        get_most_dominant_color(&string_case, &counting),
        Some([11.0, 22.0, 33.0])
    );
    assert_eq!(calls.get(), 1);
    let array_case = vec![rgb_entry(7.0, 8.0, 9.0, true)];
    assert_eq!(
        get_most_dominant_color(&array_case, &counting),
        Some([7.0, 8.0, 9.0])
    );
    assert_eq!(calls.get(), 1); // unchanged
    let empty_case: Vec<GradientColor> = vec![];
    assert_eq!(get_most_dominant_color(&empty_case, &counting), None);
    assert_eq!(calls.get(), 1); // unchanged
}

#[test]
fn result_never_carries_css() {
    // Type-level fact pinned at runtime: every Some result is an RGB
    // triple — a Css `.c` is ALWAYS replaced by the native triple, never
    // returned as-is (probe: string primary → [11,22,33], NOT "custom").
    let string_primary = vec![GradientColor {
        c: css_value("custom"),
        is_primary: true,
        is_custom: true,
        algorithm: String::new(),
        lightness: 50.0,
    }];
    let out = get_most_dominant_color(&string_primary, &native_stub);
    assert_eq!(out, Some([11.0, 22.0, 33.0]));
    assert_ne!(out, Some([0.0, 0.0, 0.0]));
    // A resolver returning something else proves the passthrough shape.
    let other_native = || [99.0, 98.0, 97.0];
    assert_eq!(
        get_most_dominant_color(&string_primary, &other_native),
        Some([99.0, 98.0, 97.0])
    );
}

#[test]
fn purity_determinism() {
    let colors = vec![css("a"), css("b"), css("c")];
    for _ in 0..3 {
        assert_eq!(
            get_most_dominant_color(&colors, &native_stub),
            Some([11.0, 22.0, 33.0])
        );
        assert_eq!(get_most_dominant_color(&[], &native_stub), None);
    }
}
