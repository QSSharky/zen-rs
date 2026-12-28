// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `mergeZenTokens()` —
// `src/zen/tokens/tokens.mjs:98-125` (Q3043 — size 22, medium): the
// categories-table merger. Carrier domain: the table rides an ORDERED
// pair list (`Object.entries` insertion order — B269 precedent); each
// Zen token's value rides a `serde_json::Value` (the `unknown` JS leg —
// the number stays a number, M11; the B362 host-stringify convention is
// NOT applied here because merge is a distinct function with a faithful
// carrier). `loadZenTokens()` IO + the CATEGORY_GROUPS expansion ride
// the HOST (B348 host-extract). `css_value` (B362/Q3042) is REUSED for
// the theme leg (the light-dark template — no dup). Pins from probe
// b270_probe.js M1-M12 (Node host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::tokens::css_ops::TokenValue;
#[allow(unused_imports)]
use rewritten_rust::zen::tokens::merge_ops::{merge_zen_tokens, CategoryEntry, MergeToken};
use serde_json::{json, Value};

fn base_table() -> Vec<(&'static str, Vec<CategoryEntry>)> {
    vec![
        (
            "text-color",
            vec![CategoryEntry {
                name: "--firefox-text".to_string(),
                value: json!("CanvasText"),
            }],
        ),
        ("background-color", vec![]),
    ]
}

fn tok(
    name: &'static str,
    file: &'static str,
    cats: &'static [&'static str],
    value: Value,
    external: bool,
) -> MergeToken<'static> {
    MergeToken {
        name,
        file,
        categories: cats,
        value,
        external,
    }
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_m1_basic_append_and_empty_stays() {
    // M1: the token appends to the existing category; the empty category
    // stays empty (copied as-is).
    let out = merge_zen_tokens(
        &base_table(),
        &[tok(
            "--zen-accent",
            "zen.tokens.json",
            &["text-color"],
            json!("#8fbcbb"),
            false,
        )],
    )
    .expect("known category");
    assert_eq!(out[0].1.len(), 2);
    assert_eq!(out[0].1[1].name, "--zen-accent");
    assert_eq!(out[0].1[1].value, json!("#8fbcbb"));
    assert_eq!(out[1].1.len(), 0);
}

#[test]
fn edge_m2_unknown_category_throws_verbatim() {
    // M2 (QUIRK PIN): unknown category -> Err with the VERBATIM message
    // `${file}: ${name} uses unknown category "${category}"`.
    let err = merge_zen_tokens(
        &base_table(),
        &[tok(
            "--zen-bad",
            "zen.tokens.json",
            &["nope"],
            json!("x"),
            false,
        )],
    )
    .expect_err("unknown category");
    assert_eq!(
        err,
        "zen.tokens.json: --zen-bad uses unknown category \"nope\""
    );
}

#[test]
fn unit_m3_external_is_empty_object() {
    // M3 (QUIRK PIN): external -> value = {} (an EMPTY object; the key
    // EXISTS — not undefined/null).
    let out = merge_zen_tokens(
        &base_table(),
        &[tok(
            "--zen-ext",
            "ext.tokens.json",
            &["text-color"],
            json!(null),
            true,
        )],
    )
    .expect("known category");
    let v = &out[0].1[1].value;
    assert_eq!(v, &Value::Object(serde_json::Map::new()));
}

#[test]
fn unit_m4_object_value_light_dark() {
    // M4: the object value leg -> the VERBATIM light-dark() template
    // (comma-SPACE separator — B362 css_value reuse).
    let out = merge_zen_tokens(
        &base_table(),
        &[tok(
            "--zen-theme",
            "zen.tokens.json",
            &["background-color"],
            json!({"light": "#ffffff", "dark": "#1a1a1a"}),
            false,
        )],
    )
    .expect("known category");
    assert_eq!(out[1].1[0].value, json!("light-dark(#ffffff, #1a1a1a)"));
}

