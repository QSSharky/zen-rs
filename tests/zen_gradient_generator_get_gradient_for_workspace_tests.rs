// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getGradientForWorkspace()` —
// `src/zen/spaces/ZenGradientGenerator.mjs:2559-2615` (Q2515). Pins from
// probe b409_probe.js (D1-D14 — Node host-language reimplementation). The
// orchestrator: the signature check, the state save/set/restore around the
// gradient computation, the dominant/native-accent fallback, the explicit
// dark-mode decision, the palette assembly, and the cache write. The DONE
// legs fire DIRECTLY; these tests use PREDICTABLE inputs (a grayscale
// primary colour → a grayscale `get_accent_color_for_ui` result; the
// `use_system_colors` early-return → a deterministic `shouldBeDarkMode`)
// and pin the orchestrator STRUCTURE (cache, save/restore, branches,
// palette) rather than re-deriving every leg.
use rewritten_rust::zen::spaces::{
    get_gradient_for_workspace, GradientCacheCarrier, GradientColor, GradientColorValue,
    GradientGenFacts, WorkspaceGradientFacts, WorkspaceThemeFacts,
};

fn gc(rgb: [f64; 3], is_primary: bool) -> GradientColor {
    GradientColor {
        c: GradientColorValue::Rgb(rgb),
        is_primary,
        is_custom: false,
        algorithm: String::new(),
        lightness: 50.0,
    }
}
// The colour_to_rgba FFI seam — unused by the hex accent path the tests take.
fn no_color_to_rgba(_s: &str) -> Option<[f64; 3]> {
    None
}
fn gen_facts(is_dark: bool, legacy: bool, use_sys: bool) -> GradientGenFacts<'static> {
    GradientGenFacts {
        is_dark_mode: is_dark,
        is_legacy_version: legacy,
        can_be_transparent: false,
        layer_intensity: 0.5,
        allow_transparency_on_sidebar: false,
        platform: "linux",
        dark_mode_bias: "0.5",
        use_system_colors: use_sys,
        accent_color_pref: "#ff0000",
        color_to_rgba: &no_color_to_rgba,
    }
}

#[test]
fn d1_full_run_explicit_mode() {
    // D1: colours non-empty + Rgb primary + !legacy + use_system_colors →
    // the explicit dark-mode branch; a grayscale primary → a grayscale
    // accent result.
    let colors = [gc([100.0, 100.0, 100.0], true)];
    let theme = WorkspaceThemeFacts {
        gradient_colors: &colors,
        opacity: Some(0.7),
        lightness: Some(60.0),
        texture: None,
        texture_type: None,
        raw_json: r#"{"gradientColors":[{"c":[100,100,100]}],"opacity":0.7,"lightness":60}"#,
    };
    let ws = WorkspaceGradientFacts {
        uuid: "w1",
        theme: Some(&theme),
    };
    let gen = gen_facts(false, false, true);
    let mut state = GradientCacheCarrier::new();
    let entry = get_gradient_for_workspace(&ws, true, &gen, &mut state);
    // use_system_colors early-return → is_dark_mode = gen.is_dark_mode = false.
    assert!(!entry.is_dark_mode);
    // !default && !legacy → the explicit branch.
    assert!(entry.is_explicit_mode);
    // a grayscale [100,100,100] → "rgb(100, 100, 100)" (either branch).
    assert_eq!(entry.primary_color, "rgb(100, 100, 100)");
    assert_eq!(entry.grain, 0.0);
    assert_eq!(entry.grain_texture, "grain");
    assert!(entry.gradient.is_some());
    assert!(entry.toolbar_gradient.is_some());
    // the signature: colours non-empty → the accent slot is null.
    assert!(entry.signature.ends_with(",false,null]"));
    // palette: the primary rides through; the toolbox text is an rgba string.
    assert_eq!(entry.palette_styles.zen_primary_color, "rgb(100, 100, 100)");
    assert!(entry.palette_styles.toolbox_textcolor.starts_with("rgba("));
    // the cache stores the entry under the uuid.
    assert_eq!(state.gradients_cache.get("w1"), Some(&entry));
}

#[test]
fn d2_cache_hit_returns_stored_entry() {
    // Two identical calls: the cache holds ONE entry; the second returns an
    // equal value (the Rust port returns a clone — the JS identity quirk is
    // recorded, D13).
    let colors = [gc([100.0, 100.0, 100.0], true)];
    let theme = WorkspaceThemeFacts {
        gradient_colors: &colors,
        opacity: None,
        lightness: None,
        texture: None,
        texture_type: None,
        raw_json: "{}",
    };
    let ws = WorkspaceGradientFacts {
        uuid: "w1",
        theme: Some(&theme),
    };
    let gen = gen_facts(false, false, true);
    let mut state = GradientCacheCarrier::new();
    let e1 = get_gradient_for_workspace(&ws, true, &gen, &mut state);
    let e2 = get_gradient_for_workspace(&ws, true, &gen, &mut state);
    assert_eq!(e1, e2);
    assert_eq!(state.gradients_cache.len(), 1);
}

