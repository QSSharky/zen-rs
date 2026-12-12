// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{active_when_days, WHEN_DAYS};

fn reference_active_when_days(is_filter_active: impl Fn(&str) -> bool) -> Option<i64> {
    // Independent test reference for original `WHEN_DAYS` scan + `isFilterActive("when",id)`.
    [("today", 1), ("week", 7), ("month", 30)]
        .iter()
        .find(|(id, _days)| is_filter_active(id))
        .map(|(_id, days)| *days)
}

#[test]
fn unit_null_when_no_when_option_active() {
    assert_eq!(active_when_days(|_| false), None);
    assert_eq!(WHEN_DAYS, [("today", 1), ("week", 7), ("month", 30)]);
}

#[test]
fn unit_today_week_month_days() {
    assert_eq!(active_when_days(|id| id == "today"), Some(1));
    assert_eq!(active_when_days(|id| id == "week"), Some(7));
    assert_eq!(active_when_days(|id| id == "month"), Some(30));
}

#[test]
fn edge_first_active_in_when_days_order_wins() {
    assert_eq!(
        active_when_days(|id| id == "today" || id == "week"),
        Some(1)
    );
    assert_eq!(
        active_when_days(|id| id == "week" || id == "month"),
        Some(7)
    );
}

#[test]
fn edge_unknown_when_id_not_passed_through() {
    assert_eq!(active_when_days(|id| id == "unknown"), None);
    assert_eq!(active_when_days(|id| id == "TODAY"), None);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cases = [
        vec![],
        vec!["today"],
        vec!["week"],
        vec!["month"],
        vec!["unknown"],
        vec!["month", "today"],
        vec!["week", "month", "today"],
    ];
    for active in cases {
        let is_active = |id: &str| active.iter().any(|x| *x == id);
        assert_eq!(
            active_when_days(is_active),
            reference_active_when_days(is_active)
        );
    }
}

#[test]
fn security_no_unsafe_no_panic_no_unknown_kind() {
    // Only known `WHEN_DAYS` + closure; no DOM/strings/unknown kinds; no unsafe/FFI/command; no panic.
    assert_eq!(
        active_when_days(|_| false),
        reference_active_when_days(|_| false)
    );
    assert_eq!(active_when_days(|id| id == "<script>"), None);
    assert_eq!(active_when_days(|id| id == "; rm -rf /"), None);
}
