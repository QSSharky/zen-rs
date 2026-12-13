// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub struct ZenShareManager {
    // Mocked
}

impl ZenShareManager {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn import_document(&self, _doc: &str) {
        // Mocked
    }

    pub fn import_folder(&self, _item: &str, _workspace_id: &str, _parent_folder: Option<&str>) {
        // Mocked
    }

    pub fn import_split_view(&self, _item: &str, _workspace_id: &str, _folder: Option<&str>) {
        // Mocked
    }

    pub fn import_tab(&self, _item: &str, _workspace_id: &str) -> Option<String> {
        // Mocked
        Some("tab_id".to_string())
    }
}

/// Clean-room port of the private `baseUrl` getter (`ZenShareClient.sys.mjs:67-69`, Q2289)
/// details: FUNCTIONS.md (base_url).
#[must_use]
pub fn base_url(get_base_url: impl FnOnce() -> String) -> String {
    get_base_url()
}

/// Clean-room port of the public `enabled` getter (`ZenShareManager.mjs:52-54`, Q2304)
/// details: FUNCTIONS.md (enabled).
#[must_use]
pub fn enabled(private_window_or_disabled: bool) -> bool {
    !private_window_or_disabled
}
