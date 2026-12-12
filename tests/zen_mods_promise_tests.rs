// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::mods::{
    promise, FileImportEvent, FileImportOutcome, FileImportResolution, IMPORT_TIMEOUT_MS,
};

fn reference_promise(event: FileImportEvent) -> FileImportOutcome {
    // Independent test reference for the `new Promise` executor contract at
    // zen-settings.js:206-221, re-derived with if/else instead of match:
    // change -> resolve(file) with the pending timeout cleared;
    // 60000 ms -> resolve(null) (abort warn), nothing to clear;
    // cancel -> timeout cleared, no resolve (pending quirk).
    if event == FileImportEvent::FileSelected {
        FileImportOutcome {
            resolution: FileImportResolution::ResolveFile,
            timeout_cleared: true,
        }
    } else if event == FileImportEvent::TimeoutReached {
        FileImportOutcome {
            resolution: FileImportResolution::ResolveNullAbort,
            timeout_cleared: false,
        }
    } else {
        FileImportOutcome {
            resolution: FileImportResolution::PendingForever,
            timeout_cleared: true,
        }
    }
}

#[test]
fn unit_timeout_constant_observed() {
    // Observed at zen-settings.js:219 (`setTimeout(..., 60000)`).
    assert_eq!(IMPORT_TIMEOUT_MS, 60_000);
}

#[test]
fn unit_each_event_resolves_once() {
    assert_eq!(
        promise(FileImportEvent::FileSelected),
        FileImportOutcome {
            resolution: FileImportResolution::ResolveFile,
            timeout_cleared: true,
        }
    );
    assert_eq!(
        promise(FileImportEvent::TimeoutReached),
        FileImportOutcome {
            resolution: FileImportResolution::ResolveNullAbort,
            timeout_cleared: false,
        }
    );
    assert_eq!(
        promise(FileImportEvent::Cancelled),
        FileImportOutcome {
            resolution: FileImportResolution::PendingForever,
            timeout_cleared: true,
        }
    );
}

#[test]
fn edge_pure_function_repeated_calls_stable() {
    // No state, no listener registry, no timer: the same event always yields
    // the same outcome; order of calls is irrelevant.
    for _ in 0..5 {
        assert_eq!(
            promise(FileImportEvent::Cancelled),
            promise(FileImportEvent::Cancelled)
        );
        assert_eq!(
            promise(FileImportEvent::FileSelected).resolution,
            FileImportResolution::ResolveFile
        );
    }
    assert_eq!(
        promise(FileImportEvent::TimeoutReached).resolution,
        FileImportResolution::ResolveNullAbort
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    for event in [
        FileImportEvent::FileSelected,
        FileImportEvent::TimeoutReached,
        FileImportEvent::Cancelled,
    ] {
        assert_eq!(
            promise(event),
            reference_promise(event),
            "mismatch for {event:?}"
        );
    }
}

#[test]
fn security_enum_domain_no_dom_no_timer_no_panic() {
    // Enum-only domain: `<script>alert(1)</script>`, `javascript:alert(1)`,
    // `; rm -rf /` are not representable as inputs (type-level guarantee).
    // No DOM input element, no event listener, no timer thread, no JS promise
    // machinery is modeled — the pure decision for an observed event is the
    // contract; no panic possible.
    let outcomes = [
        promise(FileImportEvent::FileSelected),
        promise(FileImportEvent::TimeoutReached),
        promise(FileImportEvent::Cancelled),
    ];
    for outcome in outcomes {
        assert!(
            outcome.resolution != FileImportResolution::PendingForever || outcome.timeout_cleared
        );
    }
}
