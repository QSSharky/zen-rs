// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// P4 RETRO kbs (compact-mode Q0963 precedent — host VERIFIED
// faithful, NOT touched; tests completed to baseline + per-branch):
// backs queue Q1319 addKeys — original
// `ZenKeyboardShortcuts.sys.mjs:406-440`. The host `add_keys.rs`
// models the core (per-label merge `{...keys[label], ...entries}` +
// `delete keys[label]` + the `{...zenKeys, ...keys}` union); the
// l10n collection, the menu labels and the `actor.getKeyData`
// filtering are caller-supplied seams. Recorded divergences pinned
// below: the Vec concatenation can hold duplicate ids (the JS
// object-spread would dedup by id — reachable only with malformed
// seam inputs), and the BTreeMap output order is sorted (JS object
// insertion order).
#![forbid(unsafe_code)]

use rewritten_rust::zen::kbs::{add_keys, KeyCategoryMap, KeyData};
use std::collections::BTreeMap;

fn key(id: &str, title: &str) -> KeyData {
    KeyData {
        id: id.into(),
        title: title.into(),
    }
}
fn map(entries: Vec<(&str, Vec<KeyData>)>) -> KeyCategoryMap {
    entries
        .into_iter()
        .map(|(label, keys)| (label.into(), keys))
        .collect::<BTreeMap<_, _>>()
}

fn reference_add_keys(keys: KeyCategoryMap, mut zen_keys: KeyCategoryMap) -> KeyCategoryMap {
    // Independent test reference for original `{...zenKeys,...keys}` + per-label merge + delete.
    let mut remaining = keys;
    for (label, entries) in zen_keys.iter_mut() {
        if let Some(existing) = remaining.remove(label) {
            let mut merged = existing;
            merged.extend(entries.iter().cloned());
            *entries = merged;
        }
    }
    let mut output = zen_keys;
    output.extend(remaining);
    output
}

#[test]
fn unit_no_zen_keys_returns_original_keys() {
    let keys = map(vec![("original", vec![key("a", "A")])]);
    let result = add_keys(keys.clone(), map(vec![]));
    assert_eq!(result.output, keys);
    assert_eq!(result.keys, keys);
}

#[test]
fn unit_adds_zen_keys_first_and_merges_same_label() {
    let keys = map(vec![("label", vec![key("old", "old")])]);
    let zen = map(vec![
        ("label", vec![key("new", "new")]),
        ("zen", vec![key("z", "Z")]),
    ]);
    let result = add_keys(keys, zen);
    assert_eq!(
        result.output["label"],
        vec![key("old", "old"), key("new", "new")]
    );
    assert!(result.output.contains_key("zen"));
}

#[test]
fn edge_original_label_removed_not_duplicated() {
    let keys = map(vec![
        ("label", vec![key("old", "old")]),
        ("other", vec![key("x", "X")]),
    ]);
    let zen = map(vec![("label", vec![key("new", "new")])]);
    let result = add_keys(keys, zen);
    assert_eq!(result.output["label"].len(), 2);
    assert_eq!(
        result.output["label"]
            .iter()
            .filter(|k| k.id == "old")
            .count(),
        1
    );
    assert!(result.output.contains_key("other"));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let keys = map(vec![
        ("label", vec![key("old", "old")]),
        ("other", vec![key("x", "X")]),
    ]);
    let zen = map(vec![
        ("label", vec![key("new", "new")]),
        ("zen", vec![key("z", "Z")]),
    ]);
    assert_eq!(
        add_keys(keys.clone(), zen.clone()).output,
        reference_add_keys(keys, zen)
    );
}

#[test]
fn security_inert_payloads_no_unsafe_no_panic_no_unknown_kind() {
    // `<script>`, `javascript:`, command-like labels/titles are inert strings; no DOM/actor/l10n/FFI/command.
    let keys = map(vec![(
        "label",
        vec![key("<script>alert(1)</script>", "; rm -rf /")],
    )]);
    let zen = map(vec![("javascript:alert(1)", vec![key("x", "x")])]);
    let result = add_keys(keys, zen);
    assert!(result.output.contains_key("javascript:alert(1)"));
    assert_eq!(result.output["label"][0].title, "; rm -rf /");
}

// Contract: the three result fields — zen_keys carries the MERGED
// entries (the host mutates its input map in place), keys carries
// the ORIGINAL clone (untouched by the deletions), output is the
// union (zen first, then the remaining keys labels).
#[test]
fn contract_result_fields_zen_keys_keys_output() {
    let keys = map(vec![
        ("label", vec![key("old", "old")]),
        ("leftover", vec![key("l", "L")]),
    ]);
    let zen = map(vec![("label", vec![key("new", "new")])]);
    let result = add_keys(keys.clone(), zen);
    // zen_keys: the merged entry (old + new, entries win order-wise).
    assert_eq!(
        result.zen_keys["label"],
        vec![key("old", "old"), key("new", "new")]
    );
    // keys: the ORIGINAL input clone — the removal happened on the
    // host's internal copy, the field shows the pre-call state.
    assert_eq!(result.keys, keys);
    // output: the union — merged label once, leftover kept.
    assert_eq!(result.output.len(), 2);
    assert!(result.output.contains_key("label"));
    assert!(result.output.contains_key("leftover"));
}

