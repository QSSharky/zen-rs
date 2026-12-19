// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Units of the compact-mode hover-geometry family
//! (`src/zen/compact-mode/ZenCompactMode.mjs`; queue Q0991 `_getCrossedEdge`,
//! Q0993 `_positionInBounds`, Q0996 `_collapseTrackedElement`,
//! Q0998 `_clearAllHoverStates`, Q0999 `isSidebarPotentiallyOpen` — B339).
//!
//! Original observation: the five members form the screen-edge/hover
//! subsystem of the compact-mode singleton — `_getCrossedEdge` (:930-943)
//! clamps a page coordinate into an element rect and names the first edge
//! within `maxDistance`; `_positionInBounds` (:945-952) tests a coordinate
//! against a rect band (STRICT inequalities); `_collapseTrackedElement`
//! (:984-993) collapses the outside-mouse-tracked element (guard on the
//! tracked member, then the expand-attribute write and the flash-timeout
//! clear); `_clearAllHoverStates` (:1000-1015) stops the tracking and
//! collapses every hoverable element that is NOT hovered and carries the
//! `zen-has-hover` attribute; `isSidebarPotentiallyOpen` (:1016-1026)
//! optionally collapses the sidebar (the `_ignoreNextHover` leg — the flag
//! is READ here and NEVER reset by this member) and ORs the three sidebar
//! attributes with SHORT-CIRCUIT evaluation.
//!
//! Q0992 `find` (:939) is the Array-prototype lambda INSIDE
//! `_getCrossedEdge` — the B079 mechanism: the lambda body is covered by
//! the `get_crossed_edge` tests; the queue row stays NOT_STARTED by design
//! (FINDINGS B079 precedent).
//!
//! Canonical-name note: `lib.rs` carries OLD MOCK scaffold methods with
//! the same names (`position_in_bounds`, `collapse_tracked_element`,
//! `clear_all_hover_states`, `is_sidebar_potentially_open`) — the audit's
//! R3 stub filter (mock marker) never selects them; the B189
//! citation-aware path selection prefers the ports below (their doc
//! comments cite the original file:line). `lib.rs` is NOT touched by B339
//! (Q0997 `_onOutsideMouseTrackerExit` is attributed to `lib.rs:65`).

use crate::zen::common::NavToolbox;
use crate::zen::spaces::overlay_math::{js_max, js_min};

use super::sidebar::ZEN_USER_SHOW_ATTR;

/// The flash-timeout id prefix `"has-hover"` of the compact-mode hover
/// members. Observed at `ZenCompactMode.mjs:970` (`_trackMouseOutsideWindow`
/// — another position, out of this batch) and :991 (`_collapseTrackedElement`)
/// and :1011 (`_clearAllHoverStates`) — the two in-family positions share
/// this port-owned constant (B338 K_-prefix precedent).
pub const K_HAS_HOVER_FLASH_PREFIX: &str = "has-hover";

/// The CSS selector literal `":hover"` passed to the host
/// `Element.matches` seam of `_clearAllHoverStates`
/// (`ZenCompactMode.mjs:1006` — VERBATIM, the colon included).
pub const K_CSS_HOVER_SELECTOR: &str = ":hover";

/// The attribute literal `"zen-has-hover"` of the hover members.
/// Observed at `ZenCompactMode.mjs:1008` (`_clearAllHoverStates`) and
/// :1023 (`isSidebarPotentiallyOpen`) — shared port-owned constant.
pub const K_ZEN_HAS_HOVER_ATTR: &str = "zen-has-hover";

/// The attribute literal `"zen-has-empty-tab"` of the sidebar query
/// (`ZenCompactMode.mjs:1025` — `isSidebarPotentiallyOpen`; the sibling
/// write sites live in `zen::spaces::manager_getters` — another module).
pub const K_ZEN_HAS_EMPTY_TAB_ATTR: &str = "zen-has-empty-tab";

