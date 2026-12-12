// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::get_accent_color_for_ui;

/// Independent test reference for original `getAccentColorForUI` + `rgbToHsl` + `hslToRgb` + `hueToRgb`.
fn reference_get_accent_color_for_ui(
    accent_color: [u8; 3],
    is_dark_mode: bool,
    instance_is_dark_mode: bool,
) -> String {
    let [r, g, b] = accent_color;
    if is_dark_mode || (r == g && g == b) {
        return format!("rgb({r}, {g}, {b})");
    }
    let (h, s, l) = reference_rgb_to_hsl(accent_color);
    let saturation = (s + 0.3).min(1.0);
    let target_lightness = if instance_is_dark_mode { 0.62 } else { 0.42 };
    let lightness = l * 0.4 + target_lightness * 0.6;
    let (r, g, b) = reference_hsl_to_rgb(h / 360.0, saturation, lightness);
    format!("rgb({r}, {g}, {b})")
}

fn reference_rgb_to_hsl([r, g, b]: [u8; 3]) -> (f64, f64, f64) {
    let r = f64::from(r) / 255.0;
    let g = f64::from(g) / 255.0;
    let b = f64::from(b) / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        ((g - b) / d) % 6.0
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    let l = (min + max) / 2.0;
    let s = if d == 0.0 {
        0.0
    } else {
        d / (1.0 - (2.0 * l - 1.0).abs())
    };
    (h * 60.0, s, l)
}

fn reference_hsl_to_rgb(h: f64, s: f64, l: f64) -> (u8, u8, u8) {
    let (r, g, b) = if s == 0.0 {
        (l, l, l)
    } else {
        let q = if l < 0.5 {
            l * (1.0 + s)
        } else {
            l + s - l * s
        };
        let p = 2.0 * l - q;
        (
            reference_hue_to_rgb(p, q, h + 1.0 / 3.0),
            reference_hue_to_rgb(p, q, h),
            reference_hue_to_rgb(p, q, h - 1.0 / 3.0),
        )
    };
    (
        reference_round(r * 255.0),
        reference_round(g * 255.0),
        reference_round(b * 255.0),
    )
}

fn reference_hue_to_rgb(p: f64, q: f64, mut t: f64) -> f64 {
    if t < 0.0 {
        t += 1.0;
    }
    if t > 1.0 {
        t -= 1.0;
    }
    if t < 1.0 / 6.0 {
        p + (q - p) * 6.0 * t
    } else if t < 0.5 {
        q
    } else if t < 2.0 / 3.0 {
        p + (q - p) * (2.0 / 3.0 - t) * 6.0
    } else {
        p
    }
}

fn reference_round(value: f64) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}

#[test]
fn unit_dark_mode_returns_original_rgb() {
    assert_eq!(
        get_accent_color_for_ui([1, 2, 3], true, false),
        "rgb(1, 2, 3)"
    );
    assert_eq!(
        get_accent_color_for_ui([80, 120, 200], true, true),
        "rgb(80, 120, 200)"
    );
}

#[test]
fn unit_grayscale_unchanged() {
    for v in [0, 1, 7, 127, 128, 255] {
        assert_eq!(
            get_accent_color_for_ui([v, v, v], false, false),
            format!("rgb({v}, {v}, {v})")
        );
        assert_eq!(
            get_accent_color_for_ui([v, v, v], false, true),
            format!("rgb({v}, {v}, {v})")
        );
    }
}

#[test]
fn unit_instance_dark_mode_uses_062_target_lightness() {
    let color = [80, 120, 200];
    assert_eq!(
        get_accent_color_for_ui(color, false, true),
        reference_get_accent_color_for_ui(color, false, true)
    );
    assert_ne!(
        get_accent_color_for_ui(color, false, true),
        get_accent_color_for_ui(color, false, false)
    );
}

#[test]
fn edge_u8_max_zero_and_all_hues_no_panic() {
    for color in [
        [0, 0, 0],
        [255, 255, 255],
        [255, 0, 0],
        [0, 255, 0],
        [0, 0, 255],
        [255, 255, 0],
        [0, 255, 255],
        [255, 0, 255],
        [255, 0, 0],
        [1, 0, 0],
    ] {
        let _ = get_accent_color_for_ui(color, false, false);
        let _ = get_accent_color_for_ui(color, false, true);
    }
    assert_eq!(
        get_accent_color_for_ui([0, 0, 0], false, false),
        "rgb(0, 0, 0)"
    );
    assert_eq!(
        get_accent_color_for_ui([255, 255, 255], false, false),
        "rgb(255, 255, 255)"
    );
}

#[test]
fn behavioral_equivalence_deterministic_grid_matches_independent_reference() {
    let values = [0, 1, 7, 80, 90, 120, 180, 200, 255];
    for &r in &values {
        for &g in &values {
            for &b in &values {
                let color = [r, g, b];
                for &is_dark_mode in &[false, true] {
                    for &instance_is_dark_mode in &[false, true] {
                        assert_eq!(
                            get_accent_color_for_ui(color, is_dark_mode, instance_is_dark_mode),
                            reference_get_accent_color_for_ui(color, is_dark_mode, instance_is_dark_mode),
                            "mismatch color={color:?} is_dark_mode={is_dark_mode} instance={instance_is_dark_mode}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn security_inert_payloads_no_unsafe_no_panic_no_unknown_kind() {
    // `u8` color + `bool`s only; no strings, DOM, URLs, commands, unknown kinds, FFI, or memory-safety input.
    let inert = [0x3c, 0x73, 0x63]; // `<sc` bytes are inert.
    assert_eq!(
        get_accent_color_for_ui(inert, true, false),
        "rgb(60, 115, 99)"
    );
    assert_eq!(
        get_accent_color_for_ui([255, 255, 255], false, false),
        reference_get_accent_color_for_ui([255, 255, 255], false, false)
    );
}
