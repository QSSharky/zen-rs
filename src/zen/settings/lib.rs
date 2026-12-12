// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub struct ZenSettings {
    pub window_url: String,
    pub window_type: String,
}

impl ZenSettings {
    pub fn new() -> Self {
        Self {
            window_url: "chrome://browser/content/zen-components/windows/zen-settings-window.xhtml"
                .to_string(),
            window_type: "Zen:Settings".to_string(),
        }
    }

    pub fn open(&self, pane: Option<String>) -> String {
        // Mocked
        "window_id".to_string()
    }

    pub async fn search_firefox_settings(&self, _query: &str) {
        // Mocked
    }
}

pub struct ZenSettingsWindow {
    pub sections: std::collections::HashMap<String, Box<dyn ZenSettingsSection>>,
    pub filter: ZenSettingsFilter,
}

impl ZenSettingsWindow {
    pub fn new() -> Self {
        // Mocked
        Self {
            sections: std::collections::HashMap::new(),
            filter: ZenSettingsFilter::new(),
        }
    }

    pub fn show_pane(&self, _pane: &str) {
        // Mocked
    }

    pub fn destroy(&self) {
        // Mocked
    }
}

pub trait ZenSettingsSection {
    fn on_pane_shown(&self, _pane: &str) {}
    fn actions(&self) -> std::collections::HashMap<String, fn()>;
}

pub struct ZenSettingsFilter;

impl ZenSettingsFilter {
    pub fn new() -> Self {
        Self {}
    }

    pub fn clear(&self) {}
    pub fn focus(&self) {}
}
