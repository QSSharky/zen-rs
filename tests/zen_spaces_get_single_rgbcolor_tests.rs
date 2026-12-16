// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getSingleRGBColor` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1741` (Q2471): isCustom →
// `color.c` passthrough (Css AND Rgb variants); else colorStop via the
// `to_rgb` seam (Q2462 stand-in) with alpha_scale=1. Probe pins
// (/tmp/opencode/b092_probe.js P1–P7, Node v24 host-language
// reimplementation over the DONE color_stop chain; NOT original-code
// runs): seam A = (for_toolbar=false, allow=false, can_be=false,
// layer_intensity=1, underlay=[19,19,19]) → "rgb(90, 134, 178)";
// translucent (true, true, false, li=0) → "rgba(88, 130, 173, 0.35)";
// NO-CLAMP quirk → "rgb(266, 2, 2)" / "rgb(-42, 2, 2)".
use rewritten_rust::zen::spaces::{get_single_rgbcolor, GradientColor, GradientColorValue};
use std::cell::Cell;
use std::cell::RefCell;

const DARK: [i32; 3] = [19, 19, 19];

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
fn unit_passthrough_custom_css() {
    // Probe P1: isCustom → color.c AS-IS (Css variant); the resolver is
    // NEVER called for custom colours.
    let calls = Cell::new(0usize);
    let color = gc(GradientColorValue::Css("#abc123".to_string()), true);
    let got = get_single_rgbcolor(
        &color,
        false,
        &|_: &GradientColor| {
            calls.set(calls.get() + 1);
            [0.0; 3]
        },
        false,
        false,
        1.0,
        DARK,
    );
    assert_eq!(got, GradientColorValue::Css("#abc123".to_string()));
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_passthrough_custom_rgb() {
    // Probe P2: isCustom + Rgb variant → the triple passthrough.
    let color = gc(GradientColorValue::Rgb([1.0, 2.0, 3.0]), true);
    let got = get_single_rgbcolor(&color, false, &|_| [0.0; 3], false, false, 1.0, DARK);
    assert_eq!(got, GradientColorValue::Rgb([1.0, 2.0, 3.0]));
}

#[test]
fn unit_seam_a_css_string() {
    // Probe P3: non-custom → colorStop(to_rgb(color)) with alpha_scale=1
    // → the NON-translucent "rgb(...)" shape.
    let calls = Cell::new(0usize);
    let color = gc(
        GradientColorValue::Css("rgb(100, 150, 200)".to_string()),
        false,
    );
    let got = get_single_rgbcolor(
        &color,
        false,
        &|_: &GradientColor| {
            calls.set(calls.get() + 1);
            [100.0, 150.0, 200.0]
        },
        false,
        false,
        1.0,
        DARK,
    );
    assert_eq!(
        got,
        GradientColorValue::Css("rgb(90, 134, 178)".to_string())
    );
    assert_eq!(calls.get(), 1);
}

#[test]
fn branch_translucent_seam() {
    // Probe P5: (for_toolbar=true, allow=true) → the translucent branch,
    // li=0 → alpha = windowAlpha(0)*1 = 0.35 → "rgba(r, g, b, 0.35)".
    let color = gc(GradientColorValue::Css("#fff".to_string()), false);
    let got = get_single_rgbcolor(
        &color,
        true,
        &|_| [100.0, 150.0, 200.0],
        true,
        false,
        0.0,
        DARK,
    );
    assert_eq!(
        got,
        GradientColorValue::Css("rgba(88, 130, 173, 0.35)".to_string())
    );
}

#[test]
fn branch_range_and_fallback_values() {
    // Probe P4/P6/P7: the colorToRGBA-null fallback triple [0,0,0] →
    // "rgb(2, 2, 2)" (19·0.12 rounds to 2); NO-CLAMP quirk — out-of-range
    // and negative triples pass through composite+round verbatim.
    let color = gc(GradientColorValue::Css("#000".to_string()), false);
    let got = get_single_rgbcolor(&color, false, &|_| [0.0, 0.0, 0.0], false, false, 1.0, DARK);
    assert_eq!(got, GradientColorValue::Css("rgb(2, 2, 2)".to_string()));
    let got = get_single_rgbcolor(
        &color,
        false,
        &|_| [300.0, 0.0, 0.0],
        false,
        false,
        1.0,
        DARK,
    );
    assert_eq!(got, GradientColorValue::Css("rgb(266, 2, 2)".to_string()));
    let got = get_single_rgbcolor(
        &color,
        false,
        &|_| [-50.0, 0.0, 0.0],
        false,
        false,
        1.0,
        DARK,
    );
    assert_eq!(got, GradientColorValue::Css("rgb(-42, 2, 2)".to_string()));
}

#[test]
fn family_resolver_contract() {
    // Family: for NON-custom colours the resolver fires EXACTLY ONCE and
    // receives the same colour value (PartialEq capture); custom colours
    // never reach it.
    let seen = RefCell::new(None::<GradientColor>);
    let color = gc(GradientColorValue::Css("x".to_string()), false);
    let _ = get_single_rgbcolor(
        &color,
        false,
        &|c: &GradientColor| {
            *seen.borrow_mut() = Some(c.clone());
            [100.0, 150.0, 200.0]
        },
        false,
        false,
        1.0,
        DARK,
    );
    assert_eq!(seen.borrow().as_ref(), Some(&color));
}

#[test]
fn purity_determinism() {
    // Repeated identical calls → identical results; the alpha_scale=1
    // mirror keeps the "rgb(...)" shape (no alpha component).
    for _ in 0..3 {
        let color = gc(
            GradientColorValue::Css("rgb(100, 150, 200)".to_string()),
            false,
        );
        assert_eq!(
            get_single_rgbcolor(
                &color,
                false,
                &|_| [100.0, 150.0, 200.0],
                false,
                false,
                1.0,
                DARK
            ),
            GradientColorValue::Css("rgb(90, 134, 178)".to_string())
        );
        let custom = gc(GradientColorValue::Rgb([7.0, 8.0, 9.0]), true);
        assert_eq!(
            get_single_rgbcolor(&custom, false, &|_| [0.0; 3], false, false, 1.0, DARK),
            GradientColorValue::Rgb([7.0, 8.0, 9.0])
        );
    }
}
