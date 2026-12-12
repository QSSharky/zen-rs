// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{is_filter_active, WHEN_DAYS};
use std::collections::HashSet;

/// Carrier builder — the filter state as the original holds it (`new Set()`
/// of composite keys, `:44`).
fn set(keys: &[&str]) -> HashSet<String> {
    keys.iter().map(|k| k.to_string()).collect()
}

/// Independent reference model: key built by manual string concatenation,
/// membership by linear scan over a `Vec` — a distinct code path from the
/// unit's `format!` + `HashSet::contains`.
fn reference_is_active(keys: &[String], group_id: &str, option_id: &str) -> bool {
    let mut key = String::new();
    key.push_str(group_id);
    key.push(':');
    key.push_str(option_id);
    let mut found = false;
    for k in keys {
        if *k == key {
            found = true;
        }
    }
    found
}

#[test]
fn unit_membership_hit_and_miss() {
    let filters = set(&["when:today", "sort:date"]);
    assert!(is_filter_active(&filters, "when", "today")); // present ⇒ true
    assert!(is_filter_active(&filters, "sort", "date"));
    assert!(!is_filter_active(&filters, "when", "week")); // absent ⇒ false
    assert!(!is_filter_active(&filters, "source", "closed"));
}

#[test]
fn unit_key_format_composite_colon_pinned() {
    // The composite key is exactly "{groupId}:{optionId}" — pinned against
    // the format the toggle writes (`:163-172`).
    let filters = set(&["a:b"]);
    assert!(is_filter_active(&filters, "a", "b"));
    // Swapped parts must NOT match — the order groupId,optionId is the
    // original's, not interchangeable.
    let filters2 = set(&["g:o"]);
    assert!(is_filter_active(&filters2, "g", "o"));
    assert!(!is_filter_active(&filters2, "o", "g"));
}

#[test]
fn behavioral_matches_independent_reference_over_domain_sample() {
    let keys_a: Vec<String> = vec![];
    let keys_b: Vec<String> = vec!["when:today".to_string()];
    let keys_c: Vec<String> = vec!["日:本".to_string(), "a:b:c".to_string(), ":".to_string()];
    let probes: &[(&str, &str)] = &[
        ("when", "today"),
        ("when", "week"),
        ("日", "本"),
        ("日", "今日"),
        ("a:b", "c"),
        ("a", "b:c"),
        ("", ""),
        ("", "x"),
        ("x", ""),
    ];
    for keys in [&keys_a, &keys_b, &keys_c] {
        for (g, o) in probes {
            assert_eq!(
                is_filter_active(&keys.iter().cloned().collect(), g, o),
                reference_is_active(keys, g, o),
                "keys={:?} probe=({g},{o})",
                keys
            );
        }
    }
}

#[test]
fn purity_set_untouched_and_result_repeatable() {
    let filters = set(&["when:today", "sort:date", "source:closed"]);
    let before = filters.clone();
    for _ in 0..64 {
        assert!(is_filter_active(&filters, "when", "today"));
        assert!(!is_filter_active(&filters, "when", "month"));
    }
    assert_eq!(filters, before); // input set untouched — no mutation at this position
}

#[test]
fn edge_empty_set_always_false_and_empty_ids_compose() {
    let empty: HashSet<String> = HashSet::new();
    for (g, o) in [("when", "today"), ("", ""), ("日", "本")] {
        assert!(!is_filter_active(&empty, g, o)); // empty state ⇒ never active
    }
    // Empty ids compose to the bare separator ":" — the format holds even
    // at the degenerate corners (pinned, not special-cased).
    let degenerate = set(&[":"]);
    assert!(is_filter_active(&degenerate, "", ""));
    assert!(!is_filter_active(&degenerate, ":", ""));
}

#[test]
fn security_colon_collision_pin_and_large_set_no_panic() {
    // Quirk of the original (recorded, NOT fixed): the composite key is
    // NOT escaped, so ids containing ":" collide across groups —
    // ("a:b","c") and ("a","b:c") share the key "a:b:c".
    let filters = set(&["a:b:c"]);
    assert!(is_filter_active(&filters, "a:b", "c"));
    assert!(is_filter_active(&filters, "a", "b:c"));
    // Inert payloads pass through verbatim — no sanitization at this
    // position; a 1000-entry set answers without panic.
    let payload = "<script>\"&'";
    let mut big: HashSet<String> = (0..1000).map(|i| format!("{}:{}", payload, i)).collect();
    big.insert(format!("{}:{}", payload, 999)); // already present — Set semantics
    assert_eq!(big.len(), 1000);
    assert!(is_filter_active(&big, payload, "999"));
    assert!(!is_filter_active(&big, payload, "1000"));
}

#[test]
fn family_base_contract_call_site_pairs() {
    // Family ×1 — the only definition; every other occurrence in `src/`
    // is a call site. The base contract serves all of them: the WHEN_DAYS
    // ids (Search `:91`), the History sort/source pairs (`:325`/`:277`),
    // the Downloads type ids (`:251`), the Media folder paths (`:426`).
    let filters: HashSet<String> = WHEN_DAYS
        .iter()
        .map(|(id, _)| format!("when:{}", id))
        .chain(std::iter::once("sort:date".to_string()))
        .chain(std::iter::once("source:closed".to_string()))
        .chain(std::iter::once("type:images".to_string()))
        .chain(std::iter::once("folder:/home/x".to_string()))
        .collect();
    for (id, _) in WHEN_DAYS {
        assert!(is_filter_active(&filters, "when", id));
    }
    assert!(is_filter_active(&filters, "sort", "date"));
    assert!(is_filter_active(&filters, "source", "closed"));
    assert!(is_filter_active(&filters, "type", "images"));
    assert!(is_filter_active(&filters, "folder", "/home/x"));
    assert!(!is_filter_active(&filters, "sort", "lastvisited"));
}