// Branch: a zen_keys label ABSENT from keys — the host's `remove`
// returns None and the entries pass through unchanged. The JS
// `{...keys[label], ...entries}` with an undefined keys[label]
// converges observationally (the spread of undefined is empty).
#[test]
fn branch_label_absent_from_keys_entries_unchanged() {
    let keys = map(vec![("other", vec![key("o", "O")])]);
    let zen = map(vec![("zen-only", vec![key("z", "Z")])]);
    let result = add_keys(keys.clone(), zen);
    // The zen-only label passes through verbatim.
    assert_eq!(result.output["zen-only"], vec![key("z", "Z")]);
    assert_eq!(result.zen_keys["zen-only"], vec![key("z", "Z")]);
    // The keys-only label survives in the remaining part.
    assert_eq!(result.output["other"], vec![key("o", "O")]);
}

// Branch: EMPTY entries in zen_keys for a label present in keys —
// the JS `Object.keys(entries).length` guard skips the category
// (no merge, no delete); the host still "merges" (extend with
// nothing) and removes the label. The two converge observationally:
// output[label] holds the keys-side content either way.
#[test]
fn branch_empty_zen_entries_converges_with_js_skip() {
    let keys = map(vec![("label", vec![key("old", "old")])]);
    let zen = map(vec![("label", vec![])]);
    let result = add_keys(keys.clone(), zen);
    // The JS-skip outcome: the keys-side content, unchanged.
    assert_eq!(result.output["label"], vec![key("old", "old")]);
    // The host's merge of an empty vec is the identity on the
    // existing side.
    assert_eq!(result.zen_keys["label"], vec![key("old", "old")]);
    assert_eq!(result.keys, keys);
}

// Edge (RECORDED DIVERGENCE, pinned): the same key id on both sides.
// The JS object-spread dedups by id (entries win, ONE entry); the
// host's Vec concatenation keeps BOTH (old first, then new).
// Reachable only with malformed seam inputs (the real caller builds
// id-keyed objects). The host is NOT changed (quirk → record).
#[test]
fn edge_duplicate_ids_recorded_divergence() {
    let keys = map(vec![("label", vec![key("same", "old-title")])]);
    let zen = map(vec![("label", vec![key("same", "new-title")])]);
    let result = add_keys(keys, zen);
    // Rust behavior (pinned): two entries — the Vec concat has no
    // id-uniqueness; JS would hold one (the entries-side title).
    assert_eq!(result.output["label"].len(), 2);
    assert_eq!(result.output["label"][0].title, "old-title");
    assert_eq!(result.output["label"][1].title, "new-title");
}

// Unit: three labels at once — one merged (present on both sides),
// one zen-only, one keys-only — all three land in the output with
// the right content.
#[test]
fn unit_multiple_labels_merge_and_remaining() {
    let keys = map(vec![
        ("shared", vec![key("k1", "K1")]),
        ("keys-only", vec![key("k2", "K2")]),
    ]);
    let zen = map(vec![
        ("shared", vec![key("z1", "Z1")]),
        ("zen-only", vec![key("z2", "Z2")]),
    ]);
    let result = add_keys(keys, zen);
    assert_eq!(result.output.len(), 3);
    assert_eq!(
        result.output["shared"],
        vec![key("k1", "K1"), key("z1", "Z1")]
    );
    assert_eq!(result.output["zen-only"], vec![key("z2", "Z2")]);
    assert_eq!(result.output["keys-only"], vec![key("k2", "K2")]);
}

// Behavioral: the independent reference over a domain of map shapes
// (the existing reference function, driven across cases).
#[test]
fn behavioral_reference_over_domain() {
    let cases: Vec<(KeyCategoryMap, KeyCategoryMap, &str)> = vec![
        (
            map(vec![("a", vec![key("1", "one")])]),
            map(vec![]),
            "empty-zen",
        ),
        (
            map(vec![]),
            map(vec![("b", vec![key("2", "two")])]),
            "empty-keys",
        ),
        (map(vec![]), map(vec![]), "both-empty"),
        (
            map(vec![("x", vec![key("p", "P")]), ("y", vec![key("q", "Q")])]),
            map(vec![("x", vec![key("r", "R")]), ("z", vec![key("s", "S")])]),
            "overlap-and-unique",
        ),
        (
            map(vec![("x", vec![])]),
            map(vec![("x", vec![])]),
            "empty-entries-both",
        ),
        (
            map(vec![("dup", vec![key("i", "old")])]),
            map(vec![("dup", vec![key("i", "new")])]),
            "duplicate-id-divergence-pinned",
        ),
    ];
    for (keys, zen, name) in cases {
        let result = add_keys(keys.clone(), zen.clone());
        assert_eq!(result.output, reference_add_keys(keys, zen), "case: {name}");
    }
}

// Edge (RECORDED, pinned): the BTreeMap output order is SORTED by
// label — the JS object keeps insertion order. Deterministic and
// documented in the host; the divergence is observationally visible
// only where the caller depends on key order.
#[test]
fn edge_btreemap_deterministic_sorted_order() {
    let keys = map(vec![("zzz", vec![key("1", "one")])]);
    let zen = map(vec![("aaa", vec![key("2", "two")])]);
    let result = add_keys(keys, zen);
    // Sorted: "aaa" before "zzz" regardless of insertion order.
    let labels: Vec<&str> = result.output.keys().map(String::as_str).collect();
    assert_eq!(labels, vec!["aaa", "zzz"]);
}
