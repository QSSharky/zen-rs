// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Disposition of a `ZenSpacesSyncTracker` engine-op override; observed
/// empty contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncTrackerOpDisposition {
    /// The tracker hook has no behavior in the Spaces sync engine.
    NoBehavior,
}

/// Clean-room `trackRemainingChanges()` of `ZenSpacesSyncTracker`. Original `src/zen/sync/ZenSpacesSync.sys.mjs:176`
/// details: FUNCTIONS.md (track_remaining_changes).
#[must_use]
pub fn track_remaining_changes() -> SyncTrackerOpDisposition {
    SyncTrackerOpDisposition::NoBehavior
}
