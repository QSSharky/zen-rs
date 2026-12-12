// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::sync::{change_item_id, SyncStoreOpDisposition};

fn reference_change_item_id() -> SyncStoreOpDisposition {
    // Independent test reference for the original empty override
    // `async changeItemID() {}` (ZenSpacesSync.sys.mjs:74): the Spaces store
    // intentionally suppresses the engine rename operation (pattern matches
    // sibling `wipe()`: "Never delete user data on an engine wipe.").
    SyncStoreOpDisposition::Ignored
}

#[test]
fn unit_arguments_accepted_and_disposition_ignored() {
    // Base Store API shape: changeItemID(id, newID) — two identifiers.
    assert_eq!(
        change_item_id("old-id", "new-id"),
        SyncStoreOpDisposition::Ignored
    );
    assert_eq!(change_item_id("", ""), SyncStoreOpDisposition::Ignored);
}

#[test]
fn edge_repeated_and_identical_ids() {
    // Identical old/new ids are still ignored (no state exists to compare).
    assert_eq!(
        change_item_id("same", "same"),
        SyncStoreOpDisposition::Ignored
    );
    for _ in 0..5 {
        assert_eq!(change_item_id("a", "b"), reference_change_item_id());
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let pairs = [
        ("id1", "id2"),
        ("", "x"),
        ("x", ""),
        ("uuid-ish", "uuid-ish-2"),
    ];
    for (id, new_id) in pairs {
        assert_eq!(change_item_id(id, new_id), reference_change_item_id());
    }
}

#[test]
fn security_hostile_strings_are_data_and_discarded() {
    // Inert payloads (labels, never executed): the identifiers are accepted as
    // plain data and discarded — no string output, no store mutation, no DOM,
    // no FFI; `<script>alert(1)</script>`, `javascript:alert(1)`, `; rm -rf /`
    // cannot reach any sink. No panic on any input.
    assert_eq!(
        change_item_id("<script>alert(1)</script>", "javascript:alert(1)"),
        SyncStoreOpDisposition::Ignored
    );
    assert_eq!(
        change_item_id("; rm -rf /", ""),
        SyncStoreOpDisposition::Ignored
    );
    assert_eq!(
        change_item_id("", "; rm -rf /"),
        SyncStoreOpDisposition::Ignored
    );
}
