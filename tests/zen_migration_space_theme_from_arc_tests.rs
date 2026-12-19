// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `space_theme_from_arc` — arc_readers.rs
// (Q1967, B390 — the connected theme pair with arc_space_theme).
// Skeleton: scripts/new_test_bin.py; the run_ helper argument order
// mirrors the port signature structurally (class B270 closed).
use rewritten_rust::zen::migration::space_theme_from_arc;

fn run_space_theme_from_arc(
    colors: &[[f64; 3]],
    intensity: Option<f64>,
    noise: Option<f64>,
    overlay: Option<&str>,
    min_space_opacity: f64,
) -> rewritten_rust::zen::migration::ArcSpaceTheme {
    space_theme_from_arc(colors, intensity, noise, overlay, min_space_opacity)
}

// P12 — the basic shape: lightness 100 (the FIRST color shared);
// opacity 0.25 + 0.5*0.55 = 0.525; texture min(15/16, round(4)/16) =
// 0.25; textureType "grain".
#[test]
fn unit_main_behavior_basic_shape() {
    let theme = run_space_theme_from_arc(
        &[[255.0, 0.0, 0.0], [0.0, 255.0, 0.0]],
        Some(0.5),
        Some(0.25),
        Some("grain"),
        0.25,
    );
    assert_eq!(theme.kind, "gradient");
    assert_eq!(theme.opacity, 0.525);
    assert_eq!(theme.texture, 0.25);
    assert_eq!(theme.texture_type, "grain");
    assert_eq!(theme.gradient_colors.len(), 2);
}

// P12b — the entry shape: c rides raw, isCustom false, algorithm "",
// isPrimary ONLY index 0, the SHARED lightness (100 from colors[0]),
// kind "explicit-lightness".
#[test]
fn unit_entries_shape() {
    let theme = run_space_theme_from_arc(
        &[[255.0, 0.0, 0.0], [0.0, 255.0, 0.0]],
        None,
        None,
        Some("grain"),
        0.25,
    );
    let entries: Vec<(bool, &str, u8, f64)> = theme
        .gradient_colors
        .iter()
        .map(|e| {
            (
                e.is_primary,
                e.algorithm.as_str(),
                e.lightness as u8,
                e.c[0],
            )
        })
        .collect();
    assert_eq!(entries, vec![(true, "", 100, 255.0), (false, "", 100, 0.0)]);
    assert!(theme.gradient_colors.iter().all(|e| !e.is_custom));
    assert!(theme
        .gradient_colors
        .iter()
        .all(|e| e.kind == "explicit-lightness"));
}

// P13 — the null legs: intensity null -> the HARDCODED 0.5 (NOT
// derived from the slider range); noise null -> 0.
#[test]
fn behavioral_null_legs() {
    let theme = run_space_theme_from_arc(&[[255.0, 0.0, 0.0]], None, None, Some("grain"), 0.25);
    assert_eq!(theme.opacity, 0.5);
    assert_eq!(theme.texture, 0.0);
}

// P15 — the clamp legs: intensity 2.0 -> clamp 1 -> 0.8; noise 5 ->
// clamp 1 -> round(16)/16 = 1 -> min(15/16, 1) = 0.9375.
#[test]
fn edge_clamp_legs() {
    let theme = run_space_theme_from_arc(
        &[[255.0, 0.0, 0.0]],
        Some(2.0),
        Some(5.0),
        Some("grain"),
        0.25,
    );
    assert_eq!(theme.opacity, 0.8);
    assert_eq!(theme.texture, 0.9375);
}

// P16 — the CRASH-LEG fold: empty colors -> lightness 0 + empty
// gradient_colors (the callers guard colors.length at :619/:639 —
// unreachable; the JS destructuring TypeError folds).
#[test]
fn edge_empty_colors_fold() {
    let theme = run_space_theme_from_arc(&[], None, None, None, 0.25);
    assert!(theme.gradient_colors.is_empty());
    assert_eq!(theme.opacity, 0.5);
    assert_eq!(theme.texture_type, "grain");
}

// P14/P15 — the textureType legs: a null overlay -> "grain" (the ??
// leg); an UNKNOWN key -> "grain" (the map miss); a known key ->
// itself (the identity map).
#[test]
fn behavioral_texture_type_lookup() {
    let null_overlay = run_space_theme_from_arc(&[[1.0, 2.0, 3.0]], None, None, None, 0.25);
    assert_eq!(null_overlay.texture_type, "grain");
    let unknown = run_space_theme_from_arc(&[[1.0, 2.0, 3.0]], None, None, Some("weave"), 0.25);
    assert_eq!(unknown.texture_type, "grain");
    let tweed = run_space_theme_from_arc(&[[1.0, 2.0, 3.0]], None, None, Some("tweed"), 0.25);
    assert_eq!(tweed.texture_type, "tweed");
}

// P18 — the macosx platform leg: kMinSpaceOpacity 0.3 -> opacity
// 0.3 + 0.5*(0.8-0.3) = 0.55 (the HOST-EXTRACTED constant rides).
#[test]
fn behavioral_platform_leg_macosx() {
    let theme = run_space_theme_from_arc(&[[255.0, 0.0, 0.0]], Some(0.5), None, Some("grain"), 0.3);
    assert_eq!(theme.opacity, 0.55);
}

// Family: the SHARED lightness — one value derived from the FIRST
// color stamps every entry (the color_brightness-bin oracle contract,
// re-derived independently here).
#[test]
fn family_shared_lightness_oracle() {
    let colors: [[f64; 3]; 3] = [[200.0, 30.0, 10.0], [10.0, 20.0, 30.0], [90.0, 90.0, 90.0]];
    let brightest = colors[0][0].max(colors[0][1]).max(colors[0][2]);
    let oracle = ((brightest / 255.0) * 100.0 + 0.5).floor() as f64;
    let theme = run_space_theme_from_arc(&colors, None, None, None, 0.25);
    assert!(theme.gradient_colors.iter().all(|e| e.lightness == oracle));
}

// Purity: no hidden state and no mutation — repeated calls on the
// same input agree.
#[test]
fn purity_repeated_calls_stable() {
    let first = run_space_theme_from_arc(
        &[[255.0, 0.0, 0.0], [0.0, 255.0, 0.0]],
        Some(0.5),
        Some(0.25),
        Some("denim"),
        0.25,
    );
    for _ in 0..1000 {
        assert_eq!(
            run_space_theme_from_arc(
                &[[255.0, 0.0, 0.0], [0.0, 255.0, 0.0]],
                Some(0.5),
                Some(0.25),
                Some("denim"),
                0.25,
            ),
            first
        );
    }
}
