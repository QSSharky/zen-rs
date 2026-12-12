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
