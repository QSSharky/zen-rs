// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `shouldPrioritize(commandId)` —
// `src/zen/urlbar/ZenUBResultsLearner.sys.mjs:86` (Q3107 — size 7):
// the falsy guard + the `!!v && v > 0` answer. Citation:
// ZenUBResultsLearner.sys.mjs:86 — the queue row Q3107 (own line, exact,
// no range). Pins from probe b340_probe.js SP1-SP9 (Node
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::urlbar::results_learner::{get_deprioritize_index, should_prioritize};
use std::collections::HashMap;

fn db(entries: &[(&str, i64)]) -> HashMap<String, i64> {
    entries.iter().map(|&(k, v)| (k.to_string(), v)).collect()
}

fn run_sp(command_id: Option<&str>, database: &HashMap<String, i64>) -> bool {
    should_prioritize(command_id, database)
}

/// The IN-TEST reference — an independent falsy-guard + truthiness
/// model (JS `!!v && v > 0` spelled out for the numeric schema).
fn ref_sp(command_id: Option<&str>, database: &HashMap<String, i64>) -> bool {
    let id = match command_id {
        Some(id) if !id.is_empty() => id,
        _ => return false,
    };
    match database.get(id) {
        None => false,
        Some(&value) => (value != 0) && (value > 0),
    }
}

#[test]
fn unit_main_behavior() {
    // SP6: a positive score — the prioritized command.
    let database = db(&[("zen:a", 3), ("zen:d", 7)]);
    assert!(run_sp(Some("zen:a"), &database));
    assert!(run_sp(Some("zen:d"), &database));
}

#[test]
fn unit_falsy_guard() {
    // SP1/SP2: null/undefined (None) AND the empty string are BOTH
    // falsy in JS — the guard answers false WITHOUT a db read.
    let database = db(&[("zen:a", 3)]);
    assert!(!run_sp(None, &database));
    assert!(!run_sp(Some(""), &database));
    // SP7: the guard precedes the read — even a db holding the key
    // cannot change the falsy answer.
    let with_empty = db(&[("", 9)]);
    assert!(!run_sp(Some(""), &with_empty));
}

#[test]
fn edge_missing_key() {
    // SP3: a MISSING key reads undefined — falsy -> false.
    let database = db(&[("zen:a", 3)]);
    assert!(!run_sp(Some("zen:missing"), &database));
    assert!(!run_sp(Some("zen:missing"), &HashMap::new()));
}

#[test]
fn edge_zero_and_negative() {
    // SP4/SP5: 0 is falsy (!!0); a negative score is truthy but fails
    // `> 0` — both answer false.
    let database = db(&[("zero", 0), ("neg", -2)]);
    assert!(!run_sp(Some("zero"), &database));
    assert!(!run_sp(Some("neg"), &database));
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the witness domain.
    let database = db(&[("zen:a", 3), ("zen:b", 0), ("zen:c", -2), ("zen:d", 7)]);
    let cases: Vec<Option<&str>> = vec![
        None,
        Some(""),
        Some("zen:missing"),
        Some("zen:a"),
        Some("zen:b"),
        Some("zen:c"),
        Some("zen:d"),
    ];
    for case in cases.iter().copied() {
        let expected = ref_sp(case, &database);
        assert_eq!(run_sp(case, &database), expected, "case {:?}", case);
    }
    // The empty-db domain.
    let empty: HashMap<String, i64> = HashMap::new();
    for case in cases.iter().copied() {
        let expected = ref_sp(case, &empty);
        assert_eq!(run_sp(case, &empty), expected, "empty case {:?}", case);
    }
}

#[test]
fn family_contrast_with_deprioritize() {
    // The family contrast: `getDeprioritizeIndex` (Q3108, same module)
    // answers 1 for the SAME falsy guard and 1 for the missing key —
    // but a negative score yields its ABSOLUTE VALUE (not false).
    let database = db(&[("neg", -2), ("zero", 0)]);
    assert_eq!(get_deprioritize_index(Some("neg"), &database), 2);
    assert_eq!(get_deprioritize_index(Some("zero"), &database), 1);
    // should_prioritize on the same db: neg -> false, zero -> false.
    assert!(!run_sp(Some("neg"), &database));
    assert!(!run_sp(Some("zero"), &database));
    // The falsy guard: BOTH members answer their falsy default.
    assert!(!run_sp(None, &database));
    assert_eq!(get_deprioritize_index(None, &database), 1);
}

#[test]
fn purity_1000_calls() {
    // SP8: x1000 — the identical answer every call (pure read).
    let database = db(&[("zen:a", 3)]);
    for _ in 0..1000 {
        assert!(run_sp(Some("zen:a"), &database));
    }
}
