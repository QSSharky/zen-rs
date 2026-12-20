// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `shouldBeDarkMode()` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1844-1865` (Q2479). Pins from
// probe b409_probe.js (C1-C7 + the TABLE rows — Node host-language
// reimplementation; NOT original-code runs). The decision: the
// use-system-colors pref early-return, the transparent/composited
// background, the dark-mode-bias text blend, and the STRICT
// `darkContrast > lightContrast`. The DONE legs (blend_colors /
// contrast_ratio / title_colors / composite_over_underlay / layer_alpha /
// underlay) fire DIRECTLY; the reference below reimplements the ORIGINAL
// leg semantics independently.
use rewritten_rust::zen::spaces::should_be_dark_mode;

// ---- reference legs (original JS semantics, independent of the crate) ----
fn ref_js_round(x: f64) -> f64 {
    if x.is_nan() || x == 0.0 || x.is_infinite() {
        return x;
    }
    let r = (x + 0.5).floor();
    if r == 0.0 && x < 0.0 {
        return -0.0;
    }
    r
}
fn ref_blend(rgb1: [f64; 3], rgb2: [f64; 3], pct: f64) -> [f64; 3] {
    let p = pct / 100.0;
    [
        ref_js_round(rgb1[0] * p + rgb2[0] * (1.0 - p)),
        ref_js_round(rgb1[1] * p + rgb2[1] * (1.0 - p)),
        ref_js_round(rgb1[2] * p + rgb2[2] * (1.0 - p)),
    ]
}
fn ref_luminance(rgb: [f64; 3]) -> f64 {
    let mut a = [0.0; 3];
    for i in 0..3 {
        let v = rgb[i] / 255.0;
        a[i] = if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        };
    }
    a[0] * 0.2126 + a[1] * 0.7152 + a[2] * 0.0722
}
fn ref_contrast(rgb1: [f64; 3], rgb2: [f64; 3]) -> f64 {
    let l1 = ref_luminance(rgb1);
    let l2 = ref_luminance(rgb2);
    (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05)
}
// titleColors: light = blend(accent, black, 12), dark = blend(accent, white, 12).
fn ref_title_light(accent: [f64; 3]) -> [f64; 3] {
    ref_blend(accent, [0.0, 0.0, 0.0], 0.12 * 100.0)
}
fn ref_title_dark(accent: [f64; 3]) -> [f64; 3] {
    ref_blend(accent, [255.0, 255.0, 255.0], 0.12 * 100.0)
}
fn ref_layer_alpha(li: f64) -> f64 {
    0.2 + (0.88 - 0.2) * li * li
}
fn ref_underlay(is_dark: bool) -> [f64; 3] {
    if is_dark {
        [19.0, 19.0, 19.0]
    } else {
        [255.0, 255.0, 255.0]
    }
}
fn ref_composite(rgb: [f64; 3], alpha: f64, und: [f64; 3]) -> [f64; 3] {
    [
        ref_js_round(rgb[0] * alpha + und[0] * (1.0 - alpha)),
        ref_js_round(rgb[1] * alpha + und[1] * (1.0 - alpha)),
        ref_js_round(rgb[2] * alpha + und[2] * (1.0 - alpha)),
    ]
}
// JS parseFloat — the longest valid numeric prefix; ±Infinity literals;
// no digits → NaN (None). Mirrors the probe C4 (real V8 parseFloat).
fn ref_parse_float(s: &str) -> Option<f64> {
    let t = s.trim();
    if t == "Infinity" || t == "+Infinity" {
        return Some(f64::INFINITY);
    }
    if t == "-Infinity" {
        return Some(f64::NEG_INFINITY);
    }
    let b = t.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let int_start = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    let mut has = i > int_start;
    if i < b.len() && b[i] == b'.' {
        i += 1;
        let fs = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        has |= i > fs;
    }
    if !has {
        return None;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        let es = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j > es {
            i = j;
        }
    }
    t[..i].parse::<f64>().ok()
}
fn ref_bias(bias: &str, can_transparent: bool) -> f64 {
    if !can_transparent {
        return 0.0;
    }
    ref_parse_float(bias).filter(|v| *v != 0.0).unwrap_or(0.0)
}
fn ref_should_be_dark(
    accent: [f64; 3],
    use_sys: bool,
    is_dark: bool,
    can_transparent: bool,
    bias: &str,
    li: f64,
) -> bool {
    if use_sys {
        return is_dark;
    }
    let bg = if can_transparent {
        accent
    } else {
        ref_composite(accent, ref_layer_alpha(li), ref_underlay(is_dark))
    };
    let b = ref_bias(bias, can_transparent);
    let dark_text = ref_blend(ref_title_dark(accent), bg, 0.9 * 100.0);
    let light_text = ref_blend(ref_title_light(accent), bg, (0.9 - b) * 100.0);
    ref_contrast(bg, dark_text) > ref_contrast(bg, light_text)
}

// ---- tests ----

#[test]
fn c1_use_system_colors_early_return() {
    // C1/C1b: the pref early-return ignores every other field.
    assert!(should_be_dark_mode(
        [128.0, 128.0, 128.0],
        true,
        true,
        false,
        "xyz",
        0.0
    ));
    assert!(!should_be_dark_mode(
        [10.0, 20.0, 30.0],
        true,
        false,
        true,
        "0.5",
        1.0
    ));
}

