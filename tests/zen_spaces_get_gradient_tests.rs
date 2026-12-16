// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.

// Clean-room unit under test: `getGradient` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1776` (Q2476): the theme →
// CSS-gradient builder (empty/single/custom/base branches; state writes
// useAlgo/#currentLightness fire FIRST from themedColors[0] PRE-SORT;
// stable primary-first sort; 12 base stops with clamped mix t; overlay
// prepends only at len>2). The :1802 map lambda (Q2478) closes by this
// covering-method port (B079 mechanism; FINDINGS B095). Probe pins
// (/tmp/opencode/b095_probe.js G1–G16 over the b090–b092-verified
// primitive chain; Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::spaces::{get_gradient, GradientColor, GradientColorValue};

const DARK: [i32; 3] = [19, 19, 19];

fn gc(
    c: GradientColorValue,
    is_custom: bool,
    is_primary: bool,
    algorithm: &str,
    lightness: f64,
) -> GradientColor {
    GradientColor {
        c,
        is_primary,
        is_custom,
        algorithm: algorithm.to_string(),
        lightness,
    }
}

// The b092 seam-A resolver: the three pinned strings map to their
// triples; anything else falls back (→ None → [0,0,0] downstream).
fn seam(s: &str) -> Option<[f64; 3]> {
    match s {
        "rgb(100, 150, 200)" => Some([100.0, 150.0, 200.0]),
        "rgb(255, 0, 0)" => Some([255.0, 0.0, 0.0]),
        "rgb(0, 0, 255)" => Some([0.0, 0.0, 255.0]),
        "rgb(0, 255, 0)" => Some([0.0, 255.0, 0.0]),
        _ => None,
    }
}

fn entry(c: &str) -> GradientColor {
    gc(
        GradientColorValue::Css(c.to_string()),
        false,
        false,
        "a",
        1.0,
    )
}

#[test]
fn unit_empty_branch() {
    // Probe G1/G2/G6: the state writes fire BEFORE the branch (sentinel
    // reset to ""/50); opaque light → "#e9e9e9"; dark → "#131313";
    // forToolbar routes to getToolbarModifiedBase (content composed via
    // the DONE function — pinned by B086). Purity: repeated calls are
    // identical.
    for _ in 0..2 {
        let mut algo = "sentinel".to_string();
        let mut light = 99.0;
        let got = get_gradient(
            &[],
            false,
            &mut algo,
            &mut light,
            false,
            false,
            false,
            "win",
            1.0,
            DARK,
            &seam,
        );
        assert_eq!(got, GradientColorValue::Css("#e9e9e9".to_string()));
        assert_eq!(algo, "");
        assert_eq!(light, 50.0);
        let got = get_gradient(
            &[],
            false,
            &mut algo,
            &mut light,
            false,
            false,
            true,
            "win",
            1.0,
            DARK,
            &seam,
        );
        assert_eq!(got, GradientColorValue::Css("#131313".to_string()));
        let mut algo2 = String::new();
        let mut light2 = 50.0;
        let got = get_gradient(
            &[],
            true,
            &mut algo2,
            &mut light2,
            false,
            false,
            false,
            "win",
            1.0,
            DARK,
            &seam,
        );
        assert_eq!(
            got,
            GradientColorValue::Css(rewritten_rust::zen::spaces::get_toolbar_modified_base(
                false, false
            ))
        );
    }
}

#[test]
fn branch_empty_transparent_variants() {
    // Probe G3/G4/G5: the getBrowserBg lambda body (:1782-1796 — the
    // DONE get_browser_bg reuse): transparent+dark → rgba(0, 0, 0, 0.4);
    // transparent+light+linux → rgba(255, 255, 255, 0.4) (gh-15334);
    // transparent+light+other → "transparent".
    let mut algo = String::new();
    let mut light = 50.0;
    assert_eq!(
        get_gradient(
            &[],
            false,
            &mut algo,
            &mut light,
            false,
            true,
            true,
            "win",
            1.0,
            DARK,
            &seam
        ),
        GradientColorValue::Css("rgba(0, 0, 0, 0.4)".to_string())
    );
    assert_eq!(
        get_gradient(
            &[],
            false,
            &mut algo,
            &mut light,
            false,
            true,
            false,
            "linux",
            1.0,
            DARK,
            &seam
        ),
        GradientColorValue::Css("rgba(255, 255, 255, 0.4)".to_string())
    );
    assert_eq!(
        get_gradient(
            &[],
            false,
            &mut algo,
            &mut light,
            false,
            true,
            false,
            "win",
            1.0,
            DARK,
            &seam
        ),
        GradientColorValue::Css("transparent".to_string())
    );
}