#[test]
fn unit_m5_push_order_is_token_order() {
    // M5: two tokens in one category -> the push order = the token order.
    let out = merge_zen_tokens(
        &base_table(),
        &[
            tok("--t1", "f.json", &["text-color"], json!("v1"), false),
            tok("--t2", "f.json", &["text-color"], json!("v2"), false),
        ],
    )
    .expect("known categories");
    assert_eq!(out[0].1[1].name, "--t1");
    assert_eq!(out[0].1[2].name, "--t2");
}

#[test]
fn unit_m6_multi_category_pushes_to_each() {
    // M6: a multi-category token pushes to EACH category in the
    // token.categories order.
    let out = merge_zen_tokens(
        &base_table(),
        &[tok(
            "--multi",
            "f.json",
            &["background-color", "text-color"],
            json!("mv"),
            false,
        )],
    )
    .expect("known categories");
    assert_eq!(out[0].1[1].name, "--multi"); // text-color
    assert_eq!(out[1].1[0].name, "--multi"); // background-color
}

#[test]
fn edge_m7_empty_input_array_is_valid_target() {
    // M7 (QUIRK PIN): the empty input array `[]` is TRUTHY in JS — a
    // valid push target (the `!merged[category]` check is presence-only).
    let out = merge_zen_tokens(
        &base_table(),
        &[tok(
            "--after-empty",
            "f.json",
            &["background-color"],
            json!("ae"),
            false,
        )],
    )
    .expect("known category");
    assert_eq!(out[1].1.len(), 1);
    assert_eq!(out[1].1[0].name, "--after-empty");
}

#[test]
fn edge_m8_empty_table_throws() {
    // M8: an empty table + any token -> the category is unknown -> Err.
    let err = merge_zen_tokens(
        &[],
        &[tok("--x", "f.json", &["text-color"], json!("v"), false)],
    )
    .expect_err("empty table");
    assert_eq!(err, "f.json: --x uses unknown category \"text-color\"");
}

#[test]
fn unit_m9_key_order_is_input_order() {
    // M9: the output key order = the Object.entries insertion order.
    let out = merge_zen_tokens(&[("zeta", vec![]), ("alpha", vec![]), ("mid", vec![])], &[])
        .expect("no tokens");
    let keys: Vec<&str> = out.iter().map(|(k, _)| *k).collect();
    assert_eq!(keys, vec!["zeta", "alpha", "mid"]);
}

#[test]
fn edge_m10_entry_values_copied_independent() {
    // M10 (DIVERGENCE PIN): JS `[...tokens]` copies the ARRAY but the
    // entry objects are SHARED (SHARED-REF). The Rust carrier CLONES the
    // entries (Value deep-copy) — the shared-reference aliasing is NOT
    // representable (recorded divergence, B362 language-diff convention).
    // The pin: the copy PRESERVES the entry value.
    let table = vec![(
        "color",
        vec![CategoryEntry {
            name: "orig".to_string(),
            value: json!(1),
        }],
    )];
    let out = merge_zen_tokens(&table, &[]).expect("no tokens");
    assert_eq!(out[0].1[0].name, "orig");
    assert_eq!(out[0].1[0].value, json!(1));
    // The TokenValue import is exercised by the theme leg above; keep the
    // reference live so the css_ops dependency is explicit.
    let _tv = TokenValue::Plain("x");
}

#[test]
fn unit_m11_number_value_rides_as_is() {
    // M11 (FAITHFUL-CARRIER PIN): a NUMBER token value rides AS-IS (the
    // number 42 stays a number — NOT stringified). This is the divergence
    // from the B362 css_value host-stringify convention: merge uses a
    // faithful Value carrier.
    let out = merge_zen_tokens(
        &base_table(),
        &[tok("--num", "f.json", &["text-color"], json!(42), false)],
    )
    .expect("known category");
    assert_eq!(out[0].1[1].value, json!(42));
}

#[test]
fn unit_m12_external_wins_over_value() {
    // M12 (QUIRK PIN): external -> {} EVEN WHEN a value is set (the
    // `external ? {} : cssValue` leg — external wins).
    let out = merge_zen_tokens(
        &base_table(),
        &[tok(
            "--ext-set",
            "f.json",
            &["text-color"],
            json!("ignored"),
            true,
        )],
    )
    .expect("known category");
    assert_eq!(&out[0].1[1].value, &Value::Object(serde_json::Map::new()));
}
