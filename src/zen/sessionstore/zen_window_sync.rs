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

/// Clean-room port of the private `browserWindowsList` getter (`ZenWindowSync.sys.mjs:165-167`, Q2095)
/// details: archive/FUNCTIONS_modules_B056.md.
#[must_use]
pub fn browser_windows_list<T>(source: impl IntoIterator<Item = T>) -> Vec<T> {
    source.into_iter().collect()
}

/// Clean-room port of the `removeSyncHandler` method (`ZenWindowSync.sys.mjs:464-466`, Q2109)
/// details: archive/FUNCTIONS_modules_B056.md.
pub fn remove_sync_handler<T: ?Sized>(a_handler: &T, delete: impl FnOnce(&T)) {
    delete(a_handler)
}

/// Clean-room port of the `on_TabAddedToEssentials` method (`ZenWindowSync.sys.mjs:1571-1573`, Q2151)
/// details: archive/FUNCTIONS_modules_B057.md.
#[must_use]
pub fn on_tab_added_to_essentials<T, R>(a_event: T, on_tab_move: impl FnOnce(T) -> R) -> R {
    on_tab_move(a_event)
}

/// Clean-room port of the `on_TabRemovedFromEssentials` method (`ZenWindowSync.sys.mjs:1575-1577`, Q2152)
/// details: archive/FUNCTIONS_modules_B057.md.
#[must_use]
pub fn on_tab_removed_from_essentials<T, R>(a_event: T, on_tab_move: impl FnOnce(T) -> R) -> R {
    on_tab_move(a_event)
}
