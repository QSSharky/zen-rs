// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::HashMap;
use std::sync::Arc;

pub struct ZenWindowSync {
    // Mocked fields
    swaped_tabs_entries_for_wc: HashMap<String, String>,
}

impl ZenWindowSync {
    pub fn new() -> Self {
        Self {
            swaped_tabs_entries_for_wc: HashMap::new(),
        }
    }

    pub fn on_window_close_and_browser_flushed(&self, browsers: Vec<String>) {
        // Mocked
    }

    pub fn on_tab_group_removed(&self, _event: &str) {
        // Mocked
    }

    pub fn on_tab_group_moved(&self, _event: &str) {
        // Mocked
    }

    pub fn on_tab_group_update(&self, _event: &str) {
        // Mocked
    }

    pub fn on_tab_ungrouped(&self) {
        // Mocked
    }

    pub fn on_zen_tab_removed_from_split(&self, _event: &str) {
        // Mocked
    }

    pub fn on_zen_split_view_tabs_split(&self, _event: &str) {
        // Mocked
    }
}

/// Clean-room port of the private `browserWindowsList` getter
/// (`ZenWindowSync.sys.mjs:165-167`, Q2095).
///
/// Original observation:
/// ```js
/// get #browserWindowsList() {
///     return Array.from(this.#browserWindows);
/// }
/// ```
/// JSDoc (`:162-164`): "@returns {Array<Window>} A list of all
/// currently opened browser windows." The source field
/// `#browserWindows` (`:148-160`) is an object with a custom
/// `[Symbol.iterator]` generator over
/// `lazy.BrowserWindowTracker.orderedWindows`, yielding only windows
/// with `lazy.SessionStore.getWindowId(window)`, `!window.closed` and
/// `!window.gZenWorkspaces?.privateWindowOrDisabled` — those
/// dependencies are not ported, so the host supplies the iterable;
/// the `Array.from` materialization ports as the generic copy into a
/// `Vec`. Measured consumers (3 occurrence lines including the
/// definition): `:245` (`!!this.#browserWindowsList.length` in the
/// new-window sync guard) and `:1147`
/// (`.find(win => win !== aWindow)` in
/// `#moveAllActiveTabsToOtherWindowsForClose`). The JS class-private
/// marker is a visibility detail of the original class (host-side);
/// the carrier exposes the module-level function. No DOM, no FFI, no
/// unsafe, no panic. Queue note: canonical name `browserWindowsList`
/// covers 1 original position (Q2095).
#[must_use]
pub fn browser_windows_list<T>(source: impl IntoIterator<Item = T>) -> Vec<T> {
    source.into_iter().collect()
}

/// Clean-room port of the `removeSyncHandler` method
/// (`ZenWindowSync.sys.mjs:464-466`, Q2109).
///
/// Original observation:
/// ```js
/// removeSyncHandler(aHandler) {
///     this.#syncHandlers.delete(aHandler);
/// }
/// ```
/// JSDoc (`:459-463`): "Removes a sync handler for a specific event
/// type. @param {Function} aHandler - The sync handler function to
/// remove." The `#syncHandlers` field is a `new Set()` (`:114`,
/// host-side, not ported); its `delete` operation is injected as a
/// one-argument seam. The original discards `Set.delete`'s boolean
/// return value, so the seam and the unit are unit-typed (recorded,
/// not fabricated). The sibling `addSyncHandler` (`:452-457`) guards
/// with `!aHandler || this.#syncHandlers.has(aHandler)` — not ported,
/// and this method carries no guard of its own (recorded). Measured
/// consumers (3 occurrence lines including the definition):
/// `ZenLiveFoldersManager.sys.mjs:77`
/// (`removeSyncHandler(this.#boundHandleEvent)`) and
/// `src/zen/tests/window_sync/head.js:34`. The handler is taken by
/// reference — the caller keeps ownership, mirroring the JS reference
/// semantics. No DOM, no FFI, no unsafe, no panic. Queue note:
/// canonical name `removeSyncHandler` covers 1 original position
/// (Q2109).
pub fn remove_sync_handler<T: ?Sized>(a_handler: &T, delete: impl FnOnce(&T)) {
    delete(a_handler)
}

/// Clean-room port of the `on_TabAddedToEssentials` method
/// (`ZenWindowSync.sys.mjs:1571-1573`, Q2151).
///
/// Original observation:
/// ```js
/// on_TabAddedToEssentials(aEvent) {
///     return this.on_TabMove(aEvent);
/// }
/// ```
/// No JSDoc. The method is a pure one-line delegation: the event is
/// passed as-is to `on_TabMove` (`:1532-1535`, Q2148, not ported) and
/// its return value is handed back to the caller — the observer
/// dispatch machinery chains onto it (`:1548`/`:1564`:
/// `return this.on_TabMove(aEvent).then(...)`). Registration: the
/// EVENTS sync-event array lists "TabAddedToEssentials" (`:61`).
/// Family: the twin `on_TabRemovedFromEssentials` (`:1575-1577`,
/// Q2152) and the sibling `on_TabGroupMoved` (`:1739-1741`, observed
/// only) share the same one-line delegation shape. The delegation
/// target is injected as a generic seam (event by value, result
/// forwarded — the promise machinery stays host-side, not
/// fabricated). The class-member form is a visibility detail of the
/// original class; the carrier exposes the module-level function
/// (B055 precedent). No DOM, no FFI, no unsafe, no panic. Queue
/// note: canonical name `on_TabAddedToEssentials` covers 1 original
/// position (Q2151).
#[must_use]
pub fn on_tab_added_to_essentials<T, R>(a_event: T, on_tab_move: impl FnOnce(T) -> R) -> R {
    on_tab_move(a_event)
}

/// Clean-room port of the `on_TabRemovedFromEssentials` method
/// (`ZenWindowSync.sys.mjs:1575-1577`, Q2152).
///
/// Original observation:
/// ```js
/// on_TabRemovedFromEssentials(aEvent) {
///     return this.on_TabMove(aEvent);
/// }
/// ```
/// No JSDoc. Byte-identical one-line delegation to `on_TabMove`
/// (`:1532-1535`, Q2148, not ported), mirroring the twin
/// `on_TabAddedToEssentials` (`:1571-1573`, Q2151). Registration:
/// the EVENTS sync-event array lists "TabRemovedFromEssentials"
/// (`:62`). The sibling `on_TabGroupMoved` (`:1739-1741`, observed
/// only) shares the same one-line delegation shape. The delegation
/// target is injected as a generic seam (event by value, result
/// forwarded — the promise machinery stays host-side, not
/// fabricated). The class-member form is a visibility detail of the
/// original class; the carrier exposes the module-level function
/// (B055 precedent). No DOM, no FFI, no unsafe, no panic. Queue
/// note: canonical name `on_TabRemovedFromEssentials` covers 1
/// original position (Q2152).
#[must_use]
pub fn on_tab_removed_from_essentials<T, R>(a_event: T, on_tab_move: impl FnOnce(T) -> R) -> R {
    on_tab_move(a_event)
}
