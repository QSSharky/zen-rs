// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Disposition of a `ZenSpacesSyncStore` engine-op override; observed
/// intentional suppression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncStoreOpDisposition {
    /// Arguments accepted and discarded; no store state changed.
    Ignored,
}

/// Clean-room `changeItemID()` of `ZenSpacesSyncStore`.
///
/// Original `src/zen/sync/ZenSpacesSync.sys.mjs:74`:
/// `async changeItemID() {}` — empty override inside
/// `class ZenSpacesSyncStore extends Store` (`:42`). The sibling `wipe()`
/// override (`:70-72`, comment: "Never delete user data on an engine wipe.")
/// shows the observed pattern: engine mutations that would rename or delete
/// user data are intentionally suppressed for the Spaces store. The base
/// `Store.changeItemID(id, newID)` API accepts two identifiers (call sites in
/// `src/zen/tests/mochitests/sync/test_forms_store.js:97`,
/// `test_addons_store.js:591`); the Spaces override ignores them. Rust models
/// the accepted-and-discarded arguments explicitly (`&self`-free pure unit);
/// no store mutation, no model access, no DOM, no FFI, no async runtime
/// (the `async` keyword imposes no observable contract beyond ordering;
/// recorded, not fabricated). `track_remaining_changes` separate original
/// position.
#[must_use]
pub fn change_item_id(_id: &str, _new_id: &str) -> SyncStoreOpDisposition {
    SyncStoreOpDisposition::Ignored
}
