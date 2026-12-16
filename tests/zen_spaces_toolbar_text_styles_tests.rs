// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `toolbarTextStyles` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1975` (Q2488): the CSS template
// `rgba(${r}, ${g}, ${b}, ${kTextOpacity})` over the selected half of
// titleColors; the one-entry map `{ "--toolbox-textcolor": value }` seams
// to the value string (key exported as TOOLBOX_TEXT_COLOR). Probe pins:
// ([255,128,0], false) → "rgba(31, 15, 0, 0.9)"; ([255,128,0], true) →
// "rgba(255, 240, 224, 0.9)"; ([0,0,0], false) → "rgba(0, 0, 0, 0.9)";
// ([0,0,0], true) → "rgba(224, 224, 224, 0.9)"; ([30,60,90], false) →
// "rgba(4, 7, 11, 0.9)"; ([255,255,255], true) → "rgba(255, 255, 255,
// 0.9)"; ([255,0,0], *) → "rgba(31, 0, 0, 0.9)"/"rgba(255, 224, 224,
// 0.9)"; String(0.9) = "0.9". Expected values pinned by local Node v24
// host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::{toolbar_text_styles, TOOLBOX_TEXT_COLOR};

#[test]
fn unit_anchors() {
    // Probe: light mode over [255, 128, 0].
    assert_eq!(
        toolbar_text_styles([255.0, 128.0, 0.0], false),
        "rgba(31, 15, 0, 0.9)"
    );
    // Probe: dark mode over the same accent.
    assert_eq!(
        toolbar_text_styles([255.0, 128.0, 0.0], true),
        "rgba(255, 240, 224, 0.9)"
    );
}

#[test]
fn black_accent_zero_rendering() {
    // Probe: ([0, 0, 0], false) → "rgba(0, 0, 0, 0.9)" — the zero
    // components render WITHOUT a sign (JS String(-0) = "0"; the Rust seam
    // normalises -0 the same way).
    assert_eq!(
        toolbar_text_styles([0.0, 0.0, 0.0], false),
        "rgba(0, 0, 0, 0.9)"
    );
    // Probe: ([0, 0, 0], true) → "rgba(224, 224, 224, 0.9)".
    assert_eq!(
        toolbar_text_styles([0.0, 0.0, 0.0], true),
        "rgba(224, 224, 224, 0.9)"
    );
    // No negative-zero artefact anywhere in the black-accent outputs.
    assert!(!toolbar_text_styles([0.0, 0.0, 0.0], false).contains("-0"));
}

#[test]
fn probe_family_values() {
    // Probe: ([30, 60, 90], false) → "rgba(4, 7, 11, 0.9)".
    assert_eq!(
        toolbar_text_styles([30.0, 60.0, 90.0], false),
        "rgba(4, 7, 11, 0.9)"
    );
    // Probe: ([255, 255, 255], true) → "rgba(255, 255, 255, 0.9)".
    assert_eq!(
        toolbar_text_styles([255.0, 255.0, 255.0], true),
        "rgba(255, 255, 255, 0.9)"
    );
    // Probe: ([255, 0, 0], false) → "rgba(31, 0, 0, 0.9); ([255, 0, 0],
    // true) → "rgba(255, 224, 224, 0.9)".
    assert_eq!(
        toolbar_text_styles([255.0, 0.0, 0.0], false),
        "rgba(31, 0, 0, 0.9)"
    );
    assert_eq!(
        toolbar_text_styles([255.0, 0.0, 0.0], true),
        "rgba(255, 224, 224, 0.9)"
    );
    // Probe: ([100, 100, 100], false) → "rgba(12, 12, 12, 0.9)"
    // (100·0.12 = 12 exactly); ([128, 128, 128], true) →
    // "rgba(240, 240, 240, 0.9)".
    assert_eq!(
        toolbar_text_styles([100.0, 100.0, 100.0], false),
        "rgba(12, 12, 12, 0.9)"
    );
    assert_eq!(
        toolbar_text_styles([128.0, 128.0, 128.0], true),
        "rgba(240, 240, 240, 0.9)"
    );
}

#[test]
fn key_constant_verbatim() {
    // The map key of the original — verbatim CSS custom-property name.
    assert_eq!(TOOLBOX_TEXT_COLOR, "--toolbox-textcolor");
    // The seam collapses the map to the value; the key rebuilds it.
    let value = toolbar_text_styles([255.0, 128.0, 0.0], false);
    let rebuilt = format!("{}: {}", TOOLBOX_TEXT_COLOR, value);
    assert_eq!(rebuilt, "--toolbox-textcolor: rgba(31, 15, 0, 0.9)");
}

#[test]
fn format_structure() {
    // Probe structure: "rgba(" prefix, comma-SPACE separators, the
    // opacity suffix ", 0.9)" (String(0.9) = "0.9"), closing paren, no
    // double spaces.
    let s = toolbar_text_styles([255.0, 128.0, 0.0], false);
    assert!(s.starts_with("rgba("));
    assert!(s.ends_with(")"));
    assert!(s.ends_with(", 0.9)"));
    assert!(!s.contains("  "));
    assert_eq!(s.matches(", ").count(), 3);
}

#[test]
fn mode_selection_only() {
    // is_dark_mode selects BETWEEN the two titleColors halves — the light
    // and dark outputs differ for non-midpoint accents.
    let accent = [200.0, 50.0, 100.0];
    let light = toolbar_text_styles(accent, false);
    let dark = toolbar_text_styles(accent, true);
    assert_ne!(light, dark);
    // Both carry the same opacity suffix.
    assert!(light.ends_with(", 0.9)"));
    assert!(dark.ends_with(", 0.9)"));
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        assert_eq!(
            toolbar_text_styles([255.0, 128.0, 0.0], false),
            "rgba(31, 15, 0, 0.9)"
        );
        assert_eq!(
            toolbar_text_styles([0.0, 0.0, 0.0], true),
            "rgba(224, 224, 224, 0.9)"
        );
    }
}
