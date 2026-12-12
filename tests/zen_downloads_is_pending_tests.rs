// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{is_pending, DownloadProgressState};

/// Build the carrier from the three flat booleans.
fn state(stopped: bool, canceled: bool, has_partial_data: bool) -> DownloadProgressState {
    DownloadProgressState {
        stopped,
        canceled,
        has_partial_data,
    }
}

/// Independent reference model: the disjunction as an explicit
/// early-return chain — a distinct code path from the unit's `||`/`&&`
/// expression.
fn reference_is_pending(stopped: bool, canceled: bool, has_partial_data: bool) -> bool {
    if !stopped {
        return true;
    }
    if canceled && has_partial_data {
        return true;
    }
    false
}

#[test]
fn unit_true_when_not_stopped() {
    assert!(is_pending(state(false, false, false)));
    assert!(is_pending(state(false, true, true)));
}

#[test]
fn unit_true_when_stopped_canceled_with_partial() {
    assert!(is_pending(state(true, true, true)));
}

#[test]
fn unit_false_when_stopped_and_not_canceled() {
    assert!(!is_pending(state(true, false, true)));
    assert!(!is_pending(state(true, false, false)));
}

#[test]
fn unit_false_when_stopped_canceled_without_partial() {
    assert!(!is_pending(state(true, true, false)));
}

#[test]
fn behavioral_equivalence_exhaustive_bool_domain() {
    for stopped in [false, true] {
        for canceled in [false, true] {
            for has_partial_data in [false, true] {
                assert_eq!(
                    is_pending(state(stopped, canceled, has_partial_data)),
                    reference_is_pending(stopped, canceled, has_partial_data),
                    "stopped={} canceled={} has_partial_data={}",
                    stopped,
                    canceled,
                    has_partial_data
                );
            }
        }
    }
}

#[test]
fn edge_family_nullish_guard_absent_at_this_position() {
    // Q1436 (src/zen/library/ZenLibraryWidget.sys.mjs:588-593) wraps the
    // same inner expression in a `!!download &&` guard: for a nullish
    // download the widget position yields false while this position would
    // throw. Rust booleans are total — the nullish row is not representable
    // here and is NOT fabricated (recorded port quirk). This pin: on every
    // representable row the unit equals the UNGUARDED reference — no guard
    // term is detectable at this position.
    fn unguarded_reference(stopped: bool, canceled: bool, has_partial_data: bool) -> bool {
        !stopped || (canceled && has_partial_data)
    }
    for stopped in [false, true] {
        for canceled in [false, true] {
            for has_partial_data in [false, true] {
                assert_eq!(
                    is_pending(state(stopped, canceled, has_partial_data)),
                    unguarded_reference(stopped, canceled, has_partial_data)
                );
            }
        }
    }
}

#[test]
fn security_output_surface_is_pure_boolean() {
    // The output is a plain bool; carrier data does not travel into the
    // result, and the carrier is Copy — not consumed by the call.
    let row = state(false, true, true);
    let result: bool = is_pending(row);
    assert!(result);
    let copy = row;
    assert_eq!(result, is_pending(copy));
}
