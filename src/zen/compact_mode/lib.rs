// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
#[derive(Debug)]
pub struct ZenCompactMode {
    pub sidebar: Option<String>,
    pub hoverable_elements: Vec<HoverableElement>,
    pub outside_tracked_element: Option<String>,
    pub ignore_next_hover: bool,
    pub next_time_will_be_active: bool,
    pub can_show_background_tab_toast: bool,
    pub preference: bool,
}

#[derive(Debug)]
pub struct HoverableElement {
    pub element: String,
    pub id: String,
}

impl ZenCompactMode {
    pub fn new() -> Self {
        Self {
            sidebar: None,
            hoverable_elements: Vec::new(),
            outside_tracked_element: None,
            ignore_next_hover: false,
            next_time_will_be_active: false,
            can_show_background_tab_toast: true,
            preference: true,
        }
    }

    pub fn add_context_menu(&self) {
        // Mocked
    }

    pub fn position_in_bounds(
        &self,
        _axis: &str,
        _element: &str,
        _x: i32,
        _y: i32,
        _error: i32,
    ) -> bool {
        // Mocked
        true
    }

    pub fn track_mouse_outside_window(&mut self, _screen_edge: &str, _target: &str) -> bool {
        // Mocked
        true
    }

    pub fn stop_tracking_mouse_outside_window(&mut self) {
        // Mocked
    }

    pub fn collapse_tracked_element(&mut self) {
        // Mocked
    }

    pub fn on_outside_mouse_tracker_exit(&mut self, subject: &str) {
        if subject == "window" {
            self.collapse_tracked_element();
        }
    }

    pub fn clear_all_hover_states(&mut self) {
        self.stop_tracking_mouse_outside_window();
        // Clear hover attributes from all hoverable elements
        for _entry in &self.hoverable_elements {
            // Mocked
        }
    }

    pub fn is_sidebar_potentially_open(&self) -> bool {
        if self.ignore_next_hover {
            // Mocked
        }
        false
    }

    pub fn on_tab_open(&mut self, _tab: &str, _in_background: bool, _before_route_result: &str) {
        // Mocked
    }

    pub fn set_element_expand_attribute(&self, _target: &str, _value: bool) {
        // Mocked
    }

    pub fn clear_flash_timeout(&self, _id: &str) {
        // Mocked
    }
}
