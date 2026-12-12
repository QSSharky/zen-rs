// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{is_blocked, BlockedDownload, BlockedDownloadError};

fn blocked_download(because: bool) -> BlockedDownload {
    BlockedDownload {
        error: Some(BlockedDownloadError {
            because_blocked_by_reputation_check: because,
        }),
    }
}

/// Independent reference: an explicit match — a distinct mechanism from
/// the `Option` combinator chain.
fn reference_is_blocked(download: BlockedDownload) -> bool {
    match download.error {
        Some(error) => error.because_blocked_by_reputation_check,
        None => false,
    }
}

#[test]
fn unit_is_blocked_with_reputation_error() {
    // The error present with the reputation flag true (`:231-233`).
    assert!(is_blocked(blocked_download(true)));
}

#[test]
fn unit_is_blocked_without_reputation_error() {
    // The error present but the flag false — an error of another kind
    // does not answer blocked-by-reputation.
    assert!(!is_blocked(blocked_download(false)));
}

#[test]
fn edge_is_blocked_missing_error() {
    // The `?.` hop: a download without an error short-circuits — the
    // member is never read, the fold answers false. No
    // null-vs-undefined distinction (recorded).
    assert!(!is_blocked(BlockedDownload { error: None }));
}

#[test]
fn edge_is_blocked_member_domain() {
    // `becauseBlockedByReputationCheck` is a boolean in the observed
    // domain; the `!!` fold is exact over `{true, false}` — an undefined
    // member folds into the falsy side (recorded).
    assert!(!is_blocked(blocked_download(false)));
    assert!(is_blocked(blocked_download(true)));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let states = [
        (BlockedDownload { error: None }, false),
        (blocked_download(true), true),
        (blocked_download(false), false),
    ];
    for (download, expected) in states {
        assert_eq!(is_blocked(download), expected);
        assert_eq!(reference_is_blocked(download), expected);
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is an opaque download handle whose
    // members are an optional error tag and a boolean; inert strings are
    // not representable, pinned by the type. The consumers
    // (`ZenLibraryDownloadsSection.mjs:430`/`:495`/`:514`,
    // `ZenLibraryWidget.sys.mjs:357`, the internal guard `:243`) are
    // separate positions. No DOM, no FFI, no command execution, no panic.
    assert!(!is_blocked(BlockedDownload { error: None }));
    assert!(is_blocked(blocked_download(true)));
    assert!(!is_blocked(blocked_download(false)));
}
