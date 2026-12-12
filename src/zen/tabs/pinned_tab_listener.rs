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

/// Clean-room `ZenPinnedTabsObserver.addPinnedTabListener`.
///
/// Original `src/zen/tabs/ZenPinnedTabManager.mjs:61-63`: `addPinnedTabListener(listener)` pushes the
/// listener into `#listeners` (line 12); observer `ALL_EVENTS` `["TabPinned", "TabUnpinned"]` (line 10);
/// `#listenPinnedTabEvents` (lines 43-53) attaches the window listener; `#eventListener` (lines 55-59)
/// invokes every registered listener with `(event.type, event)`; `nsZenPinnedTabManager.init` (line 78)
/// registers `_onPinnedTabEvent`.
/// Pure append of one inert registration; no DOM `EventTarget`/window, no callback invocation,
/// no event dispatch, no `removeEventListener`, no `TabPinned`/`TabUnpinned` forwarding,
/// no unknown kind. `add_listener`, `add_event_listener`, `add_change_listeners` separate units.
pub fn add_pinned_tab_listener(listeners: &mut Vec<PinnedTabListener>, handler: impl Into<String>) {
    listeners.push(PinnedTabListener {
        handler: handler.into(),
    });
}
