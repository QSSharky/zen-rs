// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.

// Clean-room unit under test: `colorToRGB` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1621` (Q2462): non-string c
// → the raw triple passthrough; string c → the InspectorUtils seam
// (None ≡ falsy → [0,0,0]). isCustom is IRRELEVANT (probe C5 quirk).
// Probe pins (/tmp/opencode/b094_probe.js C1–C6, Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::{color_to_rgb, GradientColor, GradientColorValue};

fn gc(c: GradientColorValue, is_custom: bool) -> GradientColor {
    GradientColor {
        c,
        is_primary: false,
        is_custom,
        algorithm: String::new(),
        lightness: 50.0,
    }
}

#[test]
fn unit_rgb_passthrough() {
    // Probe C1: the non-string branch — the triple verbatim; the seam
    // is NEVER called.
    let calls = std::cell::Cell::new(0usize);
    let color = gc(GradientColorValue::Rgb([1.0, 2.0, 3.0]), false);
    let got = color_to_rgb(&color, &|_| {
        calls.set(calls.get() + 1);
        None
    });
    assert_eq!(got, [1.0, 2.0, 3.0]);
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_css_seam_hit() {
    // Probe C2: the string branch — the seam result passes through.
    let color = gc(
        GradientColorValue::Css("rgb(100, 150, 200)".to_string()),
        false,
    );
    let got = color_to_rgb(&color, &|_| Some([100.0, 150.0, 200.0]));
    assert_eq!(got, [100.0, 150.0, 200.0]);
}

#[test]
fn branch_seam_none_fallback() {
    // Probe C3: falsy (null/undefined ≡ None at the seam boundary) →
    // the [0,0,0] fallback.
    let color = gc(GradientColorValue::Css("#000".to_string()), false);
    assert_eq!(color_to_rgb(&color, &|_| None), [0.0, 0.0, 0.0]);
}

#[test]
fn branch_seam_receives_c_verbatim() {
    // Probe C4: the seam receives the c STRING verbatim (the JS
    // first-argument passthrough).
    let seen = std::cell::RefCell::new(String::new());
    let color = gc(GradientColorValue::Css("rgb(7, 8, 9)".to_string()), false);
    let got = color_to_rgb(&color, &|s| {
        *seen.borrow_mut() = s.to_string();
        Some([7.0, 8.0, 9.0])
    });
    assert_eq!(got, [7.0, 8.0, 9.0]);
    assert_eq!(*seen.borrow(), "rgb(7, 8, 9)");
}

#[test]
fn family_is_custom_ignored() {
    // Probe C5 — QUIRK PINNED: isCustom is IRRELEVANT here — the
    // `typeof c` check is the ONLY branch (contrast getSingleRGBColor's
    // isCustom passthrough, which fires BEFORE colorToRGB is reached).
    let calls = std::cell::Cell::new(0usize);
    let custom_rgb = gc(GradientColorValue::Rgb([4.0, 5.0, 6.0]), true);
    assert_eq!(
        color_to_rgb(&custom_rgb, &|_| {
            calls.set(calls.get() + 1);
            None
        }),
        [4.0, 5.0, 6.0]
    );
    let custom_css = gc(GradientColorValue::Css("#fff".to_string()), true);
    assert_eq!(
        color_to_rgb(&custom_css, &|_| Some([1.0, 2.0, 3.0])),
        [1.0, 2.0, 3.0]
    );
    assert_eq!(calls.get(), 0);
}

#[test]
fn domain_channel_values() {
    // Domain: arbitrary channel values round-trip EXACTLY (NO clamp —
    // the B092 family convention); probe C6: a truthy zero result takes
    // the object path → [0,0,0] (output-indistinguishable from the
    // fallback — NOT a second branch).
    let color = gc(GradientColorValue::Css("#x".to_string()), false);
    assert_eq!(
        color_to_rgb(&color, &|_| Some([-10.0, 300.0, 255.5])),
        [-10.0, 300.0, 255.5]
    );
    assert_eq!(
        color_to_rgb(&color, &|_| Some([0.0, 0.0, 0.0])),
        [0.0, 0.0, 0.0]
    );
}

#[test]
fn purity_determinism() {
    // Repeated identical calls → identical results.
    let css = gc(GradientColorValue::Css("c".to_string()), false);
    let rgb = gc(GradientColorValue::Rgb([9.0, 8.0, 7.0]), false);
    for _ in 0..3 {
        assert_eq!(
            color_to_rgb(&css, &|_| Some([1.0, 2.0, 3.0])),
            [1.0, 2.0, 3.0]
        );
        assert_eq!(color_to_rgb(&rgb, &|_| None), [9.0, 8.0, 7.0]);
    }
}
