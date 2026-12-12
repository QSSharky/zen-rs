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

/// Landing support (`get #landingSupported()`,
/// `src/zen/library/ZenLibraryDragAndDrop.mjs:206-208`, Q1081).
///
/// Observed body: `return AppConstants.platform === "macosx" &&
/// !gReduceMotion;` — a private `#`-getter (queue position per the audit;
/// the family's `#`-line blanking quirk is recorded, FINDINGS B021 notes).
/// Both operands are window globals injected as carriers: `AppConstants
/// .platform` (global list `zen.globals.mjs:60`; the compared value is
/// `"macosx"` — exact `===` string equality; other observed domain values
/// include `"win"` (`ZenKeyboardShortcuts.sys.mjs:178`); the domain beyond
/// the compared values is unobserved at this position — recorded) and
/// `gReduceMotion` (global list `zen.globals.mjs:301`; its definition site
/// is browser chrome, unobserved within the audited `src/`; every observed
/// use in `src/` is a boolean read — `if (gReduceMotion)` /
/// `!gReduceMotion`, e.g. `ZenSpaceCreation.mjs:122`). The `&&`
/// short-circuits: a non-`"macosx"` platform never reaches the motion
/// operand (the carrier model draws no observable difference — recorded).
/// Observed consumer: `#land` (`:215-218` — the early-return guard before
/// the landing copy). No DOM, no FFI, no panic.
#[must_use]
pub fn landing_supported(platform: &str, reduce_motion: bool) -> bool {
    platform == "macosx" && !reduce_motion
}
