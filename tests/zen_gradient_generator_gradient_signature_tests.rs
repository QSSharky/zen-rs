// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#gradientSignature()` —
// `src/zen/spaces/ZenGradientGenerator.mjs:2550-2557` (Q2514). Pins from
// probe b409_probe.js (T1-T7 — Node host-language reimplementation; the
// `JSON.stringify` shapes are REAL V8 output). The signature is the
// [theme, isDarkMode, accent-or-null] triple; the accent leg fires ONLY
// when colors is empty (`colors.length ? null : getNativeAccentColor()`).
// `theme_json` is the opaque host serialization (the key order is the
// host's — probe T6); `colors_len` carries the `?? []` nullish.
use rewritten_rust::zen::spaces::gradient_signature;
use std::cell::Cell;

// ---- reference (original JSON.stringify semantics) ----
// The accent triple serializes through the house js_number_to_string; for
// the test inputs (small ints/decimals) Rust's `{}` Display matches JS
// Number→String (10 → "10", 1.5 → "1.5"); the -0/NaN/Inf edges are pinned
// separately.
fn ref_num(x: f64) -> String {
    if x == 0.0 {
        return "0".to_string();
    }
    format!("{x}")
}
fn ref_gradient_signature(
    theme_json: &str,
    colors_len: usize,
    is_dark: bool,
    accent: [f64; 3],
) -> String {
    // JSON.stringify: NO separator spaces (probe T1-T7).
    let accent_str = if colors_len == 0 {
        format!(
            "[{},{},{}]",
            ref_num(accent[0]),
            ref_num(accent[1]),
            ref_num(accent[2])
        )
    } else {
        "null".to_string()
    };
    format!("[{},{},{}]", theme_json, is_dark, accent_str)
}

#[test]
fn t1_empty_colors_yields_accent_array() {
    // T1: theme {} → colors [] → accent [10,20,30]; accent called once.
    let count = Cell::new(0usize);
    let accent = [10.0, 20.0, 30.0];
    let resolver = || {
        count.set(count.get() + 1);
        accent
    };
    let sig = gradient_signature("{}", 0, true, &resolver);
    assert_eq!(sig, "[{},true,[10,20,30]]");
    assert_eq!(count.get(), 1);
    assert_eq!(sig, ref_gradient_signature("{}", 0, true, accent));
}

#[test]
fn t2_non_empty_colors_yields_null_accent_not_called() {
    // T2: colors non-empty → null; the accent leg is NOT called (laziness).
    let count = Cell::new(0usize);
    let resolver = || {
        count.set(count.get() + 1);
        [1.0, 2.0, 3.0]
    };
    let sig = gradient_signature(r#"{"gradientColors":[{"c":"red"}]}"#, 1, false, &resolver);
    assert_eq!(sig, r#"[{"gradientColors":[{"c":"red"}]},false,null]"#);
    assert_eq!(count.get(), 0);
}

#[test]
fn t3_empty_array_is_empty_length() {
    // T3: gradientColors: [] → length 0 → the accent path fires.
    let count = Cell::new(0usize);
    let resolver = || {
        count.set(count.get() + 1);
        [7.0, 8.0, 9.0]
    };
    let sig = gradient_signature(r#"{"gradientColors":[]}"#, 0, true, &resolver);
    assert_eq!(sig, r#"[{"gradientColors":[]},true,[7,8,9]]"#);
    assert_eq!(count.get(), 1);
}

#[test]
fn t4_null_gradient_colors_is_empty() {
    // T4: gradientColors: null → `?? []` → length 0 → the accent path.
    let count = Cell::new(0usize);
    let resolver = || {
        count.set(count.get() + 1);
        [4.0, 5.0, 6.0]
    };
    let sig = gradient_signature(r#"{"gradientColors":null}"#, 0, false, &resolver);
    assert_eq!(sig, r#"[{"gradientColors":null},false,[4,5,6]]"#);
    assert_eq!(count.get(), 1);
}

#[test]
fn t5_float_accent_numbers() {
    // T5: fractional accent triples serialize JS-style (1.5 → "1.5").
    let count = Cell::new(0usize);
    let accent = [1.5, 2.5, 3.0];
    let resolver = || {
        count.set(count.get() + 1);
        accent
    };
    let sig = gradient_signature("{}", 0, true, &resolver);
    assert_eq!(sig, "[{},true,[1.5,2.5,3]]");
    assert_eq!(sig, ref_gradient_signature("{}", 0, true, accent));
}

#[test]
fn t6_theme_key_order_is_preserved_opaque() {
    // T6: the theme is the opaque host serialization — the port passes
    // `theme_json` THROUGH verbatim (the key order is the host's).
    let count = Cell::new(0usize);
    let resolver = || {
        count.set(count.get() + 1);
        [1.0, 1.0, 1.0]
    };
    let sig = gradient_signature(r#"{"b":2,"a":1}"#, 0, true, &resolver);
    assert_eq!(sig, r#"[{"b":2,"a":1},true,[1,1,1]]"#);
}

#[test]
fn t7_nested_theme_object() {
    // T7: a nested theme object rides through opaquely.
    let count = Cell::new(0usize);
    let resolver = || {
        count.set(count.get() + 1);
        [0.0, 0.0, 0.0]
    };
    let sig = gradient_signature(
        r#"{"gradientColors":[{"c":[1,2,3],"isPrimary":true}]}"#,
        1,
        false,
        &resolver,
    );
    assert_eq!(
        sig,
        r#"[{"gradientColors":[{"c":[1,2,3],"isPrimary":true}]},false,null]"#
    );
    assert_eq!(count.get(), 0);
}

#[test]
fn is_dark_mode_false_literal() {
    // The isDarkMode slot serializes as the JS boolean literal.
    let count = Cell::new(0usize);
    let resolver = || {
        count.set(count.get() + 1);
        [5.0, 5.0, 5.0]
    };
    assert_eq!(
        gradient_signature("{}", 0, false, &resolver),
        "[{},false,[5,5,5]]"
    );
    assert_eq!(
        gradient_signature("{}", 0, true, &resolver),
        "[{},true,[5,5,5]]"
    );
}
