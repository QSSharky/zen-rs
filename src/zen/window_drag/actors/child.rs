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

// ---------------------------------------------------------------------------
// B235 (2026-12-27): ZenWindowDragChild.sys.mjs tail — addGestureListeners
// (:210-215, Q3207 — s6) + removeGestureListeners (:217-225, Q3208 — s9)
// + isInteractiveElement (:272-288, Q3211 — s17) — the «window-drag
// tail trio»: the gesture SYMMETRIC pair (the B232 hide/show precedent)
// + the interactivity predicate (the Q3210 isSelectableText sibling).
// Clean-room; no original code copied. The B178 precedent: the
// scaffolding struct + its mock methods stay UNTOUCHED — the real
// ports are free functions (the B358 same-file precedent).
// ---------------------------------------------------------------------------

/// The VERBATIM `kGestureEvents` list (`ZenWindowDragChild.sys.mjs:53`)
/// — the 4 event types in source order (the loop order is observable
/// via the leg call order — probe P1.5). File-LOCAL (private — not
/// re-exported; the spaces_swipe.rs GESTURE_EVENTS is a DIFFERENT
/// list — 5 events from ZenSpacesSwipe.mjs:32-38).
const GESTURE_EVENTS: [&str; 4] = ["mousemove", "mouseup", "dragstart", "unload"];

