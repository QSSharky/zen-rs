// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `boost_data_from_shared` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:860` (Q0565 — size 59,
// SYNC — CLOSES the §9 seam row #144: the DONE callers
// on_boost_info_button_pressed + on_get_pressed (share_dialog.rs)
// wait on it). Pins from probe b284_probe.js G1-G13 (Node v24
// host-language reimplementation; NOT original-code runs). The
// CHAIN-WITNESS is BUILT-IN: ALL THREE callees ride as the REAL
// DONE ports (get_empty_boost_entry Q0536 / sanitize_shared_css
// Q0567 B283 / is_safe_shared_selector Q0568 — the B275-B284 D6
// pattern). Citation: ZenBoostsManager.sys.mjs:860 — the queue row
// Q0565 (exact line, no ranges).
use std::cell::RefCell;
use std::collections::HashMap;

use rewritten_rust::zen::boosts::manager_ops::{
    boost_data_from_shared, get_empty_boost_entry, is_safe_shared_selector, sanitize_shared_css,
    DotPos, EmptyBoostData, SharedValue,
};

/// The run — the logging harness (the accessor logs get:<key>; the
/// THREE real DONE callees wire the seams).
fn run_conv(
    log: &RefCell<Vec<String>>,
    data: HashMap<&str, SharedValue>,
    name: Option<&str>,
) -> EmptyBoostData {
    boost_data_from_shared(
        |key| {
            log.borrow_mut().push(format!("get:{key}"));
            data.get(key).cloned()
        },
        name,
        // The REAL Q0536 DONE port (the template provider).
        get_empty_boost_entry,
        // The REAL Q0567 (B283) DONE port.
        |s| sanitize_shared_css(Some(&s)),
        // The REAL Q0568 DONE port.
        is_safe_shared_selector,
    )
}

fn map(pairs: Vec<(&str, SharedValue)>) -> HashMap<&str, SharedValue> {
    pairs.into_iter().collect()
}

// G1 happy: ALL 19 keys with matching types — the 19 accessor calls
// IN TEMPLATE ORDER + the 7 post-loop legs; the result = the data
// values (changeWasMade → true post-loop).
#[test]
fn conv_happy_full() {
    let log = RefCell::new(Vec::<String>::new());
    let data = map(vec![
        ("boostName", SharedValue::Str("Shared".to_string())),
        ("dotAngleDeg", SharedValue::Number(100.0)),
        (
            "dotPos",
            SharedValue::Object(vec![
                ("x".to_string(), SharedValue::Number(0.1)),
                ("y".to_string(), SharedValue::Number(0.2)),
            ]),
        ),
        ("dotDistance", SharedValue::Number(0.5)),
        ("secondaryDotAngleDegDelta", SharedValue::Number(30.0)),
        (
            "secondaryDotPos",
            SharedValue::Object(vec![
                ("x".to_string(), SharedValue::Number(0.3)),
                ("y".to_string(), SharedValue::Number(0.4)),
            ]),
        ),
        ("brightness", SharedValue::Number(0.6)),
        ("saturation", SharedValue::Number(0.7)),
        ("contrast", SharedValue::Number(0.8)),
        ("fontFamily", SharedValue::Str("Arial".to_string())),
        ("enableColorBoost", SharedValue::Bool(true)),
        ("smartInvert", SharedValue::Bool(true)),
        ("autoTheme", SharedValue::Bool(true)),
        (
            "textCaseOverride",
            SharedValue::Str("uppercase".to_string()),
        ),
        ("sizeOverride", SharedValue::Number(1.25)),
        (
            "zapSelectors",
            SharedValue::Array(vec![SharedValue::Str("a".to_string())]),
        ),
        (
            "focusSelectors",
            SharedValue::Array(vec![SharedValue::Str("b".to_string())]),
        ),
        ("customCSS", SharedValue::Str("color: red".to_string())),
        ("changeWasMade", SharedValue::Bool(false)),
    ]);
    let ret = run_conv(&log, data, None);
    let gets: Vec<String> = log
        .borrow()
        .iter()
        .filter(|l| l.starts_with("get:"))
        .cloned()
        .collect();
    assert_eq!(gets.len(), 19, "the 19 accessor calls");
    assert_eq!(gets[0], "get:boostName", "the template declaration order");
    assert_eq!(gets[18], "get:changeWasMade", "the LAST key");
    assert_eq!(
        ret,
        EmptyBoostData {
            boost_name: "Shared".to_string(),
            dot_angle_deg: 100.0,
            dot_pos: DotPos { x: 0.1, y: 0.2 },
            dot_distance: 0.5,
            secondary_dot_angle_deg_delta: 30.0,
            secondary_dot_pos: DotPos { x: 0.3, y: 0.4 },
            brightness: 0.6,
            saturation: 0.7,
            contrast: 0.8,
            font_family: "Arial".to_string(),
            enable_color_boost: true,
            smart_invert: true,
            auto_theme: true,
            text_case_override: "uppercase".to_string(),
            size_override: 1.25,
            zap_selectors: vec!["a".to_string()],
            focus_selectors: vec!["b".to_string()],
            custom_css: "color: red".to_string(),
            change_was_made: true,
        }
    );
}

