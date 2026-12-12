// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{active_days_old, HISTORY_DAYS_OLD};

fn reference_active_days_old(active_when_days: Option<i64>) -> i64 {
    // Independent test reference: `activeWhenDays ?? HISTORY_DAYS_OLD`, not `||`.
    match active_when_days {
        Some(days) => days,
        None => 120,
    }
}

#[test]
fn unit_default_history_days_old_120() {
    assert_eq!(active_days_old(None), 120);
    assert_eq!(HISTORY_DAYS_OLD, 120);
}

#[test]
fn unit_some_preserved() {
    assert_eq!(active_days_old(Some(0)), 0);
    assert_eq!(active_days_old(Some(1)), 1);
    assert_eq!(active_days_old(Some(120)), 120);
    assert_eq!(active_days_old(Some(121)), 121);
    assert_eq!(active_days_old(Some(-1)), -1);
}

#[test]
fn edge_nullish_only_none_not_zero() {
    assert_eq!(active_days_old(Some(0)), 0);
    assert_ne!(active_days_old(Some(0)), active_days_old(None));
    assert_eq!(active_days_old(Some(i64::MIN)), i64::MIN);
    assert_eq!(active_days_old(Some(i64::MAX)), i64::MAX);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let values = [
        None,
        Some(0),
        Some(1),
        Some(-1),
        Some(119),
        Some(120),
        Some(121),
        Some(i64::MIN),
        Some(i64::MAX),
    ];
    for value in values {
        assert_eq!(active_days_old(value), reference_active_days_old(value));
    }
}

#[test]
fn security_no_unsafe_no_panic_no_unknown_kind() {
    // Only `Option<i64>`; no strings/URLs/commands/DOM/unknown kinds; no overflow; `Some(0)` not dropped.
    assert_eq!(active_days_old(Some(0)), reference_active_days_old(Some(0)));
    assert_eq!(
        active_days_old(Some(i64::MIN)),
        reference_active_days_old(Some(i64::MIN))
    );
    assert_eq!(
        active_days_old(Some(i64::MAX)),
        reference_active_days_old(Some(i64::MAX))
    );
}
