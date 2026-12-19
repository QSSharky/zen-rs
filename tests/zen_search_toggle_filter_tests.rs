// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#toggleFilter(group, optionId)` —
// `src/zen/library/sections/ZenLibrarySearchSection.mjs:161` (Q1670 —
// size 16): the WRITTEN-STATE pure transition. Citation:
// ZenLibrarySearchSection.mjs:161 — the queue row Q1670 (own line, exact,
// no range). Pins from probe b344_probe.js TF1-TF7 (Node host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::search::toggle_filter;
use rewritten_rust::zen::library::sections::search::FilterGroup;
use rewritten_rust::zen::library::sections::search::FilterOption;
use std::cell::RefCell;
use std::collections::HashSet;

/// The IN-TEST reference — an independent re-derivation (Vec-shape set with
/// sorted comparison; a different algorithm shape from the port's HashSet).
fn ref_toggle(
    active: &[&str],
    group_id: &str,
    exclusive: bool,
    option_ids: &[&str],
    option_id: &str,
) -> Vec<String> {
    let key = format!("{}:{}", group_id, option_id);
    // wasActive captured BEFORE the exclusive deletes (the QUIRK).
    let was_active = active.contains(&key.as_str());
    let mut next: Vec<String> = active.iter().map(|s| s.to_string()).collect();
    if exclusive {
        for oid in option_ids {
            let gk = format!("{}:{}", group_id, oid);
            next.retain(|k| k != &gk);
        }
    }
    if was_active {
        next.retain(|k| k != &key);
    } else if !next.contains(&key) {
        next.push(key);
    }
    next.sort();
    next
}

fn opt(id: &str) -> FilterOption {
    FilterOption {
        id: id.to_string(),
        l10n_id: None,
        label: None,
        icon: None,
        disabled: None,
    }
}

fn group(id: &str, exclusive: Option<bool>, option_ids: &[&str]) -> FilterGroup {
    FilterGroup {
        id: id.to_string(),
        title_l10n_id: String::new(),
        exclusive,
        options: option_ids.iter().map(|o| opt(o)).collect(),
    }
}

/// Runs the port with the two recorded-call seams; returns the new set +
/// the leg sequence (the B232 recorded-call convention).
fn run(active: &[&str], group: &FilterGroup, option_id: &str) -> (HashSet<String>, Vec<String>) {
    let legs: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let set: HashSet<String> = active.iter().map(|s| s.to_string()).collect();
    let next = toggle_filter(
        &set,
        group,
        option_id,
        || legs.borrow_mut().push("request_update".to_string()),
        || legs.borrow_mut().push("on_filters_changed".to_string()),
    );
    (next, legs.into_inner())
}

fn sorted(set: &HashSet<String>) -> Vec<String> {
    let mut v: Vec<String> = set.iter().cloned().collect();
    v.sort();
    v
}

#[test]
fn unit_nonexclusive_add() {
    // TF1: non-exclusive, NOT active — the key is ADDED.
    let g = group("a", Some(false), &["1", "2"]);
    let (next, _) = run(&["a:1"], &g, "2");
    assert_eq!(sorted(&next), vec!["a:1".to_string(), "a:2".to_string()]);
}

#[test]
fn unit_nonexclusive_remove() {
    // TF2: non-exclusive, ACTIVE — the key is DELETED.
    let g = group("a", Some(false), &["1", "2"]);
    let (next, _) = run(&["a:1", "a:2"], &g, "1");
    assert_eq!(sorted(&next), vec!["a:2".to_string()]);
}

#[test]
fn edge_exclusive_add() {
    // TF3: exclusive, NOT active — the group is cleared, the key is ADDED.
    let g = group("a", Some(true), &["1", "2"]);
    let (next, _) = run(&["a:1", "b:9"], &g, "2");
    assert_eq!(sorted(&next), vec!["a:2".to_string(), "b:9".to_string()]);
}

#[test]
fn edge_exclusive_active_quirk() {
    // TF4: the QUIRK — exclusive, ACTIVE — wasActive captured BEFORE the
    // exclusive loop; the group (incl. the key) is cleared; the key is NOT
    // re-added (the clicked option ends INACTIVE).
    let g = group("a", Some(true), &["1", "2"]);
    let (next, _) = run(&["a:1", "a:2", "b:9"], &g, "1");
    assert_eq!(sorted(&next), vec!["b:9".to_string()]);
}

#[test]
fn edge_key_format() {
    // TF5: the key format — `${group.id}:${optionId}` (colon VERBATIM).
    let g = group("my-group", Some(false), &[]);
    let (next, _) = run(&[], &g, "opt-1");
    assert_eq!(sorted(&next), vec!["my-group:opt-1".to_string()]);
}

#[test]
fn edge_exclusive_clears_all() {
    // TF6: exclusive clears ALL group options (the loop over group.options).
    let g = group("a", Some(true), &["1", "2", "3"]);
    let (next, _) = run(&["a:1", "a:2", "a:3"], &g, "5");
    assert_eq!(sorted(&next), vec!["a:5".to_string()]);
}

#[test]
fn edge_leg_order() {
    // The recorded-call legs IN ORDER (B232): request_update FIRST,
    // on_filters_changed SECOND (both ALWAYS called).
    let g = group("a", Some(false), &["1"]);
    let (_, legs) = run(&[], &g, "1");
    assert_eq!(
        legs,
        vec![
            "request_update".to_string(),
            "on_filters_changed".to_string()
        ]
    );
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the branch domain.
    let cases: Vec<(&[&str], &str, bool, &[&str], &str)> = vec![
        (&["a:1"], "a", false, &["1", "2"], "2"),
        (&["a:1", "a:2"], "a", false, &["1", "2"], "1"),
        (&["a:1", "b:9"], "a", true, &["1", "2"], "2"),
        (&["a:1", "a:2", "b:9"], "a", true, &["1", "2"], "1"),
        (&[], "a", true, &["1", "2", "3"], "5"),
    ];
    for (active, gid, exclusive, oids, oid) in cases {
        let g = group(gid, Some(exclusive), oids);
        let (next, _) = run(active, &g, oid);
        let expected = ref_toggle(active, gid, exclusive, oids, oid);
        assert_eq!(sorted(&next), expected);
    }
}

#[test]
fn purity_1000_calls() {
    // TF7: x1000 — deterministic per input.
    for i in 0..1000 {
        let exclusive = i % 2 == 0;
        let g = group("a", Some(exclusive), &["1"]);
        let a = run(&["a:1"], &g, "1");
        let b = run(&["a:1"], &g, "1");
        assert_eq!(sorted(&a.0), sorted(&b.0));
        assert_eq!(a.1, b.1);
    }
}
