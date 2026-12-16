// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getTheme` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1867` (Q2480, STATIC method):
// `{ type: "gradient", gradientColors: colors ? colors.filter(color =>
// color) : [], opacity, texture, textureType }`. Probe pins: defaults
// (opacity 0.5, texture 0, textureType "grain"); key order type,
// gradientColors, opacity, texture, textureType; filter drops undefined/
// null entries; `getTheme(null)` ≡ `getTheme()` (empty). SEAM: by-value
// `Vec<Option<T>>` (None ≡ undefined/null; falsy-scalar divergence
// recorded — out of domain). Expected values pinned by local Node v24
// host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::{
    get_theme, GradientColor, GradientColorValue, Theme, K_DEFAULT_TEXTURE,
};

fn css(c: &str) -> GradientColor {
    GradientColor {
        c: GradientColorValue::Css(c.to_string()),
        is_primary: false,
        is_custom: false,
        algorithm: String::new(),
        lightness: 50.0,
    }
}

fn rgb(r: f64, g: f64, b: f64) -> GradientColor {
    GradientColor {
        c: GradientColorValue::Rgb([r, g, b]),
        is_primary: false,
        is_custom: false,
        algorithm: String::new(),
        lightness: 50.0,
    }
}

#[test]
fn unit_defaults_mirror() {
    // Probe: getTheme() → {"type":"gradient","gradientColors":[],
    // "opacity":0.5,"texture":0,"textureType":"grain"} — the JS default
    // parameters; the Rust caller passes them explicitly.
    let theme: Theme<GradientColor> = get_theme(vec![], 0.5, 0.0, K_DEFAULT_TEXTURE);
    assert_eq!(theme.kind, "gradient");
    assert!(theme.gradient_colors.is_empty());
    assert_eq!(theme.opacity, 0.5);
    assert_eq!(theme.texture, 0.0);
    assert_eq!(theme.texture_type, "grain");
    assert_eq!(K_DEFAULT_TEXTURE, "grain");
}

#[test]
fn null_and_empty_collapse() {
    // Probe: getTheme(null) ≡ getTheme() — both render an EMPTY
    // gradientColors (the `colors ? ... : []` falsy branch); the Rust
    // seam collapses null/undefined to the empty vec (same RESULT).
    let null_seam: Theme<GradientColor> = get_theme(vec![], 0.5, 0.0, K_DEFAULT_TEXTURE);
    let empty_seam: Theme<GradientColor> = get_theme(vec![], 0.5, 0.0, K_DEFAULT_TEXTURE);
    assert_eq!(null_seam, empty_seam);
    assert_eq!(null_seam.gradient_colors.len(), 0);
    // An empty vec through the SAME call shape as a populated one.
    let populated = get_theme(vec![Some(css("a"))], 0.5, 0.0, K_DEFAULT_TEXTURE);
    assert_eq!(populated.gradient_colors.len(), 1);
}

#[test]
fn filter_drops_none_entries() {
    // Probe: [c1, undefined, c2] → [c1, c2]; [c1, null, c2] → [c1, c2].
    let theme = get_theme(
        vec![Some(css("a")), None, Some(css("b"))],
        0.5,
        0.0,
        K_DEFAULT_TEXTURE,
    );
    assert_eq!(theme.gradient_colors.len(), 2);
    assert_eq!(theme.gradient_colors[0], css("a"));
    assert_eq!(theme.gradient_colors[1], css("b"));
    // All-None → empty (the JS all-undefined array filters to []).
    let all_none: Theme<GradientColor> = get_theme(vec![None, None], 0.5, 0.0, K_DEFAULT_TEXTURE);
    assert!(all_none.gradient_colors.is_empty());
}

#[test]
fn parameter_passthrough() {
    // Probe: getTheme([c], 0.7, 3.5, 'noise') → opacity 0.7, texture 3.5,
    // textureType "noise" — plain passthrough; kind stays "gradient".
    let theme = get_theme(vec![Some(css("a"))], 0.7, 3.5, "noise");
    assert_eq!(theme.opacity, 0.7);
    assert_eq!(theme.texture, 3.5);
    assert_eq!(theme.texture_type, "noise");
    assert_eq!(theme.kind, "gradient");
    // Fractional texture (the rotation-derived values :615/:623 domain).
    let frac: Theme<GradientColor> = get_theme(vec![], 0.5, 3.14159, K_DEFAULT_TEXTURE);
    assert_eq!(frac.texture, 3.14159);
}

#[test]
fn entry_preservation_generic() {
    // Entries pass through BY VALUE, unchanged — the generic T preserves
    // any entry schema (the call site's 7-field objects :2453-2462).
    let a_val = rgb(1.0, 2.0, 3.0);
    let mut b_val = css("b");
    b_val.is_primary = true;
    b_val.is_custom = true;
    let a_expect = a_val.clone();
    let b_expect = b_val.clone();
    let theme = get_theme(vec![Some(a_val), Some(b_val)], 0.5, 0.0, K_DEFAULT_TEXTURE);
    assert_eq!(theme.gradient_colors[0], a_expect);
    assert_eq!(theme.gradient_colors[1], b_expect);
    // The generic works for non-entry types too (schema freedom).
    let ints: Theme<u32> = get_theme(vec![Some(1), None, Some(3)], 0.5, 0.0, K_DEFAULT_TEXTURE);
    assert_eq!(ints.gradient_colors, vec![1, 3]);
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        let theme = get_theme(vec![Some(css("a")), None], 0.5, 0.0, K_DEFAULT_TEXTURE);
        assert_eq!(theme.kind, "gradient");
        assert_eq!(theme.gradient_colors.len(), 1);
        assert_eq!(theme.opacity, 0.5);
    }
}

#[test]
fn ownership_seam_consumes_input() {
    // The by-value seam CONSUMES the vec (JS filter creates a NEW array —
    // the input array is never mutated in JS either).
    let mut input = vec![Some(css("a")), None];
    let theme = get_theme(std::mem::take(&mut input), 0.5, 0.0, K_DEFAULT_TEXTURE);
    assert!(input.is_empty()); // consumed
    assert_eq!(theme.gradient_colors.len(), 1);
}
