// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async _reconcile(item)` —
// `src/zen/sync/ZenSpacesSync.sys.mjs:158` (Q2913 — size 17): the
// Set-delete of the accepted record id + the VERBATIM true verdict
// (the incoming record always applies). Citation:
// ZenSpacesSync.sys.mjs:158 — the queue row Q2913 (own line, exact,
// no range). Pins from probe b341_probe.js RC1-RC10 (Node
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::sync::engine_ops::reconcile;
use std::collections::{BTreeSet, HashSet};

fn set(items: &[&str]) -> HashSet<String> {
    items.iter().map(|s| s.to_string()).collect()
}

/// Deterministic view of the returned set (HashSet order is not part
/// of the JS Set contract — the witnesses compare as sets).
fn sorted(view: &HashSet<String>) -> Vec<String> {
    let mut sorted: Vec<String> = view.iter().cloned().collect();
    sorted.sort();
    sorted
}

/// The IN-TEST reference — an independent copy-remove model (the port
/// CONSUMES the input — written-state convention; the JS in-place
/// mutation of this._modified is host-applied).
fn ref_reconcile(item_id: &str, modified: &HashSet<String>) -> (Vec<String>, bool) {
    let mut next: BTreeSet<String> = modified.iter().cloned().collect();
    next.remove(item_id);
    (next.into_iter().collect(), true)
}

#[test]
fn unit_main_behavior() {
    // RC1: an id PRESENT in the set is removed; the verdict is true.
    let (view, verdict) = reconcile(set(&["a", "b", "c"]), "b".to_string());
    assert_eq!(sorted(&view), vec!["a", "c"]);
    assert!(verdict);
}

#[test]
fn unit_absent_id() {
    // RC2: an id ABSENT — the set rides back unchanged; the verdict
    // still true (Set.delete no-op).
    let (view, verdict) = reconcile(set(&["a", "b"]), "zzz".to_string());
    assert_eq!(sorted(&view), vec!["a", "b"]);
    assert!(verdict);
}

#[test]
fn edge_empty_set() {
    // RC3: the empty set — unchanged; true.
    let (view, verdict) = reconcile(HashSet::new(), "x".to_string());
    assert_eq!(sorted(&view), Vec::<String>::new());
    assert!(verdict);
}

#[test]
fn edge_empty_string_id() {
    // RC4: the EMPTY-STRING id is a REGULAR key — this body carries
    // NO falsy guard (the learner family's !commandId guard is NOT
    // here): Set.delete("") removes a present "" key.
    let (view, verdict) = reconcile(set(&["", "pos"]), "".to_string());
    assert_eq!(sorted(&view), vec!["pos"]);
    assert!(verdict);
    // An absent "" is a no-op (still no guard — just absence).
    let (view2, verdict2) = reconcile(set(&["pos"]), "".to_string());
    assert_eq!(sorted(&view2), vec!["pos"]);
    assert!(verdict2);
}

#[test]
fn edge_verdict_always_true() {
    // RC5: the verdict is the VERBATIM true — never false, never a
    // delete-presence signal (the JS delete-return is discarded).
    let (_, v1) = reconcile(set(&["a"]), "a".to_string());
    let (_, v2) = reconcile(set(&["a"]), "missing".to_string());
    let (_, v3) = reconcile(HashSet::new(), "x".to_string());
    assert!(v1 && v2 && v3);
}

#[test]
fn edge_multi_id() {
    // RC7: one id removed, the others preserved.
    let (view, verdict) = reconcile(set(&["m1", "m2", "m3", "m4"]), "m2".to_string());
    assert_eq!(sorted(&view), vec!["m1", "m3", "m4"]);
    assert!(verdict);
}

#[test]
fn behavioral_set_semantics() {
    // RC8: JS Set semantics — a duplicate insert collapses (size 1);
    // the delete removes it. RC6: written-state — the reference
    // model does NOT mutate its input copy (the port consumes the
    // input; the JS in-place mutation is host-applied divergence).
    let dup = set(&["dup", "dup"]);
    assert_eq!(dup.len(), 1);
    let (view, verdict) = reconcile(dup, "dup".to_string());
    assert_eq!(sorted(&view), Vec::<String>::new());
    assert!(verdict);
    // The reference contract: input copy untouched by the reference.
    let input = set(&["a", "b"]);
    let ref_result = ref_reconcile("a", &input);
    assert_eq!(ref_result.0, vec!["b"]);
    assert_eq!(sorted(&input), vec!["a", "b"]);
}

#[test]
fn behavioral_domain_reference() {
    // RC10: the item carrier reads ONLY .id — extra item fields are
    // irrelevant (the host maps the item to its id). The reference
    // model vs the port across the witness domain.
    let database = set(&["x", "y", ""]);
    let cases = ["x", "y", "", "missing", "zzz"];
    for case in cases {
        let (view, verdict) = reconcile(database.clone(), case.to_string());
        let (expected_ids, expected_verdict) = ref_reconcile(case, &database);
        assert_eq!(sorted(&view), expected_ids, "case {:?}", case);
        assert_eq!(verdict, expected_verdict, "case {:?}", case);
    }
}

#[test]
fn purity_1000_calls() {
    // RC9: x1000 — the identical result every call (pure transition).
    for _ in 0..1000 {
        let (view, verdict) = reconcile(set(&["a", "b"]), "b".to_string());
        assert_eq!(sorted(&view), vec!["a"]);
        assert!(verdict);
    }
}
