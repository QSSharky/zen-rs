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

/// Clean-room `changeItemID()` of `ZenSpacesSyncStore`. Original `src/zen/sync/ZenSpacesSync.sys.mjs:74`
/// details: FUNCTIONS.md (change_item_id).
#[must_use]
pub fn change_item_id(_id: &str, _new_id: &str) -> SyncStoreOpDisposition {
    SyncStoreOpDisposition::Ignored
}
