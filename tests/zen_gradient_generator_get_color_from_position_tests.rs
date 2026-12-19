// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getColorFromPosition(x, y, type =
// undefined)` — `src/zen/spaces/ZenGradientGenerator.mjs:759`
// (Q2423 — size 46): the inverse picker geometry — the -0.2 distance
// fudge, the STRICT angle wrap, the EXPLICIT_* type gates over the
// DONE hsb_to_rgb / hsl_to_rgb anchors, the #currentLightness
// member write and the js_min/js_max clamp. Citation:
// ZenGradientGenerator.mjs:759 — the queue row Q2423 (own line,
// exact, no range). Pins from probe b337_probe.js 23/23 (Node
// host-language reimplementation; NOT original-code runs). The
// integer-channel pins are EXACT (the deterministic IEEE chains —
// the special-case atan2 answers +0/+PI universally exact; the
// rounding margins ≫ ulp drift).
use rewritten_rust::zen::spaces::gradient_generator::{
    get_color_from_position, PickerLightnessState, K_EXPLICIT_BLACKWHITE_TYPE,
    K_EXPLICIT_LIGHTNESS_TYPE,
};

// The rect (left, top, width, height) — adjusted 160×160, the centre
// (80, 80), radius 65 (padding 30).
const R: (f64, f64, f64, f64) = (0.0, 0.0, 100.0, 100.0);

fn st(lightness: f64) -> PickerLightnessState {
    PickerLightnessState {
        current_lightness: lightness,
    }
}

// GC1: the centre — the distance -0.2 fudge goes NEGATIVE →
// normalizedDistance > 1 → the lightness member writes -0 (the
// Object.is witness); the clamp collapses -0 → 0: [0, 0, 0].
#[test]
fn center_negative_distance() {
    let (next, color) = get_color_from_position(st(50.0), 51.0, 51.0, None, R);
    assert_eq!(color, [0.0, 0.0, 0.0]);
    assert!(next.current_lightness == 0.0 && next.current_lightness.is_sign_negative());
}

// GC2: the EXPLICIT_LIGHTNESS gate — the member NOT written (kept
// 50); the hsb branch; the 127.5 tie → 128 (half-up).
#[test]
fn explicit_lightness_keeps_member() {
    let (next, color) =
        get_color_from_position(st(50.0), 116.0, 51.0, Some(K_EXPLICIT_LIGHTNESS_TYPE), R);
    assert_eq!(next.current_lightness, 50.0);
    assert_eq!(color, [128.0, 127.0, 127.0]);
}

// GC3: the EXPLICIT_BLACKWHITE gate — achromatic (saturation 0);
// the member write at :785 STILL fired (46) while the local
// lightness overwrites (:791).
#[test]
fn blackwhite_achromatic_member_written() {
    let (next, color) =
        get_color_from_position(st(50.0), 81.0, 51.0, Some(K_EXPLICIT_BLACKWHITE_TYPE), R);
    assert_eq!(next.current_lightness, 46.0);
    assert_eq!(color, [117.0, 117.0, 117.0]);
}

// GC4: the angle wrap — the point (-40, -10) from the centre:
// atan2 negative → +360 (the wrapped hue answers the pinned
// blue-ish triple; the member 63).
#[test]
fn angle_wrap_negative() {
    let (next, color) = get_color_from_position(st(50.0), 11.0, 41.0, None, R);
    assert_eq!(next.current_lightness, 63.0);
    assert_eq!(color, [70.0, 209.0, 252.0]);
}

// GC5: the NaN input — the hsb NaN seam answers [NaN; 3] (the B087
// contract — JS destructuring THROWS, the port cannot); the clamp
// NaN-poisons through.
#[test]
fn nan_hsb_seam() {
    let (next, color) =
        get_color_from_position(st(50.0), 51.0, f64::NAN, Some(K_EXPLICIT_LIGHTNESS_TYPE), R);
    assert!(color[0].is_nan() && color[1].is_nan() && color[2].is_nan());
    assert_eq!(next.current_lightness, 50.0);
}

// GC6: the rect invariance — the left/top elements UNREAD (the
// QUIRK: the centre = width/2 WITHOUT the offsets): shifting the
// rect to (1000, 2000) changes NOTHING.
#[test]
fn rect_left_top_unread() {
    let (a, ca) = get_color_from_position(st(50.0), 30.0, 60.0, None, R);
    let (b, cb) =
        get_color_from_position(st(50.0), 30.0, 60.0, None, (1000.0, 2000.0, 100.0, 100.0));
    assert_eq!(ca, cb);
    assert_eq!(a.current_lightness, b.current_lightness);
    assert_eq!(a.current_lightness, 35.0);
}

// GC7: the hsb branch with the incoming member 73 — kept; the
// colour answers from lightness 73.
#[test]
fn hsb_member_kept_73() {
    let (next, color) =
        get_color_from_position(st(73.0), 116.0, 51.0, Some(K_EXPLICIT_LIGHTNESS_TYPE), R);
    assert_eq!(next.current_lightness, 73.0);
    assert_eq!(color, [186.0, 186.0, 186.0]);
}

// GC8: the radius-boundary point — normalizedDistance ~0.003 →
// lightness 100 → the achromatic WHITE [255, 255, 255] (the upper
// clamp boundary — identity).
#[test]
fn white_boundary() {
    let (next, color) =
        get_color_from_position(st(50.0), 116.0, 51.0, Some(K_EXPLICIT_BLACKWHITE_TYPE), R);
    assert_eq!(next.current_lightness, 100.0);
    assert_eq!(color, [255.0, 255.0, 255.0]);
}

// GC9: the angle EXACTLY 180 (dy = +0, dx < 0) — atan2(+0, -40) =
// +PI → 180 is NOT < 0 → NO wrap (the strict-< witness); the
// member 61.
#[test]
fn no_wrap_at_180() {
    let (next, color) = get_color_from_position(st(50.0), 11.0, 51.0, None, R);
    assert_eq!(next.current_lightness, 61.0);
    assert_eq!(color, [60.0, 251.0, 251.0]);
}

// GC10: the EXPLICIT_* constants VERBATIM (the ported literals
// :162-163).
#[test]
fn explicit_constants_verbatim() {
    assert_eq!(K_EXPLICIT_LIGHTNESS_TYPE, "explicit-lightness");
    assert_eq!(K_EXPLICIT_BLACKWHITE_TYPE, "explicit-black-white");
}
