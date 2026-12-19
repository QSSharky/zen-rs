// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `canRetry` —
// `src/zen/library/ZenLibraryUtils.sys.mjs:239-246` (Q1453 — size 8,
// the ZenLibraryUtils «download status» trio). Citation:
// ZenLibraryUtils.sys.mjs:239 — the queue row Q1453 (own line, exact
// — the B348 self-citation discipline: NO sibling file:line cites;
// the is_blocked Q1106 composition is cited by name/Q-id only).
// Pins from probe b350_probe.js R1-R8 (Node host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::zen_library_utils::{
    can_retry, BlockedDownloadError, CanRetryDownload,
};
use std::cell::RefCell;

fn run_can_retry(download: CanRetryDownload) -> bool {
    can_retry(download)
}

fn blocked_download(because: bool) -> Option<BlockedDownloadError> {
    Some(BlockedDownloadError {
        because_blocked_by_reputation_check: because,
    })
}

// R1: the true case — stopped, not succeeded, not blocked, canceled.
#[test]
fn unit_true_case_all_legs() {
    let download = CanRetryDownload {
        stopped: true,
        succeeded: false,
        error: None,
        canceled: true,
    };
    assert!(run_can_retry(download));
}

// R2: blocked (because=true) — the !isBlocked leg kills it.
#[test]
fn unit_blocked_leg_kills() {
    let download = CanRetryDownload {
        stopped: true,
        succeeded: false,
        error: blocked_download(true),
        canceled: true,
    };
    assert!(!run_can_retry(download));
}

// R3: succeeded — the second leg kills it.
#[test]
fn unit_succeeded_leg_kills() {
    let download = CanRetryDownload {
        stopped: true,
        succeeded: true,
        error: None,
        canceled: true,
    };
    assert!(!run_can_retry(download));
}

// R4: not stopped — the first leg kills it.
#[test]
fn unit_not_stopped_leg_kills() {
    let download = CanRetryDownload {
        stopped: false,
        succeeded: false,
        error: None,
        canceled: true,
    };
    assert!(!run_can_retry(download));
}

// R5+R7: the QUIRK — `!!error` is PRESENCE only: because=false
// STILL counts as "has error" (the fourth leg survives via
// !!error, NOT via canceled); canceled=true + because=false —
// both disjuncts differ, still true.
#[test]
fn behavioral_presence_only_error_leg() {
    let r5 = CanRetryDownload {
        stopped: true,
        succeeded: false,
        canceled: false,
        error: blocked_download(false),
    };
    assert!(run_can_retry(r5));
    let r7 = CanRetryDownload {
        stopped: true,
        succeeded: false,
        canceled: true,
        error: blocked_download(false),
    };
    assert!(run_can_retry(r7));
}

// R6: the fourth leg without cancel and without error — false.
// Boundaries: every other leg favorable, the pair (canceled=false,
// error=None) kills it.
#[test]
fn edge_no_cancel_no_error_false() {
    let download = CanRetryDownload {
        stopped: true,
        succeeded: false,
        error: None,
        canceled: false,
    };
    assert!(!run_can_retry(download));
    // The all-false download — false (the first leg dies).
    let empty = CanRetryDownload {
        stopped: false,
        succeeded: false,
        error: None,
        canceled: false,
    };
    assert!(!run_can_retry(empty));
    // Succeeded + presence-error — the second leg still kills.
    let succeeded = CanRetryDownload {
        stopped: true,
        succeeded: true,
        canceled: true,
        error: blocked_download(false),
    };
    assert!(!run_can_retry(succeeded));
}

// CHAIN-WITNESS: the third leg COMPOSES the in-crate is_blocked
// (Q1106 sibling, same module) — the reputation verdict ALONE
// decides the leg: because=true kills the retry EVEN with
// canceled=true; because=false leaves the leg open (the !!error
// presence decides instead).
#[test]
fn family_chain_witness_is_blocked_composition() {
    let blocked = CanRetryDownload {
        stopped: true,
        succeeded: false,
        canceled: true,
        error: blocked_download(true),
    };
    let unblocked = CanRetryDownload {
        stopped: true,
        succeeded: false,
        canceled: true,
        error: blocked_download(false),
    };
    assert!(!run_can_retry(blocked));
    assert!(run_can_retry(unblocked));
}

// R8: x1000 — deterministic across the boolean space; the witness
// re-derives the four-leg expression (is_blocked inlined).
#[test]
fn purity_1000_calls() {
    for i in 0..1000 {
        let download = CanRetryDownload {
            stopped: i % 2 == 0,
            succeeded: false,
            canceled: i % 3 == 0,
            error: if i % 5 == 0 {
                blocked_download(i % 7 == 0)
            } else {
                None
            },
        };
        let expected = download.stopped
            && !download.succeeded
            && !download
                .error
                .is_some_and(|error| error.because_blocked_by_reputation_check)
            && (download.canceled || download.error.is_some());
        assert_eq!(run_can_retry(download), expected, "i={i}");
    }
}
