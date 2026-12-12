// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod zen_session_manager;
pub mod zen_window_sync;

pub use zen_session_manager::{
    backup_folder_path, data, data_without_cloning, debounce_regeneration, set_data,
    sidebar_without_cloning, store_file_path, SidebarDataTypeError, SidebarDataValue,
    ZenSessionManager, ZenSidebarObject, ZenSidebarState,
};
pub use zen_window_sync::{
    browser_windows_list, on_tab_added_to_essentials, on_tab_removed_from_essentials,
    remove_sync_handler, ZenWindowSync,
};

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
