// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `arc_space_theme` — arc_readers.rs
// (Q1964, B390 — the connected theme pair with space_theme_from_arc).
// Skeleton: scripts/new_test_bin.py; the run_ helper argument order
// mirrors the port signature structurally (class B270 closed).
use rewritten_rust::zen::migration::{arc_space_theme, space_theme_from_arc, ArcThemeResult};
use serde_json::{json, Value};

fn run_arc_space_theme(space: &Value) -> ArcThemeResult {
    arc_space_theme(space)
}

// The 8-hop chain builder (customInfo?.windowTheme?.background?
// .single?._0?.style?.color?._0 — ZenMigrationUtils.sys.mjs:170-171).
fn with_style(style: Value) -> Value {
    json!({
        "customInfo": {
            "windowTheme": {
                "background": {
                    "single": { "_0": { "style": { "color": { "_0": style } } } }
                }
            }
        }
    })
}

// The deep wrapper for the depth-cap probes (n wraps -> the color
// node sits at depth n).
fn deep(n: usize) -> Value {
    let mut node = json!({ "red": 1, "green": 1, "blue": 1 });
    for _ in 0..n {
        node = json!({ "k": node });
    }
    node
}

fn default_result() -> ArcThemeResult {
    ArcThemeResult {
        colors: Vec::new(),
        intensity: None,
        noise: None,
        overlay: None,
    }
}

// P1 — the chain breaks at hop 1 (no customInfo) -> the default.
#[test]
fn unit_default_no_custom_info() {
    assert_eq!(run_arc_space_theme(&json!({})), default_result());
}

// P3 — the blendedSingleColor leg: 0.5 -> 127.5 -> round 128; all
// three modifier legs fire.
#[test]
fn unit_blended_single_leg() {
    let space = with_style(json!({
        "blendedSingleColor": {
            "_0": {
                "color": { "red": 0.5, "green": 0.5, "blue": 0.5, "alpha": 1 },
                "modifiers": {
                    "intensityFactor": 0.5,
                    "noiseFactor": 0.25,
                    "overlay": "grain"
                }
            }
        }
    }));
    assert_eq!(
        run_arc_space_theme(&space),
        ArcThemeResult {
            colors: vec![[128.0, 128.0, 128.0]],
            intensity: Some(0.5),
            noise: Some(0.25),
            overlay: Some("grain".to_string()),
        }
    );
}

// P4 — the blendedGradient leg: baseColors THEN overlayColors (the
// order); the empty modifiers -> the null legs.
#[test]
fn unit_blended_gradient_order() {
    let space = with_style(json!({
        "blendedGradient": {
            "_0": {
                "baseColors": [{ "red": 1, "green": 0, "blue": 0 }],
                "overlayColors": [{ "red": 0, "green": 1, "blue": 0 }],
                "modifiers": {}
            }
        }
    }));
    assert_eq!(
        run_arc_space_theme(&space),
        ArcThemeResult {
            colors: vec![[255.0, 0.0, 0.0], [0.0, 255.0, 0.0]],
            intensity: None,
            noise: None,
            overlay: None,
        }
    );
}

// P7 — the visit fallback: a nested color node (0.2/0.4/0.6 ->
// 51/102/153).
#[test]
fn behavioral_visit_fallback() {
    let space = with_style(json!({ "wrapper": { "red": 0.2, "green": 0.4, "blue": 0.6 } }));
    assert_eq!(
        run_arc_space_theme(&space),
        ArcThemeResult {
            colors: vec![[51.0, 102.0, 153.0]],
            intensity: None,
            noise: None,
            overlay: None,
        }
    );
}

// P5+P6 — the dedup (two identical color nodes -> ONE) and the cap
// (4 distinct -> the first 3; kMaxSpaceColors).
#[test]
fn behavioral_dedup_and_cap() {
    let dedup = with_style(json!({ "a": { "red": 1, "green": 0, "blue": 0 },
                "b": { "red": 1, "green": 0, "blue": 0 } }));
    assert_eq!(run_arc_space_theme(&dedup).colors, vec![[255.0, 0.0, 0.0]]);
    let cap = with_style(json!({
        "a": { "red": 0, "green": 0, "blue": 0 },
        "b": { "red": 0.25, "green": 0, "blue": 0 },
        "c": { "red": 0.5, "green": 0, "blue": 0 },
        "d": { "red": 0.75, "green": 0, "blue": 0 }
    }));
    assert_eq!(
        run_arc_space_theme(&cap).colors,
        vec![[0.0, 0.0, 0.0], [64.0, 0.0, 0.0], [128.0, 0.0, 0.0]]
    );
}

