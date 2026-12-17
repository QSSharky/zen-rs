// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the `ZenEssentialsPromo.mjs` units (batch
//! B166 opens the file's port home — queue Q2982 `updatePinnedHeight`
//! first; Q2983 `connectedCallback`, Q2984 `remove` and Q2985
//! `createZenEssentialsPromo` follow in later windows).

/// Clean-room port: pinned-height update (`updatePinnedHeight`,
/// `src/zen/tabs/ZenEssentialsPromo.mjs:9-11`, Q2982). ZERO-ARG
/// pure delegation: the function body is the single call
/// `gZenWorkspaces.updateTabsContainers()` — the port forwards
/// NOTHING to the seam (the JS call is argument-less; probe U2) and
/// the seam's (absent) answer is dropped (the function returns
/// undefined). The `gZenWorkspaces` global is host state — the
/// delegation travels as the injected handle (the
/// `is_tab_group_label` delegation precedent, B164). Probe
/// b166_probe.js U1–U3, P-U.
pub fn update_pinned_height(update_tabs_containers: impl FnOnce()) {
    // JS: gZenWorkspaces.updateTabsContainers();
    // (the seam name follows the `tabs_toolbar.rs` recorded-seam
    // precedent — the same call site family.)
    update_tabs_containers();
}
