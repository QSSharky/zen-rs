// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `fixTheme` —
// `src/zen/spaces/ZenGradientGenerator.mjs:2302` (Q2495): if no entry has
// truthy `isPrimary` AND the array is non-empty, set
// `gradientColors[0].isPrimary = true`; returns the same object. Probe
// pins: no primary → [true, false]; primary ANYWHERE (even later) →
// untouched; empty → no crash; missing isPrimary fields → falsy → set.
// Expected values pinned by local Node v24 host-language probes; NOT
// original-code runs.
use rewritten_rust::zen::spaces::{fix_theme, GradientColor, GradientColorValue, Theme};

fn theme_with(entries: Vec<(bool, bool)>) -> Theme<GradientColor> {
    Theme {
        kind: "gradient",
        gradient_colors: entries
            .into_iter()
            .map(|(is_primary, is_custom)| GradientColor {
                c: GradientColorValue::Css("x".to_string()),
                is_primary,
                is_custom,
                algorithm: String::new(),
                lightness: 50.0,
            })
            .collect(),
        opacity: 0.5,
        texture: 0.0,
        texture_type: "grain",
    }
}

#[test]
fn unit_no_primary_sets_first() {
    // Probe: fixTheme({gradientColors: [C(a), C(b)]}) → isPrimary [true,
    // false]; returns the SAME object (probe: fixTheme(t) === t — the
    // address mirror, taken before/after the call to dodge the reborrow).
    let mut theme = theme_with(vec![(false, false), (false, false)]);
    let addr_in = &theme as *const Theme<GradientColor> as usize;
    let returned = fix_theme(&mut theme);
    let addr_out = returned as *const Theme<GradientColor> as usize;
    assert_eq!(addr_in, addr_out);
    assert!(theme.gradient_colors[0].is_primary);
    assert!(!theme.gradient_colors[1].is_primary);
}

#[test]
fn existing_primary_untouched() {
    // Probe: [C(a, true), C(b)] → [true, false] — find hits, no change.
    let mut theme = theme_with(vec![(true, false), (false, false)]);
    fix_theme(&mut theme);
    assert!(theme.gradient_colors[0].is_primary);
    assert!(!theme.gradient_colors[1].is_primary);
    // Probe: primary LATER in the array — [0] stays FALSE
    // ([C(a), C(b,true), C(c,true)] → [false, true, true]).
    let mut later = theme_with(vec![(false, false), (true, false), (true, false)]);
    fix_theme(&mut later);
    assert!(!later.gradient_colors[0].is_primary);
    assert!(later.gradient_colors[1].is_primary);
    assert!(later.gradient_colors[2].is_primary);
}

#[test]
fn empty_array_no_crash() {
    // Probe: fixTheme({gradientColors: []}) → [] — the `length`
    // truthiness guard prevents the [0] index (JS short-circuit
    // `!find(...) && length`).
    let mut theme = theme_with(vec![]);
    fix_theme(&mut theme);
    assert!(theme.gradient_colors.is_empty());
}

#[test]
fn single_entry() {
    // One entry, no primary → set; one entry with primary → untouched.
    let mut solo = theme_with(vec![(false, false)]);
    fix_theme(&mut solo);
    assert!(solo.gradient_colors[0].is_primary);
    let mut solo_primary = theme_with(vec![(true, false)]);
    fix_theme(&mut solo_primary);
    assert!(solo_primary.gradient_colors[0].is_primary);
}

#[test]
fn mutation_scope_only_is_primary() {
    // Only `is_primary` changes; `c` and `is_custom` survive.
    let mut theme = Theme {
        kind: "gradient",
        gradient_colors: vec![
            GradientColor {
                c: GradientColorValue::Rgb([1.0, 2.0, 3.0]),
                is_primary: false,
                is_custom: true,
                algorithm: String::new(),
                lightness: 50.0,
            },
            GradientColor {
                c: GradientColorValue::Css("z".to_string()),
                is_primary: false,
                is_custom: false,
                algorithm: String::new(),
                lightness: 50.0,
            },
        ],
        opacity: 0.7,
        texture: 3.5,
        texture_type: "noise",
    };
    fix_theme(&mut theme);
    assert!(theme.gradient_colors[0].is_primary);
    assert_eq!(
        theme.gradient_colors[0].c,
        GradientColorValue::Rgb([1.0, 2.0, 3.0])
    );
    assert!(theme.gradient_colors[0].is_custom);
    assert!(!theme.gradient_colors[1].is_primary);
    // The rest of the theme is untouched.
    assert_eq!(theme.opacity, 0.7);
    assert_eq!(theme.texture, 3.5);
    assert_eq!(theme.texture_type, "noise");
    assert_eq!(theme.kind, "gradient");
}

#[test]
fn idempotence() {
    // Fixing twice: the second call FINDS the primary set by the first →
    // no further change (probe-consistent: `find` hits → skip).
    let mut theme = theme_with(vec![(false, false), (false, false)]);
    fix_theme(&mut theme);
    let once = theme.gradient_colors[0].is_primary;
    fix_theme(&mut theme);
    assert!(once);
    assert_eq!(theme.gradient_colors[0].is_primary, once);
    assert!(!theme.gradient_colors[1].is_primary);
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        let mut theme = theme_with(vec![(false, false), (false, false)]);
        fix_theme(&mut theme);
        assert!(theme.gradient_colors[0].is_primary);
        assert!(!theme.gradient_colors[1].is_primary);
    }
}