#[test]
fn d3_signature_differs_recomputes() {
    // D3: a different theme → a different signature → a recompute (the cache
    // entry is replaced under the same uuid).
    let colors_a = [gc([100.0, 100.0, 100.0], true)];
    let colors_b = [gc([50.0, 60.0, 70.0], true)];
    let theme_a = WorkspaceThemeFacts {
        gradient_colors: &colors_a,
        opacity: None,
        lightness: None,
        texture: None,
        texture_type: None,
        raw_json: r#"{"gradientColors":[100]}"#,
    };
    let theme_b = WorkspaceThemeFacts {
        gradient_colors: &colors_b,
        opacity: None,
        lightness: None,
        texture: None,
        texture_type: None,
        raw_json: r#"{"gradientColors":[50]}"#,
    };
    let ws_a = WorkspaceGradientFacts {
        uuid: "w1",
        theme: Some(&theme_a),
    };
    let ws_b = WorkspaceGradientFacts {
        uuid: "w1",
        theme: Some(&theme_b),
    };
    let gen = gen_facts(false, false, true);
    let mut state = GradientCacheCarrier::new();
    let e1 = get_gradient_for_workspace(&ws_a, true, &gen, &mut state);
    let e2 = get_gradient_for_workspace(&ws_b, true, &gen, &mut state);
    assert_ne!(e1.signature, e2.signature);
    // [50,60,70] is not grayscale → a non-grayscale accent result.
    assert_ne!(e2.primary_color, "rgb(100, 100, 100)");
}

#[test]
fn d4_get_gradient_false_then_true_recomputes() {
    // D4: the first call (getGradient=false) stores gradient=None; the
    // second (getGradient=true) misses the cache (`!(true && !None)`) and
    // recomputes → gradient becomes Some.
    let colors = [gc([100.0, 100.0, 100.0], true)];
    let theme = WorkspaceThemeFacts {
        gradient_colors: &colors,
        opacity: None,
        lightness: None,
        texture: None,
        texture_type: None,
        raw_json: "{}",
    };
    let ws = WorkspaceGradientFacts {
        uuid: "w1",
        theme: Some(&theme),
    };
    let gen = gen_facts(false, false, true);
    let mut state = GradientCacheCarrier::new();
    let e1 = get_gradient_for_workspace(&ws, false, &gen, &mut state);
    assert!(e1.gradient.is_none());
    let e2 = get_gradient_for_workspace(&ws, true, &gen, &mut state);
    assert!(e2.gradient.is_some());
}

#[test]
fn d5_get_gradient_false_yields_none_gradients() {
    // D5: getGradient=false → both gradient slots stay None.
    let colors = [gc([100.0, 100.0, 100.0], true)];
    let theme = WorkspaceThemeFacts {
        gradient_colors: &colors,
        opacity: None,
        lightness: None,
        texture: None,
        texture_type: None,
        raw_json: "{}",
    };
    let ws = WorkspaceGradientFacts {
        uuid: "w1",
        theme: Some(&theme),
    };
    let gen = gen_facts(false, false, true);
    let mut state = GradientCacheCarrier::new();
    let entry = get_gradient_for_workspace(&ws, false, &gen, &mut state);
    assert!(entry.gradient.is_none());
    assert!(entry.toolbar_gradient.is_none());
}

#[test]
fn d6_default_theme_skips_explicit() {
    // D6: colours empty → the dominant is None → the default-theme path:
    // is_explicit_mode stays false, is_dark_mode is UNCHANGED (the
    // shouldBeDarkMode leg is skipped).
    let colors: [GradientColor; 0] = [];
    let theme = WorkspaceThemeFacts {
        gradient_colors: &colors,
        opacity: None,
        lightness: None,
        texture: None,
        texture_type: None,
        raw_json: "{}",
    };
    let ws = WorkspaceGradientFacts {
        uuid: "w1",
        theme: Some(&theme),
    };
    let gen = gen_facts(true, false, false);
    let mut state = GradientCacheCarrier::new();
    let entry = get_gradient_for_workspace(&ws, true, &gen, &mut state);
    assert!(!entry.is_explicit_mode);
    assert!(entry.is_dark_mode); // == gen.is_dark_mode (unchanged)
}

#[test]
fn d7_legacy_version_skips_should_be_dark() {
    // D7: isLegacyVersion=true → the explicit branch is skipped even with a
    // non-null dominant: is_explicit_mode false, is_dark_mode unchanged.
    let colors = [gc([100.0, 100.0, 100.0], true)];
    let theme = WorkspaceThemeFacts {
        gradient_colors: &colors,
        opacity: None,
        lightness: None,
        texture: None,
        texture_type: None,
        raw_json: "{}",
    };
    let ws = WorkspaceGradientFacts {
        uuid: "w1",
        theme: Some(&theme),
    };
    let gen = gen_facts(false, true, false); // legacy=true, use_sys=false
    let mut state = GradientCacheCarrier::new();
    let entry = get_gradient_for_workspace(&ws, true, &gen, &mut state);
    assert!(!entry.is_explicit_mode);
    assert!(!entry.is_dark_mode); // == gen.is_dark_mode (unchanged)
}

