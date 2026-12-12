// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::HashSet;

pub struct ZenWindowDragChild {
    pub tracking: bool,
    pub dragging: bool,
    pub start_screen_x: i32,
    pub start_screen_y: i32,
    pub drag_threshold_px: i32,
    pub drag_region_height_percentage: f64,
}

impl ZenWindowDragChild {
    pub fn new(drag_region_height_percentage: f64) -> Self {
        Self {
            tracking: false,
            dragging: false,
            start_screen_x: 0,
            start_screen_y: 0,
            drag_threshold_px: 0,
            drag_region_height_percentage,
        }
    }

    pub fn handle_event(&mut self, event_type: &str, event_data: &serde_json::Value) {
        match event_type {
            "mousedown" => self.on_mouse_down(event_data),
            "mousemove" => self.on_mouse_move(event_data),
            "mouseup" => self.on_mouse_up(event_data),
            "dragstart" | "unload" => self.reset(),
            _ => {}
        }
    }

    pub fn drag_region_height(&self, inner_height: i32) -> i32 {
        let percentage = self.drag_region_height_percentage / 100.0;
        (inner_height as f64 * percentage) as i32
    }

    pub fn on_mouse_down(&mut self, event_data: &serde_json::Value) {
        if self.tracking || self.dragging {
            self.reset();
        }

        let button = event_data["button"].as_i64().unwrap_or(0);
        let buttons = event_data["buttons"].as_i64().unwrap_or(0);
        let detail = event_data["detail"].as_i64().unwrap_or(0);
        let ctrl_key = event_data["ctrlKey"].as_bool().unwrap_or(false);
        let alt_key = event_data["altKey"].as_bool().unwrap_or(false);
        let shift_key = event_data["shiftKey"].as_bool().unwrap_or(false);
        let meta_key = event_data["metaKey"].as_bool().unwrap_or(false);
        let default_prevented = event_data["defaultPrevented"].as_bool().unwrap_or(false);

        if button != 0
            || buttons != 1
            || detail != 1
            || default_prevented
            || ctrl_key
            || alt_key
            || shift_key
            || meta_key
        {
            return;
        }

        let client_y = event_data["clientY"].as_i64().unwrap_or(0) as i32;
        let drag_height = self.drag_region_height(1000); // Placeholder for inner_height

        if client_y > drag_height {
            return;
        }

        // Simplified check for draggable content
        let over_content = false;

        if over_content {
            return;
        }

        let screen_x = event_data["screenX"].as_i64().unwrap_or(0) as i32;
        let screen_y = event_data["screenY"].as_i64().unwrap_or(0) as i32;

        self.start_screen_x = screen_x;
        self.start_screen_y = screen_y;
        self.drag_threshold_px = 0;
        self.tracking = true;

        // In a real implementation, we'd query IsSnapped and set threshold
        self.drag_threshold_px = 4;
    }

    pub fn on_mouse_move(&mut self, event_data: &serde_json::Value) {
        if !self.tracking {
            return;
        }

        let buttons = event_data["buttons"].as_i64().unwrap_or(0);
        if buttons != 1 {
            self.reset();
            return;
        }

        if self.dragging {
            // Prevent selection
            return;
        }

        if self.drag_threshold_px == 0 {
            return;
        }

        let screen_x = event_data["screenX"].as_i64().unwrap_or(0) as i32;
        let screen_y = event_data["screenY"].as_i64().unwrap_or(0) as i32;

        let threshold = self.drag_threshold_px as f64;
        let dist = ((screen_x - self.start_screen_x) as f64)
            .hypot((screen_y - self.start_screen_y) as f64);

        if dist < threshold {
            return;
        }

        self.dragging = true;
        // Send ZenWindowDrag:StartDrag
        // event.preventDefault()
    }

    pub fn on_mouse_up(&mut self, event_data: &serde_json::Value) {
        let button = event_data["button"].as_i64().unwrap_or(0);
        if !self.tracking || button != 0 {
            return;
        }

        if self.dragging {
            // event.preventDefault()
            // event.preventClickEvent()
        }

        self.reset();
    }

    pub fn reset(&mut self) {
        self.tracking = false;
        self.dragging = false;
    }
}
