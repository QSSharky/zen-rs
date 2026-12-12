// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use crate::zen::window_drag::ZenWindowDrag;

pub struct ZenWindowDragParent {
    pub drag_region_height_percentage: f64,
}

impl ZenWindowDragParent {
    pub fn new(drag_region_height_percentage: f64) -> Self {
        Self {
            drag_region_height_percentage,
        }
    }

    pub fn receive_message(&self, message: &str, win_state: i32) -> Option<String> {
        match message {
            "ZenWindowDrag:StartDrag" => {
                if win_state == 1 {
                    // STATE_FULLSCREEN
                    return None;
                }
                Some("beginNativeWindowMove".to_string())
            }
            "ZenWindowDrag:IsSnapped" => {
                // This would be checked via the window's attributes
                Some("true".to_string())
            }
            _ => None,
        }
    }

    pub fn is_snapped(&self, win_state: i32, is_tiled: bool) -> bool {
        win_state == 1 || is_tiled
    }
}