#[test]
fn d8_state_save_restore() {
    // D8: the carrier state is saved before the computation and restored
    // after (the getGradient leg's internal writes are rolled back).
    let colors = [gc([100.0, 100.0, 100.0], true)];
    let theme = WorkspaceThemeFacts {
        gradient_colors: &colors,
        opacity: Some(0.9),
        lightness: Some(80.0),
        texture: None,
        texture_type: None,
        raw_json: "{}",
    };
    let ws = WorkspaceGradientFacts {
        uuid: "w1",
        theme: Some(&theme),
    };
    let gen = gen_facts(false, false, true);
    let mut state = GradientCacheCarrier::new();
    state.current_opacity = 0.33;
    state.current_lightness = 77.0;
    state.use_algo = "PREV".to_string();
    let _entry = get_gradient_for_workspace(&ws, true, &gen, &mut state);
    assert_eq!(state.current_opacity, 0.33);
    assert_eq!(state.current_lightness, 77.0);
    assert_eq!(state.use_algo, "PREV");
}

#[test]
fn d9_grain_defaults_and_values() {
    // D9: grain ← theme.texture ?? 0; grainTexture ← theme.textureType ??
    // "grain".
    let colors = [gc([100.0, 100.0, 100.0], true)];
    let theme_tex = WorkspaceThemeFacts {
        gradient_colors: &colors,
        opacity: None,
        lightness: None,
        texture: Some(0.3),
        texture_type: Some("noise"),
        raw_json: "{}",
    };
    let ws_tex = WorkspaceGradientFacts {
        uuid: "a",
        theme: Some(&theme_tex),
    };
    let theme_plain = WorkspaceThemeFacts {
        gradient_colors: &colors,
        opacity: None,
        lightness: None,
        texture: None,
        texture_type: None,
        raw_json: "{}",
    };
    let ws_plain = WorkspaceGradientFacts {
        uuid: "b",
        theme: Some(&theme_plain),
    };
    let gen = gen_facts(false, false, true);
    let mut state = GradientCacheCarrier::new();
    let e1 = get_gradient_for_workspace(&ws_tex, true, &gen, &mut state);
    assert_eq!(e1.grain, 0.3);
    assert_eq!(e1.grain_texture, "noise");
    let e2 = get_gradient_for_workspace(&ws_plain, true, &gen, &mut state);
    assert_eq!(e2.grain, 0.0);
    assert_eq!(e2.grain_texture, "grain");
}

#[test]
fn d10_absent_theme_uses_empty_defaults() {
    // D10: workspace.theme absent → the `theme ?? {}` collapse: empty
    // colours → the default-theme path; no panic; the signature uses "{}".
    let ws = WorkspaceGradientFacts {
        uuid: "w1",
        theme: None,
    };
    let gen = gen_facts(false, false, false);
    let mut state = GradientCacheCarrier::new();
    let entry = get_gradient_for_workspace(&ws, true, &gen, &mut state);
    // colours empty → the accent slot fires (the signature is not null).
    assert!(entry.signature.starts_with("[{},false,"));
    assert!(!entry.is_explicit_mode); // default theme
}

#[test]
fn d12_cache_hit_when_get_gradient_false() {
    // D12: two getGradient=false calls — the second HITS the cache
    // (`!(false && ...)` is true) even though the stored gradient is None.
    let colors = [gc([100.0, 100.0, 100.0], true)];
    let theme = WorkspaceThemeFacts {
        gradient_colors: &colors,
        opacity: None,
        lightness: None,
        texture: None,
        texture_type: None,
        raw_json: "{}",
    };
    let ws = WorkspaceGradientFacts {
        uuid: "w1",
        theme: Some(&theme),
    };
    let gen = gen_facts(false, false, true);
    let mut state = GradientCacheCarrier::new();
    let e1 = get_gradient_for_workspace(&ws, false, &gen, &mut state);
    let e2 = get_gradient_for_workspace(&ws, false, &gen, &mut state);
    assert!(e2.gradient.is_none()); // the cached None rides through
    assert_eq!(e1, e2);
}

#[test]
fn d14_palette_styles_assembly() {
    // D14: palette_styles = { ...toolbarTextStyles, "--zen-primary-color" }.
    let colors = [gc([100.0, 100.0, 100.0], true)];
    let theme = WorkspaceThemeFacts {
        gradient_colors: &colors,
        opacity: None,
        lightness: None,
        texture: None,
        texture_type: None,
        raw_json: "{}",
    };
    let ws = WorkspaceGradientFacts {
        uuid: "w1",
        theme: Some(&theme),
    };
    let gen = gen_facts(false, false, true);
    let mut state = GradientCacheCarrier::new();
    let entry = get_gradient_for_workspace(&ws, true, &gen, &mut state);
    // the primary colour rides into the palette under --zen-primary-color.
    assert_eq!(entry.palette_styles.zen_primary_color, entry.primary_color);
    // the toolbox text is the rgba(...) string from toolbar_text_styles.
    assert!(entry.palette_styles.toolbox_textcolor.starts_with("rgba("));
    assert!(entry.palette_styles.toolbox_textcolor.ends_with(')'));
}