#[test]
fn branch_single_color() {
    // Probe G7/G8/G9: the single entry delegates to getSingleRGBColor
    // VERBATIM — standard → "rgb(90, 134, 178)" (= the b092 P3 pin);
    // custom string → passthrough; QUIRK G9: a custom ARRAY c returns
    // the raw Rgb triple (NOT stringified — only the :1804 template
    // stringifies). State comes from the entry (G7: alg-1/42).
    let mut algo = String::new();
    let mut light = 50.0;
    let std = gc(
        GradientColorValue::Css("rgb(100, 150, 200)".to_string()),
        false,
        false,
        "alg-1",
        42.0,
    );
    assert_eq!(
        get_gradient(
            &[std],
            false,
            &mut algo,
            &mut light,
            false,
            false,
            false,
            "win",
            1.0,
            DARK,
            &seam
        ),
        GradientColorValue::Css("rgb(90, 134, 178)".to_string())
    );
    assert_eq!(algo, "alg-1");
    assert_eq!(light, 42.0);
    let custom = gc(
        GradientColorValue::Css("#abc".to_string()),
        true,
        false,
        "",
        50.0,
    );
    assert_eq!(
        get_gradient(
            &[custom.clone()],
            false,
            &mut algo,
            &mut light,
            false,
            false,
            false,
            "win",
            1.0,
            DARK,
            &seam
        ),
        GradientColorValue::Css("#abc".to_string())
    );
    let custom_array = gc(
        GradientColorValue::Rgb([1.0, 2.0, 3.0]),
        true,
        false,
        "",
        50.0,
    );
    assert_eq!(
        get_gradient(
            &[custom_array],
            false,
            &mut algo,
            &mut light,
            false,
            false,
            false,
            "win",
            1.0,
            DARK,
            &seam
        ),
        GradientColorValue::Rgb([1.0, 2.0, 3.0])
    );
}

#[test]
fn branch_custom_gradient() {
    // Probe G10/G12: any isCustom → the custom template
    // "linear-gradient(-30deg, {stop} {position}%, ...)" with positions
    // (index/(len-1))*100 — 2-entry 0/100; 4-entry
    // 0/33.33333333333333/66.66666666666666/100 (JS String of the f64).
    let mut algo = String::new();
    let mut light = 50.0;
    let two = vec![
        gc(
            GradientColorValue::Css("#aaa".to_string()),
            true,
            false,
            "a",
            1.0,
        ),
        gc(
            GradientColorValue::Css("rgb(100, 150, 200)".to_string()),
            false,
            false,
            "b",
            2.0,
        ),
    ];
    assert_eq!(
        get_gradient(
            &two, false, &mut algo, &mut light, false, false, false, "win", 1.0, DARK, &seam
        ),
        GradientColorValue::Css(
            "linear-gradient(-30deg, #aaa 0%, rgb(90, 134, 178) 100%)".to_string()
        )
    );
    let four: Vec<GradientColor> = ["#1", "#2", "#3", "#4"]
        .iter()
        .enumerate()
        .map(|(i, c)| {
            gc(
                GradientColorValue::Css(c.to_string()),
                true,
                false,
                "x",
                i as f64,
            )
        })
        .collect();
    assert_eq!(
        get_gradient(
            &four, false, &mut algo, &mut light, false, false, false, "win", 1.0, DARK, &seam
        ),
        GradientColorValue::Css(
            "linear-gradient(-30deg, #1 0%, #2 33.33333333333333%, #3 66.66666666666666%, #4 100%)"
                .to_string()
        )
    );
}

#[test]
fn branch_string_array_quirk() {
    // Probe G11 — QUIRK PINNED: the :1804 template `${getSingleRGBColor
    // (...)}` stringifies an ARRAY stop via JS String(array) — the
    // comma-joined element form ("1,2,3 0%"), NOT a bracketed/quoted
    // rendering. The ambient call site normally gives custom colours
    // string c (:2454), but the minimal schema allows Rgb+is_custom
    // (B094 C5) — the mirror handles it exactly.
    let mut algo = String::new();
    let mut light = 50.0;
    let arrays: Vec<GradientColor> = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]]
        .iter()
        .map(|rgb| gc(GradientColorValue::Rgb(*rgb), true, false, "x", 1.0))
        .collect();
    assert_eq!(
        get_gradient(
            &arrays, false, &mut algo, &mut light, false, false, false, "win", 1.0, DARK, &seam
        ),
        GradientColorValue::Css(
            "linear-gradient(-30deg, 1,2,3 0%, 4,5,6 50%, 7,8,9 100%)".to_string()
        )
    );
}

