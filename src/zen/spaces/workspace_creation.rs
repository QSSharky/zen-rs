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

/// Clean-room `connectedMoveCallback()` of `nsZenWorkspaceCreation`.
///
/// Original `src/zen/spaces/ZenSpaceCreation.mjs:154`:
/// `connectedMoveCallback() {}` — empty method of the `zen-workspace-creation`
/// custom element (`class nsZenWorkspaceCreation extends MozXULElement`, `:17`;
/// registered `:470`). Custom-element move lifecycle reaction (element moved
/// within/across document trees); observed with an empty body, no base
/// behavior. Sibling state `#hasConnected` (`:151`), `#isConfirmed` (`:152`)
/// and `connectedCallback` (`:156`) are separate units, not modeled here.
/// Observation: the hook is defined but not invoked anywhere in `src/`.
/// The disposition models the observed contract explicitly; no DOM, no
/// custom-element registration, no `MozXULElement`, no events, no arguments,
/// no state.
#[must_use]
pub fn connected_move_callback() -> ElementMoveDisposition {
    ElementMoveDisposition::NoBaseBehavior
}
