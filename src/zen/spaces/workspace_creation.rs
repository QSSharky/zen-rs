// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Disposition of a `connectedMoveCallback` invocation; observed empty contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElementMoveDisposition {
    /// The element lifecycle hook has no base behavior; nothing is performed.
    NoBaseBehavior,
}

/// Clean-room `connectedMoveCallback()` of `nsZenWorkspaceCreation`. Original `src/zen/spaces/ZenSpaceCreation.mjs:154`
/// details: FUNCTIONS.md (connected_move_callback).
#[must_use]
pub fn connected_move_callback() -> ElementMoveDisposition {
    ElementMoveDisposition::NoBaseBehavior
}
