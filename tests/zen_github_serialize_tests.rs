// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `serialize()` —
// `src/zen/live-folders/providers/GithubLiveFolder.sys.mjs:425-437`
// (Q1884 — size 12, easy): the GithubLiveFolder state materializer for
// persistence. The nested spread `{...state, repos: Array.from(...),
// options: {...options, repoExcludes: Array.from(...)}}`. Carrier domain:
// the state/options spread legs ride host-extract ordered pair lists
// (B394 precedent); the two Set legs (repos / repoExcludes) ride
// `&[String]` (insertion order — the Set semantics ride host-side, B394
// RECORD). NON-FLAT export `github_provider::serialize` — the canonical
// name COLLIDES with the DONE rss_provider `serialize` (Q1898) at the
// zen::live_folders glob level (the B355/B398/B401 non-flat pattern).
// The serde_json::Map is the default BTreeMap (NO preserve_order — B398
// precedent): the OUTPUT key order is ALPHABETIC, the JS insertion order
// is NOT observable (JSON objects are unordered by spec). Pins from probe
// b270_probe.js S1-S9 (Node host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::live_folders::github_provider::serialize;
use serde_json::{json, Value};

fn base_state_fields() -> Vec<(&'static str, Value)> {
    vec![
        ("type", json!("github")),
        ("url", json!("https://github.com/issues/assigned")),
        ("interval", json!(600)),
        ("lastFetched", json!(0)),
    ]
}

fn base_options_fields() -> Vec<(&'static str, Value)> {
    vec![("authorMe", json!(true))]
}

fn s(s: &str) -> Vec<String> {
    vec![s.to_string()]
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_s1_basic_shape() {
    // S1: the nested materialization — repos + repoExcludes arrays, the
    // options spread, the {state} wrapper.
    let repos: Vec<String> = s("r2").into_iter().chain(s("r1")).collect();
    let out = serialize(
        &base_state_fields(),
        &repos,
        &base_options_fields(),
        &s("e1"),
    );
    let state = &out["state"];
    assert_eq!(state["repos"], json!(["r2", "r1"]));
    assert_eq!(state["options"]["repoExcludes"], json!(["e1"]));
    assert_eq!(state["options"]["authorMe"], json!(true));
    assert_eq!(state["type"], json!("github"));
}

#[test]
fn unit_s2_set_insertion_order() {
    // S2: the Set materialization preserves the INSERTION order (the Vec
    // order is the meaningful order — B394 RECORD).
    let out = serialize(
        &base_state_fields(),
        &["b".to_string(), "a".to_string(), "c".to_string()],
        &base_options_fields(),
        &[],
    );
    assert_eq!(out["state"]["repos"], json!(["b", "a", "c"]));
}

#[test]
fn edge_s3_key_position_not_observable() {
    // S3 (DIVERGENCE PIN): JS object assignment keeps an EXISTING key at
    // its ORIGINAL position (in-place). The Rust serde_json::Map is a
    // BTreeMap (alphabetical — B398 precedent): the position is NOT
    // observable. The pin: repos/options are PRESENT (the overwrite
    // landed); the order differential is recorded.
    let out = serialize(
        &base_state_fields(),
        &s("x"),
        &[
            ("repoExcludes", json!(["placeholder"])),
            ("authorMe", json!(true)),
        ],
        &[],
    );
    let state = &out["state"];
    assert!(state.get("repos").is_some());
    assert!(state.get("options").is_some());
    // the placeholder repoExcludes is REPLACED by the materialized leg
    assert_eq!(state["options"]["repoExcludes"], json!([]));
}

#[test]
fn unit_s4_base_fields_passthrough() {
    // S4: the base fields (type/url/interval/lastFetched) ride through
    // the spread unchanged.
    let out = serialize(&base_state_fields(), &[], &[], &[]);
    let state = &out["state"];
    assert_eq!(state["type"], json!("github"));
    assert_eq!(state["url"], json!("https://github.com/issues/assigned"));
    assert_eq!(state["interval"], json!(600));
    assert_eq!(state["lastFetched"], json!(0));
}

#[test]
fn edge_s5_empty_repo_excludes_is_empty_array() {
    // S5 (DIVERGENCE PIN): JS `Array.from(undefined)` throws a TypeError
    // when repoExcludes is absent — the Rust carrier has NO absent-Set
    // (the `&[String]` is always present; B362 no-null convention). The
    // TypeError leg is HOST-conducted. The pin: an empty slice -> [].
    let out = serialize(&base_state_fields(), &[], &base_options_fields(), &[]);
    assert_eq!(out["state"]["options"]["repoExcludes"], json!([]));
}

#[test]
fn unit_s6_empty_sets_empty_arrays() {
    // S6: empty Sets materialize to empty arrays.
    let out = serialize(&base_state_fields(), &[], &[], &[]);
    assert_eq!(out["state"]["repos"], json!([]));
    assert_eq!(out["state"]["options"]["repoExcludes"], json!([]));
}

#[test]
fn unit_s7_single_key_wrapper() {
    // S7: the output is a SINGLE-key object {state}.
    let out = serialize(&base_state_fields(), &[], &[], &[]);
    let obj = out.as_object().expect("object");
    assert_eq!(obj.len(), 1);
    assert!(obj.contains_key("state"));
}

#[test]
fn edge_s8_nested_field_passthrough() {
    // S8 (DIVERGENCE PIN): JS shallow-spread SHARES nested non-options
    // objects (SHARED-REF aliasing). The Rust Value carrier CLONES (deep
    // copy) — the aliasing is NOT representable (recorded divergence).
    // The pin: the nested field rides through with its value.
    let fields = vec![("type", json!("github")), ("nested", json!({"deep": 1}))];
    let out = serialize(&fields, &[], &[], &[]);
    assert_eq!(out["state"]["nested"], json!({"deep": 1}));
}

#[test]
fn unit_s9_options_unknown_keys_passthrough() {
    // S9: unknown options keys ride through the options spread.
    let opts = vec![("includeDrafts", json!(false)), ("custom", json!("v"))];
    let out = serialize(&base_state_fields(), &[], &opts, &[]);
    assert_eq!(out["state"]["options"]["includeDrafts"], json!(false));
    assert_eq!(out["state"]["options"]["custom"], json!("v"));
    assert_eq!(out["state"]["options"]["repoExcludes"], json!([]));
}
