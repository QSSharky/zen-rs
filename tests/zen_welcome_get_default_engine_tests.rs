// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B330 (2026-12-19): backs queue Q3169 getDefaultEngine — original
// ZenWelcome.mjs:517. Ground truth: probe b330_probe.js 31/31 (cases
// D1-D6). Family import: get_engines (Q3165 — the CONTRAST sibling:
// substring + case-INSENSITIVE vs the exact case-SENSITIVE lookup
// this port rides through get_engine_by_name, Q3167).
#![forbid(unsafe_code)]

use rewritten_rust::zen::welcome::{get_default_engine, get_engines};

fn engines() -> Vec<(u64, String)> {
    vec![
        (1, "Google".to_string()),
        (2, "DuckDuckGo".to_string()),
        (3, "Wikipedia".to_string()),
    ]
}

// D1: _name matches → the same handle (find — first match).
#[test]
fn get_default_engine_match() {
    let e = engines();
    assert_eq!(get_default_engine(&e, Some("DuckDuckGo")), Some(2));
}

// D2: no match → None (undefined mirror).
#[test]
fn get_default_engine_no_match() {
    let e = engines();
    assert_eq!(get_default_engine(&e, Some("Bing")), None);
}

// D3: the default object WITH .name but WITHOUT ._name — the host
// resolves the _name field to None (the seam parameter); the port
// returns None (the find over string names matches nothing).
#[test]
fn get_default_engine_missing_underscore_name() {
    let e = engines();
    // JS: engineName._name === undefined → getEngineByName(undefined)
    // → engine.name == undefined → false for strings → undefined.
    assert_eq!(get_default_engine(&e, None), None);
}

// D4: case STRICT (the DONE sibling get_engine_by_name — exact ==):
// "google" does NOT find "Google" (family contrast with get_engines'
// case-insensitive substring, P6a).
#[test]
fn get_default_engine_case_strict() {
    let e = engines();
    assert_eq!(get_default_engine(&e, Some("google")), None);
    assert_eq!(get_default_engine(&e, Some("GOOGLE")), None);
    assert_eq!(get_default_engine(&e, Some("Google")), Some(1));
}

// D5: duplicate names → FIRST match wins (find, not filter).
#[test]
fn get_default_engine_first_match_wins() {
    let e = vec![
        (10, "X".to_string()),
        (20, "X".to_string()),
        (30, "Y".to_string()),
    ];
    assert_eq!(get_default_engine(&e, Some("X")), Some(10));
}

// D6 (divergence documented): the JS undefined==undefined edge — a
// nameless engine WOULD match a missing _name; UNREACHABLE in the Rust
// model (the list names are always String). The None seam → None.
#[test]
fn get_default_engine_undefined_domain_mirror() {
    let e = engines();
    assert_eq!(get_default_engine(&e, None), None);
    // even an empty list with a None seam is None.
    assert_eq!(get_default_engine(&[], None), None);
}

// D7: empty list → None (no match possible).
#[test]
fn get_default_engine_empty_list() {
    assert_eq!(get_default_engine(&[], Some("Google")), None);
}

// D8: EXACT match only — "wiki" does NOT substring-match "Wikipedia"
// (the family witness: get_engines' substring domain is the CONTRAST).
#[test]
fn get_default_engine_no_substring() {
    let e = engines();
    assert_eq!(get_default_engine(&e, Some("wiki")), None);
    assert_eq!(get_default_engine(&e, Some("Wiki")), None);
    // the family CONTRAST witness: get_engines EXCLUDES wikipedia/ebay
    // (substring, case-insensitive) — a different domain on purpose.
    let kept = get_engines(&e);
    assert!(!kept.contains(&3), "Wikipedia excluded by get_engines");
    assert_eq!(get_default_engine(&e, Some("Wikipedia")), Some(3));
}
