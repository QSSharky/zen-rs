// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
#[derive(Clone, Debug, PartialEq)]
pub struct Icon {
    pub tag_name: String,
    pub width: i32,
}

pub struct nsZenWorkspace {
    pub markup: String,
    pub applied_palette: Option<String>,
    pub scroll_to_tab_button_element: Option<usize>,
    pub workspace_icons: Vec<Icon>,
    pub _has_initialized_tabs_strip: bool,
}

impl nsZenWorkspace {
    pub fn new() -> Self {
        Self {
            markup: String::new(),
            applied_palette: None,
            scroll_to_tab_button_element: None,
            workspace_icons: Vec::new(),
            _has_initialized_tabs_strip: true,
        }
    }

    pub fn get_default_container(&self) -> usize {
        // Placeholder for logic
        0
    }

    pub fn on_window_resize(&self, _event: Option<&str>) {
        if let Some(event) = _event {
            if event == "window" {
                println!("Window resize event received");
            }
        }
        println!("Updating tabs toolbar and checking workspace icons overflow...");

        // Mocking the parent element and its children
        let mut parent_icons = self.workspace_icons.clone();

        // Mocking gZenPinnedTabManager.expandedSidebarMode
        let expanded_sidebar_mode = false; // Mocked

        if !expanded_sidebar_mode {
            for icon in &mut parent_icons {
                if icon.tag_name == "toolbarbutton" {
                    icon.width = 0; // Reset to default size when in expanded mode
                }
            }
            println!("Removing icons-overflow attribute");
            return;
        }

        let max_button_size = 34; // `"macosx"=="macosx"` always true; mocked logic simplified. No `clippy::eq_op`.
        let min_button_size = max_button_size / 2;
        let separation = 3;

        // Calculate the total width needed for all icons
        let total_width: i32 = parent_icons
            .iter()
            .map(|icon| {
                if icon.tag_name == "toolbarbutton" {
                    min_button_size + separation
                } else {
                    0
                }
            })
            .sum();

        // Check if the total width exceeds the parent's width.
        let parent_width = 1000; // Mocked from window.windowUtils.getBoundsWithoutFlushing

        if total_width > parent_width {
            println!("Setting icons-overflow to true");
        } else {
            println!("Removing icons-overflow attribute");
        }

        // Set the width of each icon to the maximum size they can fit on
        let width_per_button = ((parent_width - separation * (parent_icons.len() as i32 - 1))
            as f32
            / parent_icons.len() as f32)
            .max(min_button_size as f32) as i32;

        for icon in &mut parent_icons {
            if icon.tag_name == "toolbarbutton" {
                icon.width = std::cmp::min(width_per_button, max_button_size) as i32;
            }
        }
    }

    pub fn fix_tab_insert_location(&self, _tab: &str) {
        println!("Fixing tab insert location...");
        // Mocking tab attributes
        let has_essential = true;
        let is_pinned = false;

        if has_essential {
            println!("Inserting tab at end of essentials section");
        } else if is_pinned {
            println!("Inserting tab at end of pinned tabs container");
        }
    }

    pub fn update_overflowing_tabs(&self) {
        if !self._has_initialized_tabs_strip {
            return;
        }
        println!("Updating overflowing tabs status...");
        let current_workspace_strip_overflows = true; // Mocked

        if current_workspace_strip_overflows {
            println!("Setting overflow attribute on tab container");
        } else {
            println!("Removing overflow attribute from tab container");
        }
    }

    pub fn handle_tab_close_window(&self) {
        println!("Handling tab close window...");
        let close_window_with_empty = true; // Mocked
        if close_window_with_empty {
            println!("Executing cmd_closeWindow");
        }
    }

    pub fn get_essentials_section(&self, _container: usize) -> Option<usize> {
        // To be implemented
        Some(100)
    }

    pub fn pinned_tabs_container(&self) -> Option<usize> {
        // To be implemented
        Some(200)
    }
}
