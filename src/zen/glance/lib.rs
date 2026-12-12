// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub struct ZenGlanceManager {
    glances: std::collections::HashMap<String, GlanceInfo>,
}

pub struct GlanceInfo {
    pub parent_tab: Tab,
}

impl ZenGlanceManager {
    pub fn new() -> Self {
        Self {
            glances: std::collections::HashMap::new(),
        }
    }

    pub fn get_tab_or_glance_parent<'a>(&'a self, tab: &'a Tab) -> &'a Tab {
        if tab.has_attribute("glance-id") {
            if let Some(info) = self.glances.get(&tab.get_attribute("glance-id")) {
                if !info.parent_tab.label.is_empty() {
                    return &info.parent_tab;
                }
            }
        }
        tab
    }

    pub fn get_tab_or_glance_child<'a>(&self, tab: &'a Tab) -> &'a Tab {
        if let Some(ref glance_tab) = tab.glance_tab {
            return glance_tab.as_ref();
        }
        tab
    }

    pub fn should_show_deck_selected(&self, current_panel: &str, old_panel: &str) -> bool {
        // Mocked
        false
    }

    pub fn on_search_select_command(&self, _where: &str) {
        // Mocked
    }

    pub fn open_glance(&self, _options: &str, _current_tab: &str, _parent_tab: &str) {
        // Mocked
    }
}

pub struct Tab {
    pub label: String,
    pub owner: Option<String>,
    pub glance_tab: Option<Box<Tab>>,
    pub parent_tab: Option<String>,
}

impl Tab {
    pub fn has_attribute(&self, attr: &str) -> bool {
        // Mocked
        false
    }

    pub fn get_attribute(&self, attr: &str) -> String {
        // Mocked
        "".to_string()
    }
}
