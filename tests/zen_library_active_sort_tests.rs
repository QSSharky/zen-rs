// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{active_sort, SORT_OPTIONS};

fn reference_active_sort(is_filter_active: impl Fn(&str) -> bool) -> &'static str {
    // Independent test reference for `SORT_OPTIONS.find(...) ?? "date"`.
    ["date", "site", "mostvisited", "lastvisited"]
        .iter()
        .copied()
        .find(|id| is_filter_active(id))
        .unwrap_or("date")
}

#[test]
fn unit_default_date() {
    assert_eq!(active_sort(|_| false), "date");
    assert_eq!(SORT_OPTIONS, ["date", "site", "mostvisited", "lastvisited"]);
}

#[test]
fn unit_each_sort_option() {
    for option in SORT_OPTIONS {
        assert_eq!(active_sort(|id| id == option), option);
    }
}

#[test]
fn edge_first_active_option_wins() {
    assert_eq!(active_sort(|id| id == "site" || id == "date"), "date");
    assert_eq!(
        active_sort(|id| id == "mostvisited" || id == "lastvisited"),
        "mostvisited"
    );
}

#[test]
fn edge_unknown_sort_not_passed_through() {
    assert_eq!(active_sort(|id| id == "unknown"), "date");
    assert_eq!(active_sort(|_| true), "date");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cases: Vec<Vec<&str>> = vec![
        vec![],
        vec!["date"],
        vec!["site"],
        vec!["mostvisited"],
        vec!["lastvisited"],
        vec!["unknown"],
        vec!["lastvisited", "date"],
        vec!["mostvisited", "site", "date"],
    ];
    for active in cases {
        let is_active = |id: &str| active.iter().any(|x| *x == id);
        assert_eq!(active_sort(is_active), reference_active_sort(is_active));
    }
}

#[test]
fn security_no_unsafe_no_panic_no_unknown_kind() {
    // Closure + known `SORT_OPTIONS`; no strings from DOM/commands; no FFI; unknown not passed through.
    assert_eq!(active_sort(|_| false), reference_active_sort(|_| false));
}