// G2 null data (empty map → ALL accessors None): every field
// SKIPPED (sameShape rejects undefined for every template type) —
// result = template + post-loop; changeWasMade → true.
#[test]
fn conv_null_data_template() {
    let log = RefCell::new(Vec::<String>::new());
    let ret = run_conv(&log, map(vec![]), None);
    assert_eq!(
        log.borrow()
            .iter()
            .filter(|l| l.starts_with("get:"))
            .count(),
        19,
        "the accessor STILL rides 19× (the host returns None)"
    );
    let mut expected = get_empty_boost_entry().boost_data;
    expected.change_was_made = true;
    assert_eq!(ret, expected, "the template + the post-loop writes");
}

// G3 string→Number conversion: "0.75" → 0.75; "42px" → NaN →
// isFinite false → TEMPLATE 0.91; " 1.5 " → trim → 1.5; "" / "   "
// (trim FALSY — no conversion → sameShape fail → SKIP) → template.
#[test]
fn conv_string_to_number() {
    let log = RefCell::new(Vec::<String>::new());
    let data = map(vec![("dotDistance", SharedValue::Str("0.75".to_string()))]);
    assert_eq!(run_conv(&log, data, None).dot_distance, 0.75);
    let data = map(vec![("dotDistance", SharedValue::Str("42px".to_string()))]);
    assert_eq!(run_conv(&log, data, None).dot_distance, 0.91);
    let data = map(vec![("dotDistance", SharedValue::Str(" 1.5 ".to_string()))]);
    assert_eq!(run_conv(&log, data, None).dot_distance, 1.5);
    let data = map(vec![("dotDistance", SharedValue::Str("".to_string()))]);
    assert_eq!(run_conv(&log, data, None).dot_distance, 0.91);
    let data = map(vec![("dotDistance", SharedValue::Str("   ".to_string()))]);
    assert_eq!(run_conv(&log, data, None).dot_distance, 0.91);
}

// G4 number passthrough + non-finite: 0.3 → 0.3; "abc" → NaN →
// template 0.5.
#[test]
fn conv_number_passthrough() {
    let log = RefCell::new(Vec::<String>::new());
    let data = map(vec![("brightness", SharedValue::Number(0.3))]);
    assert_eq!(run_conv(&log, data, None).brightness, 0.3);
    let data = map(vec![("brightness", SharedValue::Str("abc".to_string()))]);
    assert_eq!(run_conv(&log, data, None).brightness, 0.5);
}

// G5 string fields: boostName "Shared" → kept; fontFamily "Arial"
// → kept; fontFamily "Arial; url(x)" — the post-loop regex FAILS
// (; ( ) not in the class) → "".
#[test]
fn conv_string_fields() {
    let log = RefCell::new(Vec::<String>::new());
    let data = map(vec![("boostName", SharedValue::Str("Shared".to_string()))]);
    assert_eq!(run_conv(&log, data, None).boost_name, "Shared");
    let data = map(vec![("fontFamily", SharedValue::Str("Arial".to_string()))]);
    assert_eq!(run_conv(&log, data, None).font_family, "Arial");
    let data = map(vec![(
        "fontFamily",
        SharedValue::Str("Arial; url(x)".to_string()),
    )]);
    assert_eq!(run_conv(&log, data, None).font_family, "");
}

// G6 bool fields: true → kept; "true" (string) → sameShape fail →
// SKIP → template false.
#[test]
fn conv_bool_fields() {
    let log = RefCell::new(Vec::<String>::new());
    let data = map(vec![("enableColorBoost", SharedValue::Bool(true))]);
    assert!(run_conv(&log, data, None).enable_color_boost);
    let data = map(vec![("smartInvert", SharedValue::Str("true".to_string()))]);
    assert!(!run_conv(&log, data, None).smart_invert);
}

// G7 object merge: {x: 0.9} → {x: 0.9, y: 0.66} (y template);
// {x: "0.9"} (string) → typeof mismatch → SKIP → template;
// {x: 0.9, z: 1} — z NOT in template → skip; [1,2] (ARRAY —
// sameShape passes typeof "object") → INDEX keys never in {x,y} →
// TEMPLATE COPY (the G7 quirk).
#[test]
fn conv_object_merge() {
    let log = RefCell::new(Vec::<String>::new());
    let data = map(vec![(
        "dotPos",
        SharedValue::Object(vec![("x".to_string(), SharedValue::Number(0.9))]),
    )]);
    assert_eq!(
        run_conv(&log, data, None).dot_pos,
        DotPos { x: 0.9, y: 0.66 }
    );
    let data = map(vec![(
        "dotPos",
        SharedValue::Object(vec![("x".to_string(), SharedValue::Str("0.9".to_string()))]),
    )]);
    assert_eq!(
        run_conv(&log, data, None).dot_pos,
        DotPos { x: 0.76, y: 0.66 }
    );
    let data = map(vec![(
        "dotPos",
        SharedValue::Object(vec![
            ("x".to_string(), SharedValue::Number(0.9)),
            ("z".to_string(), SharedValue::Number(1.0)),
        ]),
    )]);
    assert_eq!(
        run_conv(&log, data, None).dot_pos,
        DotPos { x: 0.9, y: 0.66 }
    );
    let data = map(vec![(
        "dotPos",
        SharedValue::Array(vec![SharedValue::Number(1.0), SharedValue::Number(2.0)]),
    )]);
    assert_eq!(
        run_conv(&log, data, None).dot_pos,
        DotPos { x: 0.76, y: 0.66 },
        "the ARRAY-on-object quirk: the template copy"
    );
}