// P8/P8b — the depth cap 32: a color at depth 32 FOUND; at depth 33
// NOT (the cap is checked BEFORE the push).
#[test]
fn edge_depth_cap() {
    let found = with_style(deep(32));
    assert_eq!(
        run_arc_space_theme(&found).colors,
        vec![[255.0, 255.0, 255.0]]
    );
    let capped = with_style(deep(33));
    assert!(run_arc_space_theme(&capped).colors.is_empty());
}

// P9 — the push/typeof SPLIT: {red: "abc", ...} — the `in` PRESENCE
// pushes (all three keys) but the later arc_color typeof filter nulls
// it -> NO color.
#[test]
fn edge_in_presence_vs_typeof() {
    let space = with_style(json!({ "red": "abc", "green": 0.5, "blue": 0.5 }));
    assert_eq!(run_arc_space_theme(&space), default_result());
}

// P10a/P10b — the modifier typeof gates: a STRING intensityFactor
// does NOT fire; an unknown overlay -> null; "sand" -> in the map.
#[test]
fn edge_modifiers_gates() {
    let string_factor = with_style(json!({
        "blendedSingleColor": {
            "_0": {
                "color": { "red": 1, "green": 1, "blue": 1 },
                "modifiers": { "intensityFactor": "0.5", "overlay": "unknown" }
            }
        }
    }));
    assert_eq!(
        run_arc_space_theme(&string_factor),
        ArcThemeResult {
            colors: vec![[255.0, 255.0, 255.0]],
            intensity: None,
            noise: None,
            overlay: None,
        }
    );
    let sand = with_style(json!({
        "blendedSingleColor": {
            "_0": {
                "color": { "red": 1, "green": 1, "blue": 1 },
                "modifiers": { "overlay": "sand" }
            }
        }
    }));
    assert_eq!(run_arc_space_theme(&sand).overlay, Some("sand".to_string()));
}

// P2/P2b/P11/P19 — the style gates: a STRING style fails the typeof
// leg; null fails the falsy leg; an ARRAY style PASSES (typeof [] ===
// "object") and the visit walks the elements; a mid-hop break
// (single = null) -> the default.
#[test]
fn edge_style_gates() {
    assert_eq!(
        run_arc_space_theme(&with_style(json!("not-object"))),
        default_result()
    );
    assert_eq!(
        run_arc_space_theme(&with_style(Value::Null)),
        default_result()
    );
    let array_style = with_style(json!([{ "red": 1, "green": 1, "blue": 1 }]));
    assert_eq!(
        run_arc_space_theme(&array_style).colors,
        vec![[255.0, 255.0, 255.0]]
    );
    let mid_hop = json!({
        "customInfo": { "windowTheme": { "background": { "single": null } } }
    });
    assert_eq!(run_arc_space_theme(&mid_hop), default_result());
}

// P17 — the alpha leg: alpha 0 -> the arc_color null -> no color;
// alpha 1 -> the color rides.
#[test]
fn edge_alpha_leg() {
    let space = with_style(json!({
        "a": { "red": 1, "green": 0, "blue": 0, "alpha": 0 },
        "b": { "red": 0, "green": 0, "blue": 1, "alpha": 1 }
    }));
    assert_eq!(run_arc_space_theme(&space).colors, vec![[0.0, 0.0, 255.0]]);
}

// CHAIN-WITNESS (family): the arcSpaceTheme output rides as the
// spaceThemeFromArc input (the :388/:620/:640 call-site contract,
// name-only) — the pair closes end to end.
#[test]
fn family_pair_chains_into_space_theme_from_arc() {
    let space = with_style(json!({
        "blendedGradient": {
            "_0": {
                "baseColors": [{ "red": 1, "green": 0, "blue": 0 }],
                "overlayColors": [],
                "modifiers": { "intensityFactor": 0.5 }
            }
        }
    }));
    let theme = run_arc_space_theme(&space);
    let zen = space_theme_from_arc(
        &theme.colors,
        theme.intensity,
        theme.noise,
        theme.overlay.as_deref(),
        0.25,
    );
    assert_eq!(zen.kind, "gradient");
    assert_eq!(zen.gradient_colors.len(), 1);
    assert!(zen.gradient_colors[0].is_primary);
    assert_eq!(zen.opacity, 0.525);
}

// Purity: no hidden state and no mutation — repeated calls on the
// same input agree.
#[test]
fn purity_repeated_calls_stable() {
    let space = with_style(json!({
        "blendedSingleColor": {
            "_0": {
                "color": { "red": 0.5, "green": 0.5, "blue": 0.5 },
                "modifiers": { "overlay": "denim" }
            }
        }
    }));
    let first = run_arc_space_theme(&space);
    for _ in 0..1000 {
        assert_eq!(run_arc_space_theme(&space), first);
    }
}
