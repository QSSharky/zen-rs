// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `sortCommandsByPriority(commands)` —
// `src/zen/urlbar/ZenUBResultsLearner.sys.mjs:112` (Q3109 — size 6):
// the DESCENDING priority sort with the `||` falsy-to-0 mapping and
// STABLE equal-score order. Citation: ZenUBResultsLearner.sys.mjs:112 —
// the queue row Q3109 (own line, exact, no range). Pins from probe
// b340_probe.js SC1-SC10 (Node host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::urlbar::results_learner::sort_commands_by_priority;
use std::collections::HashMap;

fn db(entries: &[(&str, i64)]) -> HashMap<String, i64> {
    entries.iter().map(|&(k, v)| (k.to_string(), v)).collect()
}

fn run_sort(commands: &[&str], database: &HashMap<String, i64>) -> Vec<String> {
    let owned: Vec<String> = commands.iter().map(|s| s.to_string()).collect();
    sort_commands_by_priority(owned, database)
}

/// The IN-TEST reference — an independent stable descending sort with
/// the `||` falsy-to-0 mapping (a copy — the port CONSUMES the input;
/// the written-state convention).
fn ref_sort(commands: &[String], database: &HashMap<String, i64>) -> Vec<String> {
    let mut sorted = commands.to_vec();
    sorted.sort_by(|a, b| {
        let score_a = database.get(a).copied().unwrap_or(0);
        let score_b = database.get(b).copied().unwrap_or(0);
        score_b.cmp(&score_a)
    });
    sorted
}

#[test]
fn unit_main_behavior() {
    // SC3: descending order — 5 > 3 > 1.
    let database = db(&[("low", 1), ("high", 5), ("mid", 3)]);
    assert_eq!(
        run_sort(&["low", "high", "mid"], &database),
        vec!["high", "mid", "low"]
    );
}

#[test]
fn unit_empty_and_single() {
    // SC1/SC2: the empty list stays empty; a single element is
    // identical.
    let database = db(&[("a", 1)]);
    assert_eq!(run_sort(&[], &database), Vec::<String>::new());
    assert_eq!(run_sort(&["a"], &database), vec!["a"]);
}

#[test]
fn edge_equal_scores_stable() {
    // SC4: equal scores — STABLE order (the input order survives;
    // JS ES2019 sort = Rust sort_by, both stable).
    let database = db(&[("x1", 2), ("x2", 2), ("x3", 2)]);
    assert_eq!(
        run_sort(&["x1", "x2", "x3"], &database),
        vec!["x1", "x2", "x3"]
    );
    // A reversed input keeps the (reversed) input order among equals.
    assert_eq!(
        run_sort(&["x3", "x2", "x1"], &database),
        vec!["x3", "x2", "x1"]
    );
}

#[test]
fn edge_falsy_scores_group() {
    // SC5/SC6: missing keys AND 0 scores map to the 0 group (`||`);
    // negative scores sort AFTER the 0 group (descending).
    let database = db(&[("neg", -2), ("zero", 0), ("pos", 3)]);
    assert_eq!(
        run_sort(&["neg", "zero", "pos"], &database),
        vec!["pos", "zero", "neg"]
    );
    // Missing keys join the 0 group (stably, input order).
    let empty: HashMap<String, i64> = HashMap::new();
    assert_eq!(
        run_sort(&["miss1", "miss2"], &empty),
        vec!["miss1", "miss2"]
    );
}

#[test]
fn edge_falsy_command_id_in_list() {
    // SC8: an empty commandId INSIDE the list — the db lookup of ""
    // lands in the 0 group (the port does NOT apply the falsy-id guard
    // here — the guard belongs to the other two members).
    let database = db(&[("", 0), ("pos", 1)]);
    assert_eq!(run_sort(&["", "pos"], &database), vec!["pos", ""]);
}

#[test]
fn behavioral_domain_reference() {
    // SC7: the mixed full order + stability inside the groups.
    let database = db(&[("a", 3), ("b", -2), ("d", 0), ("e", 5)]);
    // "c" is a MISSING key — the 0 group with "d" (input order c,d).
    let input: Vec<String> = ["a", "b", "c", "d", "e"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let expected = ref_sort(&input, &database);
    assert_eq!(expected, vec!["e", "a", "c", "d", "b"]);
    assert_eq!(sort_commands_by_priority(input, &database), expected);
}

#[test]
fn behavioral_wide_domain_reference() {
    // SC10: 50 equal-score ids — the stable order survives at scale.
    let database: HashMap<String, i64> = HashMap::new();
    let input: Vec<String> = (0..50).map(|i| format!("id{}", i)).collect();
    let expected = ref_sort(&input, &database);
    assert_eq!(expected.len(), 50);
    assert_eq!(expected[0], "id0");
    assert_eq!(expected[49], "id49");
    assert_eq!(sort_commands_by_priority(input, &database), expected);
}

#[test]
fn purity_1000_calls() {
    // SC9: x1000 — the identical order every call (the port CONSUMES
    // the input; the written-state transition is deterministic).
    let database = db(&[("a", 1), ("b", 2), ("c", 3)]);
    for _ in 0..1000 {
        let input: Vec<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
        assert_eq!(
            sort_commands_by_priority(input, &database),
            vec!["c", "b", "a"]
        );
    }
}
