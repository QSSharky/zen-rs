// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Inert pinned-tab listener registration; data only, never invoked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinnedTabListener {
    /// Handler label recorded at registration; no callback storage or invocation.
    pub handler: String,
}

/// Clean-room `ZenPinnedTabsObserver.addPinnedTabListener`. Original `src/zen/tabs/ZenPinnedTabManager.mjs:61-63`: `addPinnedTabListener(listener)` pushes the
/// details: FUNCTIONS.md (add_pinned_tab_listener).
pub fn add_pinned_tab_listener(listeners: &mut Vec<PinnedTabListener>, handler: impl Into<String>) {
    listeners.push(PinnedTabListener {
        handler: handler.into(),
    });
}