/// Clean-room port: `_getCrossedEdge` (`ZenCompactMode.mjs:930-943`,
/// Q0991 — size 9). The original clamps the page coordinate into the
/// element rect (`Math.max(box.left, Math.min(posX, box.right))` — the
/// `js_min`/`js_max` pair of `overlay_math` carries the JS NaN-poisoning
/// and the ±0 tie rules; Rust `f64::min`/`f64::max` diverge on NaN), then
/// returns the FIRST edge of `["top", "bottom", "left", "right"]` whose
/// distance to the (clamped) coordinate is `<= maxDistance` — the Y
/// coordinate feeds the first two edges, the X coordinate the last two
/// (`i < 2 ? posY : posX`). No edge within the distance yields `undefined`
/// (the port's `None`). Defaults: `element = document.documentElement`
/// (host-side — the rect rides as the input, the space_element principle:
/// the tuple carries the READ fields, `width`/`height` are never read) and
/// `maxDistance = 10` (port-side default, the B338 precedent). Probe
/// b339_probe.js GX1-GX14.
#[must_use]
pub fn get_crossed_edge(
    pos_x: f64,
    pos_y: f64,
    rect: (f64, f64, f64, f64),
    max_distance: Option<f64>,
) -> Option<&'static str> {
    // JS: maxDistance = 10 (parameter default — port-side).
    let max_distance = max_distance.unwrap_or(10.0);
    // The rect 4-tuple: (left, top, right, bottom) — the edges the
    // original READS off the DOMRect.
    let (left, top, right, bottom) = rect;
    // JS: posX = Math.max(targetBox.left, Math.min(posX, targetBox.right));
    let pos_x = js_max(left, js_min(pos_x, right));
    // JS: posY = Math.max(targetBox.top, Math.min(posY, targetBox.bottom));
    let pos_y = js_max(top, js_min(pos_y, bottom));
    // JS: return ["top", "bottom", "left", "right"].find((edge, i) => {
    //     const distance = Math.abs((i < 2 ? posY : posX) - targetBox[edge]);
    //     return distance <= maxDistance;
    //   }); — the Q0992 lambda (B079) lives INSIDE this loop.
    let edges: [(&str, f64); 4] = [
        ("top", top),
        ("bottom", bottom),
        ("left", left),
        ("right", right),
    ];
    for (index, (edge, value)) in edges.iter().enumerate() {
        let coordinate = if index < 2 { pos_y } else { pos_x };
        // JS: Math.abs — f64::abs; a NaN distance compares false against
        // every bound (JS `NaN <= x` is false — the same answer).
        if (coordinate - *value).abs() <= max_distance {
            return Some(*edge);
        }
    }
    // JS: .find with no match -> undefined.
    None
}

/// Clean-room port: `_positionInBounds` (`ZenCompactMode.mjs:945-952`,
/// Q0993 — size 7). STRICT inequalities on BOTH sides of the coordinate:
/// the `y` axis tests `top - error < y && y < bottom + error`, EVERY other
/// axis value (including `"Y"`, `"z"`, `""` — only the EXACT string `"y"`
/// selects the y-branch) tests the x-band `left - error < x &&
/// x < right + error`. A NaN coordinate fails every comparison (both
/// languages agree). Defaults: `axis = "x"` and `error = 0` (port-side,
/// the B338 precedent). The rect 4-tuple is the same (left, top, right,
/// bottom) shape as `get_crossed_edge`. Probe b339_probe.js PB1-PB10.
#[must_use]
pub fn position_in_bounds(
    axis: Option<&str>,
    rect: (f64, f64, f64, f64),
    x: f64,
    y: f64,
    error: Option<f64>,
) -> bool {
    // JS: axis = "x" (parameter default — port-side).
    let axis = axis.unwrap_or("x");
    // JS: error = 0 (parameter default — port-side).
    let error = error.unwrap_or(0.0);
    let (left, top, right, bottom) = rect;
    // JS: if (axis === "y") { return bBox.top - error < y && y < bBox.bottom + error; }
    if axis == "y" {
        return top - error < y && y < bottom + error;
    }
    // JS: return bBox.left - error < x && x < bBox.right + error;
    left - error < x && x < right + error
}

/// Clean-room port: `_collapseTrackedElement` (`ZenCompactMode.mjs:984-993`,
/// Q0996 — size 9). The guard: a MISSING tracked element (the JS `!target`
/// on `this._outsideTrackedElement`) returns WITHOUT touching any seam; an
/// existing one writes the expand attribute `false` FIRST, then clears the
/// flash timeout keyed `"has-hover" + target.id` (plain string
/// concatenation — no separator). The member itself mutates NO field of
/// the singleton (both writes ride the seams) — the port is a pure plan
/// with no return (JS `undefined`). Call sites: the window `deactivate`
/// listener (:139) and `_onOutsideMouseTrackerExit` (:996 — Q0997 DONE).
/// Probe b339_probe.js CT1-CT5.
pub fn collapse_tracked_element(
    tracked: Option<(u64, String)>,
    set_element_expand_attribute: impl FnOnce(u64, bool),
    clear_flash_timeout: impl FnOnce(String),
) {
    // JS: const target = this._outsideTrackedElement;
    //     if (!target) { return; }
    let Some((handle, id)) = tracked else {
        return;
    };
    // JS: this._setElementExpandAttribute(target, false);
    set_element_expand_attribute(handle, false);
    // JS: this.clearFlashTimeout("has-hover" + target.id);
    clear_flash_timeout(format!("{}{}", K_HAS_HOVER_FLASH_PREFIX, id));
}

