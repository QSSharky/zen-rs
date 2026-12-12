// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::active_types;
use std::cell::RefCell;

thread_local! {
    static CALLS: RefCell<Vec<(String, String)>> = RefCell::new(Vec::new());
}

fn reset_calls() {
    CALLS.with(|calls| calls.borrow_mut().clear());
}

fn recorded_calls() -> Vec<(String, String)> {
    CALLS.with(|calls| calls.borrow().clone())
}

/// Build the group-id list from string literals.
fn groups(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| id.to_string()).collect()
}

#[test]
fn unit_filter_keeps_only_matching_ids() {
    let ids = groups(&["images", "video", "audio", "doc"]);
    let result = active_types(&ids, |_kind, id| id == "video" || id == "doc");
    assert_eq!(result, vec!["video".to_string(), "doc".to_string()]);
}

#[test]
fn unit_input_order_and_count_preserved() {
    // Array.prototype.filter preserves input order and duplicates; the
    // projection must mirror that (no sorting, no dedup).
    let ids = groups(&["b", "a", "c", "a"]);
    let keep_all = active_types(&ids, |_kind, _id| true);
    assert_eq!(keep_all, ids);
    let keep_none = active_types(&ids, |_kind, _id| false);
    assert!(keep_none.is_empty());
}

#[test]
fn unit_kind_argument_is_literal_type() {
    // The "type" kind literal is pinned inside the unit body, exactly where
    // the original binds it; one predicate call per element, in input order.
    reset_calls();
    let ids = groups(&["images", "video", "audio"]);
    let result = active_types(&ids, |kind, id| {
        CALLS.with(|calls| calls.borrow_mut().push((kind.to_string(), id.to_string())));
        false
    });
    assert!(result.is_empty());
    let recorded = recorded_calls();
    assert_eq!(recorded.len(), 3);
    for (kind, _) in &recorded {
        assert_eq!(kind, "type");
    }
    let id_argument_order: Vec<&str> = recorded.iter().map(|(_, id)| id.as_str()).collect();
    assert_eq!(id_argument_order, vec!["images", "video", "audio"]);
}

#[test]
fn unit_empty_file_groups_yields_empty_without_calls() {
    reset_calls();
    let result = active_types(&[], |kind, id| {
        CALLS.with(|calls| calls.borrow_mut().push((kind.to_string(), id.to_string())));
        true
    });
    assert!(result.is_empty());
    assert!(recorded_calls().is_empty());
}

#[test]
fn behavioral_equivalence_independent_reference() {
    // Independent reference model: an explicit loop collecting matching
    // elements — a distinct code path from Iterator::filter.
    fn reference(ids: &[String], pred: impl Fn(&str, &str) -> bool) -> Vec<String> {
        let mut out = Vec::new();
        for id in ids {
            if pred("type", id) {
                out.push(id.clone());
            }
        }
        out
    }
    let ids = groups(&["images", "video", "audio", "doc", "pdf"]);
    let predicates: Vec<Box<dyn Fn(&str, &str) -> bool>> = vec![
        Box::new(|_kind, _id| true),
        Box::new(|_kind, _id| false),
        Box::new(|_kind, id| id == "video"),
        Box::new(|_kind, id| id.starts_with('d')),
        Box::new(|kind, id| kind == "type" && id.len() > 3),
    ];
    for pred in &predicates {
        let unit = active_types(&ids, |kind, id| pred(kind, id));
        let model = reference(&ids, |kind, id| pred(kind, id));
        assert_eq!(unit, model);
    }
}

#[test]
fn purity_repeated_calls_are_identical_and_input_untouched() {
    let ids = groups(&["images", "video", "doc"]);
    let before = ids.clone();
    let predicate = |_kind: &str, id: &str| id != "video";
    let first = active_types(&ids, predicate);
    let second = active_types(&ids, predicate);
    assert_eq!(first, second);
    assert_eq!(ids, before);
}

#[test]
fn security_inert_payloads_pass_verbatim() {
    // Group ids are inert payloads: they pass filter → output verbatim,
    // with no interpretation, escaping or sanitising at this position.
    let ids = groups(&["", "a b", "Ünïcode", "img/png"]);
    let keep_all = active_types(&ids, |_kind, _id| true);
    assert_eq!(keep_all, ids);
    let only_empty = active_types(&ids, |_kind, id| id.is_empty());
    assert_eq!(only_empty, vec![String::new()]);
}
