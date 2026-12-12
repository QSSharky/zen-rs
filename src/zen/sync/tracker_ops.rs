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

/// Clean-room `trackRemainingChanges()` of `ZenSpacesSyncTracker`.
///
/// Original `src/zen/sync/ZenSpacesSync.sys.mjs:176`:
/// `async trackRemainingChanges() {}` — empty override inside
/// `class ZenSpacesSyncTracker extends Tracker` (`:82`; tracker diffs
/// projections against the last-uploaded snapshot). The base engine `Tracker`
/// contract includes `trackRemainingChanges` (call sites in
/// `src/zen/tests/mochitests/sync/test_syncengine_sync.js:1381,1393`); the
/// Spaces override performs nothing. No arguments, no state, no snapshot
/// access, no DOM, no FFI, no async runtime (`async` keyword imposes no
/// observable contract beyond ordering; recorded, not fabricated).
/// `change_item_id` separate original position.
#[must_use]
pub fn track_remaining_changes() -> SyncTrackerOpDisposition {
    SyncTrackerOpDisposition::NoBehavior
}