/// Clean-room port: the gesture listener adder (`#addGestureListeners`,
/// `src/zen/window-drag/actors/ZenWindowDragChild.sys.mjs:210-215`,
/// Q3207 — size 6): reads `this.contentWindow` (:211 — the HOST seam;
/// the win handle rides as an opaque `Option<u64>` — the B358 carrier
/// precedent), then loops the VERBATIM `kGestureEvents` (:212 — the
/// :53 list) and calls `win.addEventListener(type, this,
/// kGestureListenerOptions)` (:213) per event — the leg receives
/// (win, type) ONLY: the options object `{ mozSystemGroup: true,
/// capture: true }` (:51) and the receiver (`this`) are HOST-captured
/// (probe P1.6 — the leg signature is the compile-time pin). QUIRKS
/// (recorded, NOT fixed): (1) the guard ASYMMETRY vs the sibling —
/// add carries NO `if (!win)` guard (:210-215 vs :219-221): the leg
/// runs for EVERY event even when win is None; the null-win TypeError
/// is HOST-conducted (the port has no throw path — B133); (2) Some(0)
/// is a REAL handle (the B358 I10 precedent — never confuse a falsy
/// handle value with None); (3) the `#`-private convention is DROPPED
/// (B171). Probe b235_probe.js P1.1-P1.7.
pub fn add_gesture_listeners(win: Option<u64>, mut add: impl FnMut(Option<u64>, &'static str)) {
    // JS :211 — const win = this.contentWindow; (the HOST seam —
    // the handle rides UNCHANGED on every leg call — probe P1.2).
    // JS :212-214 — for (const type of kGestureEvents) {
    //     win.addEventListener(type, this, kGestureListenerOptions); }
    // — NO guard (the asymmetry vs remove — probe P1.3).
    for event_type in GESTURE_EVENTS {
        add(win, event_type);
    }
}

/// Clean-room port: the gesture listener remover (`#removeGestureListeners`,
/// `src/zen/window-drag/actors/ZenWindowDragChild.sys.mjs:217-225`,
/// Q3208 — size 9): reads `this.contentWindow` (:218 — ONE read, no
/// per-iteration re-read — probe P2.6), the presence guard
/// `if (!win) { return; }` (:219-221 — PORT-OWNED: None mirrors
/// null/undefined; a window object is ALWAYS truthy in JS, so the
/// guard is a PRESENCE check — Some(0) is a REAL handle and passes —
/// the B358 I10 precedent, probe P2.5), then loops the same VERBATIM
/// `kGestureEvents` (:222 — the :53 list) and calls
/// `win.removeEventListener(type, this, kGestureListenerOptions)`
/// (:223) per event — the leg receives the REAL handle (`u64` — the
/// guard already excluded None) + the type. QUIRKS (recorded, NOT
/// fixed): (1) the guard ASYMMETRY vs add — the port structure
/// mirrors it (add unguarded / remove guarded — probe P2.3);
/// (2) the options + receiver are HOST-captured (as in add — :51);
/// (3) the `#`-private convention is DROPPED (B171). Probe
/// b235_probe.js P2.1-P2.7.
pub fn remove_gesture_listeners(win: Option<u64>, mut remove: impl FnMut(u64, &'static str)) {
    // JS :218 — const win = this.contentWindow;
    // JS :219-221 — if (!win) { return; } — the presence check
    // (the window object is always truthy; the port models presence
    // with Option — Some(0) passes, probe P2.5).
    let win = match win {
        Some(w) => w,
        None => return,
    };
    // JS :222-224 — for (const type of kGestureEvents) {
    //     win.removeEventListener(type, this, kGestureListenerOptions); }
    for event_type in GESTURE_EVENTS {
        remove(win, event_type);
    }
}

/// The VERBATIM `kAppContentTags` set (`ZenWindowDragChild.sys.mjs:25`)
/// — the 3 local names (case-exact — probe P3.2).
const APP_CONTENT_TAGS: [&str; 3] = ["audio", "canvas", "video"];

/// The VERBATIM `kInteractiveRoles` set (`ZenWindowDragChild.sys.mjs:27-49`)
/// — the 21 ARIA roles (source order preserved; membership is
/// case-insensitive via the toLowerCase leg — probe P3.7/P3.8).
const INTERACTIVE_ROLES: [&str; 21] = [
    "button",
    "checkbox",
    "combobox",
    "grid",
    "link",
    "listbox",
    "menu",
    "menubar",
    "menuitem",
    "option",
    "radio",
    "scrollbar",
    "searchbox",
    "slider",
    "spinbutton",
    "switch",
    "tab",
    "textbox",
    "toolbar",
    "tree",
    "treegrid",
];

/// The element view for `is_interactive_element` — the HOST state as
/// DATA (the B330 EngineFields precedent): the DOM reads the body
/// performs ride as fields; the identity comparisons
/// (`element !== this.document.body` / `documentElement` — :281-282)
/// are HOST-resolved into flags (identity is NOT modelable as data —
/// quirk recorded).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElementView<'a> {
    /// `element.localName` (:276) — the case-exact tag name.
    pub local_name: &'a str,
    /// `element.tabIndex` (:280) — the DOM i32 rides as i64 (the
    /// `>= 0` comparison is identical — the carrier note, recorded).
    pub tab_index: i64,
    /// `element === this.document.body` (:281) — HOST-resolved identity.
    pub is_body: bool,
    /// `element === this.document.documentElement` (:282) —
    /// HOST-resolved identity.
    pub is_document_element: bool,
    /// `element.getAttribute?.("role")` (:286) — the optional-call
    /// chain: None mirrors a MISSING attribute (null), an undefined
    /// getAttribute, or both; `Some("")` is the empty-attribute falsy
    /// edge (`!!role` — :287).
    pub role: Option<&'a str>,
}

/// Clean-room port: the interactivity predicate (`#isInteractiveElement`,
/// `src/zen/window-drag/actors/ZenWindowDragChild.sys.mjs:272-288`,
/// Q3211 — size 17): the 4-leg early-return chain. Leg 1 (:273-275):
/// the `lazy.zenWindowDragUtils.isInteractiveContent(element)` FFI —
/// runs FIRST (short-circuit — probe P3.1/P3.9), the element rides to
/// the leg as the view. Leg 2 (:276-278): `kAppContentTags.has(element
/// .localName)` — the VERBATIM 3-tag set (:25 — case-exact). Leg 3
/// (:279-285): `element.tabIndex >= 0 && element !== this.document
/// .body && element !== this.document.documentElement` — the numeric
/// comparison + the two identity legs (HOST-resolved flags). Leg 4
/// (:286-287): `const role = element.getAttribute?.("role"); return
/// !!role && kInteractiveRoles.has(role.toLowerCase());` — the
/// `!!role` truthiness (the EMPTY string is falsy) + the toLowerCase
/// leg + the VERBATIM 21-role set (:27-49). QUIRKS (recorded, NOT
/// fixed): (1) the identity legs are HOST-resolved flags (is_body /
/// is_document_element — identity is NOT modelable as data); (2) the
/// getAttribute?.() optional chain — None mirrors null/undefined/
/// missing; (3) the empty-string role is falsy (`!!role` — :287);
/// (4) role.toLowerCase() — the UNICODE caveat (JS vs Rust
/// toLowerCase diverge on exotic characters — the B234/B139 precedent;
/// the pinned domain is ASCII roles); (5) the tabIndex carrier i64
/// (DOM i32 — the `>= 0` comparison identical); (6) the `#`-private
/// convention is DROPPED (B171). Probe b235_probe.js P3.1-P3.10.
#[must_use]
pub fn is_interactive_element<'a>(
    element: &ElementView<'a>,
    is_interactive_content: impl FnOnce(&ElementView<'a>) -> bool,
) -> bool {
    // JS :273-275 — if (lazy.zenWindowDragUtils.isInteractiveContent
    //     (element)) { return true; } — the FFI leg FIRST (the
    // short-circuit: the leg runs ONCE, the data legs never consulted
    // on true — probe P3.1).
    if is_interactive_content(element) {
        return true;
    }
    // JS :276-278 — if (kAppContentTags.has(element.localName)) {
    //     return true; } — the VERBATIM set (:25 — case-exact —
    // probe P3.2).
    if APP_CONTENT_TAGS.contains(&element.local_name) {
        return true;
    }
    // JS :279-285 — if (element.tabIndex >= 0 && element !==
    //     this.document.body && element !== this.document.documentElement)
    //     { return true; } — the identity legs are HOST-resolved
    // flags (probe P3.4).
    if element.tab_index >= 0 && !element.is_body && !element.is_document_element {
        return true;
    }
    // JS :286-287 — const role = element.getAttribute?.("role");
    //     return !!role && kInteractiveRoles.has(role.toLowerCase());
    // — the empty string is falsy (!!role — probe P3.6); the
    // toLowerCase leg (probe P3.7); the VERBATIM 21-role set (probe
    // P3.8).
    match element.role {
        Some(role) if !role.is_empty() => INTERACTIVE_ROLES.contains(&role.to_lowercase().as_str()),
        _ => false,
    }
}