// G8 array filter: ["a", 1, "b", {}] → strings only ["a","b"];
// "notarray" → sameShape fail → SKIP → [].
#[test]
fn conv_array_filter() {
    let log = RefCell::new(Vec::<String>::new());
    let data = map(vec![(
        "zapSelectors",
        SharedValue::Array(vec![
            SharedValue::Str("a".to_string()),
            SharedValue::Number(1.0),
            SharedValue::Str("b".to_string()),
            SharedValue::Object(vec![]),
        ]),
    )]);
    assert_eq!(
        run_conv(&log, data, None).zap_selectors,
        vec!["a".to_string(), "b".to_string()]
    );
    let data = map(vec![(
        "focusSelectors",
        SharedValue::Str("notarray".to_string()),
    )]);
    assert!(run_conv(&log, data, None).focus_selectors.is_empty());
}

// G9 post-loop REAL mirrors (the B283/Q0568 ports ride the seams):
// customCSS "@import url(x); color: red" → sanitize → "  color: red"
// (the @import-match incl. the ; → " " — the space AFTER the ;
// rides + the replacement space); zapSelectors ["a{}b", " ok "] →
// isSafe → [" ok "].
#[test]
fn conv_post_loop_real_mirrors() {
    let log = RefCell::new(Vec::<String>::new());
    let data = map(vec![
        (
            "customCSS",
            SharedValue::Str("@import url(x); color: red".to_string()),
        ),
        (
            "zapSelectors",
            SharedValue::Array(vec![
                SharedValue::Str("a{}b".to_string()),
                SharedValue::Str(" ok ".to_string()),
            ]),
        ),
    ]);
    let ret = run_conv(&log, data, None);
    assert_eq!(ret.custom_css, "  color: red");
    assert_eq!(ret.zap_selectors, vec![" ok ".to_string()]);
}

// G10 textCaseOverride whitelist: "uppercase" → kept; "italic" →
// "none".
#[test]
fn conv_text_case_whitelist() {
    let log = RefCell::new(Vec::<String>::new());
    let data = map(vec![(
        "textCaseOverride",
        SharedValue::Str("uppercase".to_string()),
    )]);
    assert_eq!(run_conv(&log, data, None).text_case_override, "uppercase");
    let data = map(vec![(
        "textCaseOverride",
        SharedValue::Str("italic".to_string()),
    )]);
    assert_eq!(run_conv(&log, data, None).text_case_override, "none");
}

// G11 name fallback: "Shared Name" → boostName; name null → the
// POST-LOOP boostName (data "X" survives); name "" → falsy → the
// post-loop value.
#[test]
fn conv_name_fallback() {
    let log = RefCell::new(Vec::<String>::new());
    let data = map(vec![("boostName", SharedValue::Str("X".to_string()))]);
    assert_eq!(
        run_conv(&log, data.clone(), Some("Shared Name")).boost_name,
        "Shared Name"
    );
    assert_eq!(run_conv(&log, data.clone(), None).boost_name, "X");
    assert_eq!(run_conv(&log, data, Some("")).boost_name, "X");
}

// G12 changeWasMade: data false → the loop writes false → the
// POST-LOOP true OVERWRITES (unconditional).
#[test]
fn conv_change_was_made_overwrite() {
    let log = RefCell::new(Vec::<String>::new());
    let data = map(vec![("changeWasMade", SharedValue::Bool(false))]);
    assert!(run_conv(&log, data, None).change_was_made);
    let data = map(vec![("changeWasMade", SharedValue::Bool(true))]);
    assert!(run_conv(&log, data, None).change_was_made);
}

// G13 purity: identical input twice — identical result; ×1000 runs
// (the convention).
#[test]
fn conv_purity_1000_calls() {
    let log1 = RefCell::new(Vec::<String>::new());
    let data = map(vec![
        ("dotDistance", SharedValue::Str("0.75".to_string())),
        (
            "zapSelectors",
            SharedValue::Array(vec![
                SharedValue::Str("a".to_string()),
                SharedValue::Str(" b ".to_string()),
            ]),
        ),
    ]);
    let out1 = run_conv(&log1, data.clone(), Some("N"));
    for _ in 0..1000 {
        let log = RefCell::new(Vec::<String>::new());
        assert_eq!(
            run_conv(&log, data.clone(), Some("N")),
            out1,
            "purity violated"
        );
    }
}
