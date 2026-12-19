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

// --- B358: the window_drag actors PAIR (Q3202+Q3210 —
//     ZenWindowDragChild.sys.mjs; the real ports added to the
//     established actor file — the B178 precedent: the scaffolding
//     struct + its mock methods stay UNTOUCHED; the queue row
//     Q3205 onMouseUp lives in that stub territory — not this
//     batch's).

/// Carrier for one `screenPoint` answer: the two rounded screen
/// coordinates (the JS `{ screenX, screenY }` object — both
/// integers: `Math.round` yields integers; the i64 carrier hides
/// the JS signed zero — QUESTIONS.md record).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenPoint {
    pub screen_x: i64,
    pub screen_y: i64,
}

/// Clean-room port: the dpr-scaled screen point (`#screenPoint`,
/// `src/zen/window-drag/actors/ZenWindowDragChild.sys.mjs:92-98`,
/// Q3202 — size 7): `devicePixelRatio` (the HOST-extracted f64 —
/// `contentWindow.devicePixelRatio`) scales the raw event
/// coordinates (host-extracted `event.screenX/screenY`), and each
/// axis rounds with the JS `Math.round` semantics (:95-96).
/// QUIRK (pinned by probe b358_probe.js P3, not fixed): JS
/// `Math.round` is `floor(x + 0.5)` for finite x — NOT the Rust
/// `f64::round` half-away-from-zero (the two DIVERGE at -0.5:
/// JS answers -0, Rust `.round()` would answer -1); the port
/// mirrors JS with `(x + 0.5).floor()`, and the i64 carrier hides
/// the signed zero (JSON.stringify(-0) is "0"). The saturation
/// edge (values beyond the i64 domain) is an unrealistic
/// screen-coordinate domain — recorded. The `#`-private convention
/// is DROPPED (B171). Probe b358_probe.js 23/23 (pins P1-P10).
#[must_use]
pub fn screen_point(device_pixel_ratio: f64, screen_x: f64, screen_y: f64) -> ScreenPoint {
    // JS :93 — const dpr = this.contentWindow.devicePixelRatio;
    // (the HOST seam — the port never reads the window).
    // JS :95 — screenX: Math.round(event.screenX * dpr) — the JS
    // floor(x + 0.5) leg (probe P2/P3/P4).
    let screen_x = (screen_x * device_pixel_ratio + 0.5).floor() as i64;
    // JS :96 — screenY: Math.round(event.screenY * dpr).
    let screen_y = (screen_y * device_pixel_ratio + 0.5).floor() as i64;
    ScreenPoint { screen_x, screen_y }
}

/// Clean-room port: the selectable-text predicate (`#isSelectableText`,
/// `src/zen/window-drag/actors/ZenWindowDragChild.sys.mjs:264-270`,
/// Q3210 — size 7): the `!parent` leg (:265-267) answers true with
/// the seam NEVER running (the JS short-circuit `!parent || ...`);
/// with a parent, `getComputedStyle(parent).userSelect !== "none"`
/// (:268) — the STRICT string comparison against the VERBATIM
/// lowercase "none". The parent rides as an OPAQUE presence handle
/// (`Option<u64>` — the port reads no members of it; the
/// DownloadStringArgs precedent — and `Some(0)` is a REAL handle:
/// the JS node is always truthy, the port never confuses it with
/// None — probe I10); the `getComputedStyle` hop rides the HOST
/// closure (called ONLY on the Some path — probe I1/I8). The
/// `#`-private convention is DROPPED (B171). Probe b358_probe.js
/// 23/23 (pins I1-I10).
#[must_use]
pub fn is_selectable_text(
    parent: Option<u64>,
    get_user_select: impl FnOnce(u64) -> String,
) -> bool {
    match parent {
        // JS :266-267 — !parent || ... — the short-circuit leg:
        // the seam NEVER runs (probe I1).
        None => true,
        // JS :268 — getComputedStyle(parent).userSelect !== "none"
        // — the STRICT comparison, the VERBATIM lowercase id
        // (probe I3/I5/I9); the handle rides to the seam (probe
        // I6/I10).
        Some(handle) => get_user_select(handle) != "none",
    }
}