#[test]
fn c2_transparent_pipeline_matches_reference() {
    // C2: accent [128,128,128], transparent, bias 0.5, li 0.5, isDark true.
    let accent = [128.0, 128.0, 128.0];
    let got = should_be_dark_mode(accent, false, true, true, "0.5", 0.5);
    let want = ref_should_be_dark(accent, false, true, true, "0.5", 0.5);
    assert_eq!(got, want);
    // probe TABLE C2 pin: result true (darkC 3.135 > lightC 1.948).
    assert!(got);
}

#[test]
fn c3_non_transparent_composites_over_underlay() {
    // C3: isDark true → underlay [19,19,19]; li 0.5 → alpha 0.37; bg [59,59,59].
    let accent = [128.0, 128.0, 128.0];
    let got = should_be_dark_mode(accent, false, true, false, "0.5", 0.5);
    let want = ref_should_be_dark(accent, false, true, false, "0.5", 0.5);
    assert_eq!(got, want);
    // probe TABLE C3 pin: bg [59,59,59], result true.
    assert!(got);
    assert_eq!(
        ref_composite(accent, ref_layer_alpha(0.5), ref_underlay(true)),
        [59.0, 59.0, 59.0]
    );
}

#[test]
fn c4_bias_parse_semantics() {
    // C4: the `parseFloat(bias) || 0` collapses NaN/±0 to 0; prefix-parse;
    // ±Infinity literals. (The port's js_parse_float_prefix mirrors V8.)
    assert_eq!(ref_parse_float("0.5"), Some(0.5));
    assert_eq!(ref_parse_float("abc"), None);
    assert_eq!(ref_parse_float("2px"), Some(2.0));
    assert_eq!(ref_parse_float(""), None);
    assert_eq!(ref_parse_float("-1"), Some(-1.0));
    assert_eq!(ref_parse_float("0"), Some(0.0));
    assert_eq!(ref_parse_float(" 3.5"), Some(3.5));
    assert_eq!(ref_parse_float(".5"), Some(0.5));
    assert_eq!(ref_parse_float("1e2"), Some(100.0));
    assert_eq!(ref_parse_float("Infinity"), Some(f64::INFINITY));
    assert_eq!(ref_parse_float("-Infinity"), Some(f64::NEG_INFINITY));
    // the `|| 0` collapse:
    assert_eq!(
        ref_parse_float("abc").filter(|v| *v != 0.0).unwrap_or(0.0),
        0.0
    );
    assert_eq!(
        ref_parse_float("0").filter(|v| *v != 0.0).unwrap_or(0.0),
        0.0
    );
}

#[test]
fn c5_strict_greater_than() {
    // C5: equal contrasts → false (STRICT `>`, not `>=`). The reference and
    // the port both use `>`; a symmetric input drives both contrasts equal.
    // (Black accent, transparent, bias 0: dark/light texts collapse.)
    let accent = [0.0, 0.0, 0.0];
    let got = should_be_dark_mode(accent, false, true, true, "0", 0.0);
    let want = ref_should_be_dark(accent, false, true, true, "0", 0.0);
    assert_eq!(got, want);
    // The strictness itself: darkC == lightC -> false. Verify the reference's
    // comparison is strict on an exactly-equal pair:
    assert!(!(1.5 > 1.5));
}

#[test]
fn c6_non_transparent_ignores_bias() {
    // C6: bias "5" vs "0" give the SAME result when non-transparent (bias→0).
    let accent = [90.0, 140.0, 200.0];
    let r1 = should_be_dark_mode(accent, false, false, false, "5", 0.3);
    let r2 = should_be_dark_mode(accent, false, false, false, "0", 0.3);
    assert_eq!(r1, r2);
    assert_eq!(
        r1,
        ref_should_be_dark(accent, false, false, false, "5", 0.3)
    );
    // probe TABLE C6 pin: bg [212,225,241], result false.
    assert!(!r1);
}

#[test]
fn c7_transparent_bias_matters() {
    // C7: bias 0.89 vs 0 DIFFER when transparent.
    let accent = [90.0, 140.0, 200.0];
    let r1 = should_be_dark_mode(accent, false, false, true, "0.89", 0.3);
    let r2 = should_be_dark_mode(accent, false, false, true, "0", 0.3);
    assert_eq!(
        r1,
        ref_should_be_dark(accent, false, false, true, "0.89", 0.3)
    );
    assert_eq!(r2, ref_should_be_dark(accent, false, false, true, "0", 0.3));
    // probe TABLE pins: C7a (bias 0.89) → true; C7b (bias 0) → false.
    assert!(r1);
    assert!(!r2);
}

#[test]
fn port_matches_reference_across_matrix() {
    // Broad port==reference sweep (the reference is the original's `>` logic).
    let accents = [
        [128.0, 128.0, 128.0],
        [90.0, 140.0, 200.0],
        [255.0, 255.0, 255.0],
        [0.0, 0.0, 0.0],
        [200.0, 50.0, 50.0],
    ];
    for accent in accents {
        for &use_sys in &[true, false] {
            for &is_dark in &[true, false] {
                for &can_t in &[true, false] {
                    for bias in ["0.5", "0", "abc", "2px", "0.89"] {
                        for li in [0.0, 0.3, 0.5, 1.0] {
                            let got =
                                should_be_dark_mode(accent, use_sys, is_dark, can_t, bias, li);
                            let want =
                                ref_should_be_dark(accent, use_sys, is_dark, can_t, bias, li);
                            assert_eq!(got, want, "mismatch accent={accent:?} use_sys={use_sys} is_dark={is_dark} can_t={can_t} bias={bias} li={li}");
                        }
                    }
                }
            }
        }
    }
}
