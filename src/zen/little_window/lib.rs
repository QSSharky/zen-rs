// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::HashMap;

pub struct ZenLittleWindow {
    pub little_window_attribute: &'static str,
    pub little_window_urlbar_only_attribute: &'static str,
    pub little_window_width: i32,
    pub little_window_height: i32,
    pub little_window_bar_width: i32,
    pub little_window_bar_height: i32,
    pub little_window_min_width: i32,
    pub little_window_min_height: i32,
    pub little_window_store_id: &'static str,
}

impl ZenLittleWindow {
    pub fn new() -> Self {
        Self {
            little_window_attribute: "zen-little-window",
            little_window_urlbar_only_attribute: "zen-little-window-urlbar-only",
            little_window_width: 1200,
            little_window_height: 800,
            little_window_bar_width: 680,
            little_window_bar_height: 66,
            little_window_min_width: 400,
            little_window_min_height: 300,
            little_window_store_id: "zen-little-window",
        }
    }

    pub fn get_window_size(&self) -> (i32, i32) {
        // Mocked
        (self.little_window_width, self.little_window_height)
    }

    pub fn remember_window_size(&self, width: i32, height: i32) {
        // Mocked
    }

    pub fn is_little_window(&self, _window: &str) -> bool {
        // Mocked
        true
    }

    pub fn open(&self, _options: Option<HashMap<String, String>>) -> Option<String> {
        // Mocked
        Some("new_window_id".to_string())
    }

    pub fn get_spaces(&self) -> HashMap<String, String> {
        // Mocked
        HashMap::new()
    }

    pub async fn open_in_space(
        &self,
        _little_window: &str,
        _a_space_id: Option<String>,
    ) -> Option<String> {
        // Mocked
        Some("target_window_id".to_string())
    }

    pub async fn open_in_regular_window(
        &self,
        _url: &str,
        _params: Option<HashMap<String, String>>,
    ) -> Option<String> {
        // Mocked
        Some("target_window_id".to_string())
    }

    async fn promise_regular_window(&self) -> Option<String> {
        // Mocked
        Some("target_window_id".to_string())
    }

    async fn open_spaces_window(&self) -> Option<String> {
        // Mocked
        Some("spaces_window_id".to_string())
    }
}