#[test]
fn branch_base_two_entries_full() {
    // Probe G13/G16 — FULL len==2 string (no overlay: the guard is
    // `> 2`; via = rgbs[2] undefined → the mixBase default null ≡
    // None): the 12 base stops bit-exact, positions i/11 (JS String),
    // and the t-clamp saturation — stops 9/10/11 (position/0.75 > 1 →
    // t=1) print the SAME colour rgb(2, 2, 227) ×3.
    let mut algo = String::new();
    let mut light = 50.0;
    let two = vec![entry("rgb(255, 0, 0)"), entry("rgb(0, 0, 255)")];
    let got = get_gradient(
        &two, false, &mut algo, &mut light, false, false, false, "win", 1.0, DARK, &seam,
    );
    let expected = "linear-gradient(var(--zen-gradient-base-angle), \
rgb(227, 2, 2) calc(var(--zen-gradient-base-start) + 0 * var(--zen-gradient-base-span)), \
rgb(202, 51, 67) calc(var(--zen-gradient-base-start) + 0.09090909090909091 * var(--zen-gradient-base-span)), \
rgb(178, 66, 97) calc(var(--zen-gradient-base-start) + 0.18181818181818182 * var(--zen-gradient-base-span)), \
rgb(154, 73, 121) calc(var(--zen-gradient-base-start) + 0.2727272727272727 * var(--zen-gradient-base-span)), \
rgb(129, 75, 142) calc(var(--zen-gradient-base-start) + 0.36363636363636365 * var(--zen-gradient-base-span)), \
rgb(104, 73, 163) calc(var(--zen-gradient-base-start) + 0.45454545454545453 * var(--zen-gradient-base-span)), \
rgb(78, 67, 183) calc(var(--zen-gradient-base-start) + 0.5454545454545454 * var(--zen-gradient-base-span)), \
rgb(51, 54, 203) calc(var(--zen-gradient-base-start) + 0.6363636363636364 * var(--zen-gradient-base-span)), \
rgb(16, 24, 222) calc(var(--zen-gradient-base-start) + 0.7272727272727273 * var(--zen-gradient-base-span)), \
rgb(2, 2, 227) calc(var(--zen-gradient-base-start) + 0.8181818181818182 * var(--zen-gradient-base-span)), \
rgb(2, 2, 227) calc(var(--zen-gradient-base-start) + 0.9090909090909091 * var(--zen-gradient-base-span)), \
rgb(2, 2, 227) calc(var(--zen-gradient-base-start) + 1 * var(--zen-gradient-base-span))) 0 0 / 100% 100% no-repeat";
    assert_eq!(got, GradientColorValue::Css(expected.to_string()));
    // G16 saturation + G13 layer count (1 — base only).
    assert!(matches!(got, GradientColorValue::Css(_)));
    if let GradientColorValue::Css(s) = &got {
        assert_eq!(s.matches("rgb(2, 2, 227)").count(), 3);
        assert_eq!(s.matches("linear-gradient(").count(), 1);
    }
}

#[test]
fn branch_base_sort_overlay_and_state_order() {
    // Probe G14/G15: len==3 → the overlay PREPENDS (65 = 64 strips +
    // base LAST; first layer "linear-gradient(180deg,"); the STABLE
    // primary-first sort moves the primary entry to rgbs[0]; the state
    // writes read themedColors[0] PRE-SORT (G15: FIRST/11 — NOT the
    // sorted SECOND/22).
    let mut algo = String::new();
    let mut light = 50.0;
    let three = vec![
        entry("rgb(255, 0, 0)"),
        entry("rgb(0, 0, 255)"),
        gc(
            GradientColorValue::Css("rgb(0, 255, 0)".to_string()),
            false,
            true,
            "c",
            3.0,
        ),
    ];
    let got = get_gradient(
        &three, false, &mut algo, &mut light, false, false, false, "win", 1.0, DARK, &seam,
    );
    assert!(matches!(got, GradientColorValue::Css(_)));
    if let GradientColorValue::Css(s) = &got {
        assert_eq!(s.matches("linear-gradient(").count(), 65);
        assert!(s.starts_with("linear-gradient(180deg,"));
        assert!(s.ends_with("no-repeat"));
    }
    let mut algo2 = String::new();
    let mut light2 = 50.0;
    let mixed_order = vec![
        gc(
            GradientColorValue::Css("rgb(255, 0, 0)".to_string()),
            false,
            false,
            "FIRST",
            11.0,
        ),
        gc(
            GradientColorValue::Css("rgb(0, 0, 255)".to_string()),
            false,
            true,
            "SECOND",
            22.0,
        ),
    ];
    let _ = get_gradient(
        &mixed_order,
        false,
        &mut algo2,
        &mut light2,
        false,
        false,
        false,
        "win",
        1.0,
        DARK,
        &seam,
    );
    assert_eq!(algo2, "FIRST");
    assert_eq!(light2, 11.0);
}
