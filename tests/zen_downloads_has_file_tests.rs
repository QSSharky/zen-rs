// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{has_file, DownloadFileState, DownloadTargetState};

/// Build the carrier from the three flat booleans.
fn state(succeeded: bool, deleted: bool, exists: bool) -> DownloadFileState {
    DownloadFileState {
        succeeded,
        deleted,
        target: DownloadTargetState { exists },
    }
}

/// Independent reference model: the conjunction as an explicit
/// early-return chain — distinct code path from the unit's `&&`
/// expression.
fn reference_has_file(succeeded: bool, deleted: bool, exists: bool) -> bool {
    if !succeeded {
        return false;
    }
    if deleted {
        return false;
    }
    exists
}

#[test]
fn unit_true_only_when_all_three_hold() {
    // Observed contract (`ZenLibraryDownloadsSection.mjs:213-215`):
    // true exactly when succeeded && !deleted && target.exists.
    assert!(has_file(state(true, false, true)));
}

#[test]
fn unit_each_conjunct_is_necessary() {
    // Member roles pinned: each conjunct alone can falsify the
    // result; `deleted` is negated by the body (deleted=true
    // falsifies even with the other members true).
    assert!(!has_file(state(false, false, true))); // succeeded=false
    assert!(!has_file(state(true, true, true))); // deleted=true (negated)
    assert!(!has_file(state(true, false, false))); // target.exists=false
}

#[test]
fn behavioral_equivalence_exhaustive_bool_domain() {
    // Over the total boolean domain (all 8 combinations): the unit
    // equals the independent reference model everywhere (the
    // projection is exact — recorded domain argument).
    for succeeded in [false, true] {
        for deleted in [false, true] {
            for exists in [false, true] {
                assert_eq!(
                    has_file(state(succeeded, deleted, exists)),
                    reference_has_file(succeeded, deleted, exists),
                    "mismatch for ({succeeded}, {deleted}, {exists})"
                );
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // Pure projection: no state, no inputs beyond the carrier —
    // repeated calls give identical results.
    let carrier = state(true, false, true);
    assert_eq!(has_file(carrier), has_file(carrier));
}

#[test]
fn purity_carrier_is_copy_not_consumed() {
    // The carrier is Copy: reusing it across calls preserves its
    // value (nothing is mutated or consumed at this position).
    let carrier = state(false, true, true);
    let first = has_file(carrier);
    let second = has_file(carrier);
    assert_eq!(first, second);
    assert_eq!(
        carrier,
        state(false, true, true),
        "carrier must be unchanged after the call"
    );
}

#[test]
fn security_output_surface_is_pure_boolean() {
    // No input domain beyond booleans and no output beyond bool: no
    // data can ride through this position (the type domain pins the
    // surface — nothing textual, no handles, no capacity for
    // payloads).
    let out = has_file(state(true, false, true));
    assert!(out || !out); // total: always exactly one boolean
    assert_eq!(out, true);
}

#[test]
fn edge_family_nullish_domain_difference_recorded() {
    // Divergent same-name family (recorded in FINDINGS): the widget
    // sibling Q1414 (`ZenLibraryWidget.sys.mjs:290-295`) uses
    // `?.` + `!!` coercions — its nullish-download domain yields
    // `false` instead of throwing. Rust booleans are total: the
    // nullish row is not representable here and is NOT fabricated at
    // this position; this test pins that the representable domain
    // stays exact (all-false row = the widget position's nullish
    // result shape, for reference only).
    assert!(!has_file(state(false, false, false)));
}
