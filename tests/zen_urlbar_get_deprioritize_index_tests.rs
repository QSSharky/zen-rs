// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getDeprioritizeIndex(commandId)` —
// `src/zen/urlbar/ZenUBResultsLearner.sys.mjs:94` (Q3108 — size 12):
// the falsy guard + the negative-score `Math.abs` leg. Citation:
// ZenUBResultsLearner.sys.mjs:94 — the queue row Q3108 (own line, exact,
// no range). Pins from probe b340_probe.js GD1-GD7 (Node
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::urlbar::results_learner::get_deprioritize_index;
use std::collections::HashMap;

fn db(entries: &[(&str, i64)]) -> HashMap<String, i64> {
    entries.iter().map(|&(k, v)| (k.to_string(), v)).collect()
}

fn run_gd(command_id: Option<&str>, database: &HashMap<String, i64>) -> i64 {
    get_deprioritize_index(command_id, database)
}

/// The IN-TEST reference — an independent falsy-guard + abs model
/// (JS `undefined < 0` is false; `0 < 0` is false).
fn ref_gd(command_id: Option<&str>, database: &HashMap<String, i64>) -> i64 {
    let id = match command_id {
        Some(id) if !id.is_empty() => id,
        _ => return 1,
    };
    match database.get(id) {
        Some(&value) if value < 0 => -value,
        _ => 1,
    }
}

#[test]
fn unit_main_behavior() {
    // GD4b: a negative score yields its ABSOLUTE VALUE (the
    // DEPRIORITIZE_MAX = -5 clamp context — probe GD4b).
    let database = db(&[("cmd", -5)]);
    assert_eq!(run_gd(Some("cmd"), &database), 5);
}

#[test]
fn unit_falsy_guard() {
    // GD1: null/undefined (None) AND the empty string are BOTH falsy
    // — the guard answers 1 WITHOUT a db read.
    let database = db(&[("cmd", -5)]);
    assert_eq!(run_gd(None, &database), 1);
    assert_eq!(run_gd(Some(""), &database), 1);
    // The guard precedes the read: a db holding the empty key cannot
    // change the falsy answer.
    let with_empty = db(&[("", 9)]);
    assert_eq!(run_gd(Some(""), &with_empty), 1);
}

#[test]
fn edge_missing_and_zero() {
    // GD2/GD3: a MISSING key compares `undefined < 0` — false -> 1;
    // 0 fails `< 0` (false) -> 1.
    let database = db(&[("zero", 0), ("cmd", -2)]);
    assert_eq!(run_gd(Some("missing"), &database), 1);
    assert_eq!(run_gd(Some("missing"), &HashMap::new()), 1);
    assert_eq!(run_gd(Some("zero"), &database), 1);
}

#[test]
fn edge_abs_leg() {
    // GD4a/GD4c: the abs leg — -2 -> 2; -100 -> 100; -1 -> 1.
    let database = db(&[("two", -2), ("hundred", -100), ("one", -1)]);
    assert_eq!(run_gd(Some("two"), &database), 2);
    assert_eq!(run_gd(Some("hundred"), &database), 100);
    assert_eq!(run_gd(Some("one"), &database), 1);
}

#[test]
fn edge_positive_leg() {
    // GD5: a positive score — the original's "most likely never run"
    // leg (positive commands are prioritized) answers 1.
    let database = db(&[("pos", 3), ("max", 5)]);
    assert_eq!(run_gd(Some("pos"), &database), 1);
    assert_eq!(run_gd(Some("max"), &database), 1);
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the witness domain.
    let database = db(&[("neg", -2), ("zero", 0), ("pos", 3), ("max", 5)]);
    let cases: Vec<Option<&str>> = vec![
        None,
        Some(""),
        Some("missing"),
        Some("neg"),
        Some("zero"),
        Some("pos"),
        Some("max"),
    ];
    for case in cases {
        let expected = ref_gd(case, &database);
        assert_eq!(run_gd(case, &database), expected, "case {:?}", case);
    }
}

#[test]
fn purity_1000_calls() {
    // GD6: x1000 — the identical answer every call (pure read; the
    // abs leg never mutates the score).
    let database = db(&[("neg", -2)]);
    for _ in 0..1000 {
        assert_eq!(run_gd(Some("neg"), &database), 2);
    }
}
