// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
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