/// Clean-room port: `_clearAllHoverStates` (`ZenCompactMode.mjs:1000-1015`,
/// Q0998 — size 15). Leg order: the outside-mouse tracking stops FIRST
/// (the `_stopTrackingMouseOutsideWindow` seam — Q0995 is dom-side, out of
/// this batch), THEN the hoverable list is walked IN ORDER: a falsy target
/// (the house handle-0 convention for the JS `target &&` truthiness) skips
/// the entry WITHOUT any seam; `matches(":hover")` true skips it; a
/// MISSING `zen-has-hover` attribute skips it; only a non-hovered element
/// carrying the attribute gets the expand-attribute `false` write and the
/// `"has-hover" + id` flash-timeout clear. The `&&` chain short-circuits
/// exactly as the port's `continue` ladder. Call sites: the window
/// `sizemodechange` listener (:134) and the drag-and-drop manager
/// (`ZenDragAndDrop.js:1157`/`:1529`). Probe b339_probe.js CH1-CH9.
pub fn clear_all_hover_states(
    stop_tracking_mouse_outside_window: impl FnOnce(),
    entries: &[(u64, String)],
    mut matches_hover: impl FnMut(u64, &str) -> bool,
    mut has_attribute: impl FnMut(u64, &str) -> bool,
    mut set_element_expand_attribute: impl FnMut(u64, bool),
    mut clear_flash_timeout: impl FnMut(String),
) {
    // JS: this._stopTrackingMouseOutsideWindow(); — FIRST leg.
    stop_tracking_mouse_outside_window();
    // JS: for (let entry of this.hoverableElements) { const target = entry.element; ... }
    for &(handle, ref id) in entries {
        // JS: if (target && ...) — the falsy target (handle 0) skips.
        if handle == 0 {
            continue;
        }
        // JS: !target.matches(":hover") — a hovered element is kept.
        if matches_hover(handle, K_CSS_HOVER_SELECTOR) {
            continue;
        }
        // JS: target.hasAttribute("zen-has-hover") — the attribute gate.
        if !has_attribute(handle, K_ZEN_HAS_HOVER_ATTR) {
            continue;
        }
        // JS: this._setElementExpandAttribute(target, false);
        set_element_expand_attribute(handle, false);
        // JS: this.clearFlashTimeout("has-hover" + target.id);
        clear_flash_timeout(format!("{}{}", K_HAS_HOVER_FLASH_PREFIX, id));
    }
}

/// Clean-room port: `isSidebarPotentiallyOpen`
/// (`ZenCompactMode.mjs:1016-1026`, Q0999 — size 10). The
/// `_ignoreNextHover` leg runs FIRST: when the flag is true the sidebar's
/// expand attribute is written `false` — the flag itself is NEVER reset
/// here (the read-only quirk; the reset lives in another member). The
/// answer ORs the three sidebar attributes with SHORT-CIRCUIT evaluation:
/// `zen-user-show` (the SHARED `ZEN_USER_SHOW_ATTR` constant of
/// `sidebar.rs` — its doc lists `:1021` as an observed position), then
/// `zen-has-hover`, then `zen-has-empty-tab` — the first true answer
/// skips the remaining reads. The sidebar rides the module's `NavToolbox`
/// carrier (the `sidebar.rs` precedent). Call sites: the animate-collapse
/// guard (:433) and `_onTabOpen` (:1028). Probe b339_probe.js SP1-SP8.
#[must_use]
pub fn is_sidebar_potentially_open(
    sidebar: NavToolbox,
    ignore_next_hover: bool,
    set_element_expand_attribute: impl FnOnce(NavToolbox, bool),
    mut has_attribute: impl FnMut(NavToolbox, &str) -> bool,
) -> bool {
    // JS: if (this._ignoreNextHover) { this._setElementExpandAttribute(this.sidebar, false); }
    if ignore_next_hover {
        set_element_expand_attribute(sidebar, false);
    }
    // JS: return (this.sidebar.hasAttribute("zen-user-show") ||
    //       this.sidebar.hasAttribute("zen-has-hover") ||
    //       this.sidebar.hasAttribute("zen-has-empty-tab"));
    has_attribute(sidebar, ZEN_USER_SHOW_ATTR)
        || has_attribute(sidebar, K_ZEN_HAS_HOVER_ATTR)
        || has_attribute(sidebar, K_ZEN_HAS_EMPTY_TAB_ATTR)
}
