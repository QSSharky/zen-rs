// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub struct ZenWindowDrag {
    pub drag_region_height_percentage: f64,
}

impl Default for ZenWindowDrag {
    fn default() -> Self {
        Self {
            drag_region_height_percentage: 10.0,
        }
    }
}

pub struct ZenWindowDragUtils {
    pub is_drag_image_essential: bool,
}

impl ZenWindowDragUtils {
    pub fn new() -> Self {
        Self {
            is_drag_image_essential: false,
        }
    }

    pub fn is_dragging(&self) -> bool {
        // Mocked
        false
    }

    pub fn get_drag_offset(&self) -> (i32, i32) {
        // Mocked
        (0, 0)
    }

    pub fn make_drag_image_non_essential(&mut self, _event: &str) {
        self.is_drag_image_essential = false;
    }

    pub fn essential_tile_rect(&self, _event: &str, _tab: &str) -> (i32, i32) {
        (100, 100)
    }
}
