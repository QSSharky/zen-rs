// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{has_file, is_missing, DownloadFileState, DownloadTargetState};

/// Build the carrier from the three flat booleans (same surface as the
/// B037 has_file tests — the carrier is reused unchanged).
fn state(succeeded: bool, deleted: bool, exists: bool) -> DownloadFileState {
    DownloadFileState {
        succeeded,
        deleted,
        target: DownloadTargetState { exists },
    }
}

/// Independent reference model: the disjunction as an explicit
/// early-return chain — a distinct code path from the unit's `||`/`&&`
/// expression.
fn reference_is_missing(succeeded: bool, deleted: bool, exists: bool) -> bool {
    if deleted {
        return true;
    }
    if succeeded && !exists {
        return true;
    }
    false
}

#[test]
fn unit_true_when_deleted_even_if_file_present() {
    assert!(is_missing(state(true, true, true)));
    assert!(is_missing(state(false, true, false)));
}

#[test]
fn unit_true_when_succeeded_but_file_gone() {
    assert!(is_missing(state(true, false, false)));
}

#[test]
fn unit_false_when_row_complete() {
    assert!(!is_missing(state(true, false, true)));
}

#[test]
fn unit_false_when_neither_deleted_nor_succeeded() {
    // Guards the `succeeded` conjunct: a download that never succeeded is
    // not missing even when its target is absent — it never landed anywhere.
    assert!(!is_missing(state(false, false, false)));
    assert!(!is_missing(state(false, false, true)));
}

#[test]
fn behavioral_equivalence_exhaustive_bool_domain() {
    for succeeded in [false, true] {
        for deleted in [false, true] {
            for exists in [false, true] {
                assert_eq!(
                    is_missing(state(succeeded, deleted, exists)),
                    reference_is_missing(succeeded, deleted, exists),
                    "succeeded={} deleted={} exists={}",
                    succeeded,
                    deleted,
                    exists
                );
            }
        }
    }
}

#[test]
fn behavioral_not_the_inverse_of_has_file() {
    // Pin: is_missing shares the carrier with has_file (B037) but is NOT
    // its negation — a never-succeeded download with the file present is
    // neither "has file" nor "missing", so the inverse would be wrong.
    let row = state(false, false, true);
    assert!(!has_file(row));
    assert!(!is_missing(row));
    let never_landed = state(false, false, false);
    assert!(!has_file(never_landed));
    assert!(!is_missing(never_landed));
}

#[test]
fn purity_carrier_is_copy_and_repeated_calls_stable() {
    let row = state(true, false, false);
    let copy = row; // carrier is Copy — not consumed
    assert_eq!(is_missing(row), is_missing(copy));
    assert_eq!(is_missing(row), is_missing(row));
}
