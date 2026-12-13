// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use crate::zen::library::ZenLibrary;
use crate::zen::library::ZenLibrarySection;
use std::collections::HashMap;

pub struct ZenLibraryDragAndDrop {
    pub section: Box<dyn ZenLibrarySection>,
    pub target: Option<DropTarget>,
    pub highlighted_label: Option<String>,
    pub drag_image_space: Option<String>,
}

pub struct DropTarget {
    pub element: String,
    pub drop_before: bool,
    pub into_folder: bool,
}

impl ZenLibraryDragAndDrop {
    pub fn new(section: Box<dyn ZenLibrarySection>) -> Self {
        Self {
            section,
            target: None,
            highlighted_label: None,
            drag_image_space: None,
        }
    }

    pub fn target_for_drop(&self, element: &str) -> String {
        // Mocked
        element.to_string()
    }

    pub fn dragged_item(&self, _event: &str) -> Option<String> {
        // Mocked
        None
    }

    pub fn is_split_view_label(&self, _item: &str) -> bool {
        false
    }

    pub fn moving_elements(&self, _item: &str) -> Vec<String> {
        vec![]
    }

    pub fn start_tab_drag(&mut self, _event: &str, _copy: &str) {
        // Mocked
    }

    pub fn style_drag_image(&self, _strip: &str, _uuid: Option<String>) {
        // Mocked
    }

    pub fn handle_dragover(&mut self, _event: &str) {
        // Mocked
    }

    pub fn update_drag_image_space(&mut self, _event: &str) {
        // Mocked
    }

    pub fn handle_dragleave(&mut self, _event: &str) {
        // Mocked
    }

    pub fn handle_drop(&mut self, _event: &str) {
        // Mocked
    }

    pub fn clear_drag_over_visuals(&mut self, _options: Option<&str>) {
        // Mocked
    }

    pub fn pinned_at(&self, _event: &str) -> bool {
        false
    }

    pub fn land(&self, _tab: &str, _place_before: Option<String>) {
        // Mocked
    }

    pub fn update_drop_target(&mut self, _event: &str, _item: &str) {
        // Mocked
    }

    pub fn _handle_drop_create_split(&self, _event: &str, _options: &str) -> bool {
        false
    }

    pub fn _handle_tab_drag_over_to_split(&self, _event: &str) {
        // Mocked
    }

    pub fn _place_drop_indicator(&self, _strip: &str, _offset: f32) {
        // Mocked
    }
}

/// Clean-room port: Landing support (`get landingSupported()`, `src/zen/library/ZenLibraryDragAndDrop.mjs:206-208`, Q1081)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn landing_supported(platform: &str, reduce_motion: bool) -> bool {
    platform == "macosx" && !reduce_motion
}
