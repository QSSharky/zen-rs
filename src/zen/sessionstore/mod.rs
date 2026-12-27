// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod zen_session_manager;
pub mod zen_window_sync;
pub mod zen_window_sync_handlers;

// B328: four restore-chain names flat re-exported (unique repo-wide);
// `log` (Q2059, zen_session_manager) is NOT flat — the same zen:: glob
// collision as Q2099 below (canonical
// `zen::sessionstore::zen_session_manager::log`).
// B264: three session-manager names flat re-exported (unique repo-wide
// — the on_new_empty_session MOCK stub superseded by the real port,
// the B328 precedent).
pub use zen_session_manager::{
    backup_folder_path, collect_tabs_data, collect_used_tabs_from_windows, collect_window_data,
    data, data_without_cloning, debounce_regeneration, filter_unpinned_tabs,
    get_backup_recovery_order, is_better_tab_data, is_blank_tab_data, is_window_saveable,
    on_new_empty_session, on_restoring_closed_window, set_data, should_collect_tab,
    should_restore_from_crash, should_restore_only_pinned, sidebar_without_cloning,
    store_file_path, BackupFolderReadError, CollectedSidebarData, CollectedTabParts,
    EmptySessionRestorePayload, SidebarDataParts, SidebarDataTypeError, SidebarDataValue,
    StateWindowParts, TabDataParts, WindowDataParts, WindowGroupParts, WindowSaveableProbe,
    WindowTabParts, ZenSessionManager, ZenSidebarObject, ZenSidebarState,
};
// B233: set_pinned_tab_state (Q2136) + maybe_edit_all_tabs_entry_image
// (Q2142) — the «pinned-state pair» (writer/reader of
// _zenPinnedInitialState); both unique repo-wide as ITEMS (the
// maybe_edit_all_tabs_entry_image LEG parameter in the handlers file
// is local, NOT a module-level item — the flat re-export is safe;
// verified pre-port).
pub use zen_window_sync::{
    add_sync_handler, browser_windows_list, enqueue_swap, first_synced_window,
    get_active_tab_from_other_windows, get_item_from_window, get_tab_entries_from_cache,
    handle_next_event_internal, maybe_edit_all_tabs_entry_image, maybe_flush_tab_state,
    maybe_sync_attribute_change, new_tab_sync_id, on_tab_added_to_essentials,
    on_tab_removed_from_essentials, propagate_workspaces_to_all_windows, remove_sync_handler,
    run_on_all_windows, run_on_all_windows_async, set_pinned_initial_state, set_pinned_tab_state,
    set_pinned_url, sync_item_for_all_windows, sync_tab_subtitle, with_tab_swap_in_flight,
    FlushTabStateOutcome, PinnedEntry, PinnedInitialState, TabEntriesFromCache, ZenWindowSync,
};
// B196 handler family: six names flat re-exported (unique repo-wide);
// `on_tab_ungrouped` (Q2162) is NOT flat — it collides at the zen::
// glob level with the ZenFolders counterpart Q1127
// (`zen::folders::on_tab_ungrouped`, src/zen/folders/tab_event_handlers.rs
// — the B138 name-only lesson); canonical path
// `zen::sessionstore::zen_window_sync_handlers::on_tab_ungrouped`.
// B232: on_tab_hide (Q2146) + on_tab_show (Q2147) — the hide/show
// symmetry pair — unique repo-wide (flat-safe; the B196
// on_tab_ungrouped collision class does NOT apply — 0 pub fn in
// src/ verified pre-port).
pub use zen_window_sync_handlers::{
    delegate_generic_sync_event, on_tab_group_moved, on_tab_group_update, on_tab_hide, on_tab_move,
    on_tab_show, on_zen_tab_icon_changed, on_zen_tab_label_changed,
};
// NOTE — B121/B172 precedent: `init` (Q2097), `uninit` (Q2098) and
// `log` (Q2099) are NOT flat re-exported at the sessionstore level:
// the names collide at the zen:: glob level (zen/mod.rs re-exports
// every module) with the glance module's `init` (Q1204), the media
// module's `uninit` and the common module's `log` (pgo_training,
// src/zen/common/mod.rs). Canonical paths:
// `zen::sessionstore::zen_window_sync::{init, uninit, log}`.
// B328 adds the same rule for the session manager's `log` (Q2059):
// canonical `zen::sessionstore::zen_session_manager::log`.

/// `SessionStore.promiseAllWindowsRestored` clean-room no-op core (no Firefox SessionStore).
pub struct SessionStore;
impl SessionStore {
    pub async fn promise_all_windows_restored() {}
}

/// `SessionSaver.runDelayed()` clean-room no-op core.
pub struct SessionSaver;
impl SessionSaver {
    pub fn run_delayed() {}
}

impl SessionStore {
    pub fn promise_all_windows_restored_note() -> &'static str {
        "SessionStore.promiseAllWindowsRestored no-op; not full Firefox SessionStore"
    }
}
