// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Units of the `ZenDragAndDrop` class
//! (`src/zen/drag-and-drop/ZenDragAndDrop.js`; queue Q0873 `_splitDropReady`,
//! Q0879 `_placeOf`, Q0887 `_moveTogetherSelectedTabs`, Q1001 `#isMovingTab`).
//!
//! Original observation: `window.ZenDragAndDrop = class extends
//! window.TabDragAndDrop` (`:63`) — the base class's definition is not
//! vendored under `src/` (the host's tabbrowser side — unknown, recorded).
//! The three units below are small members of the class; the legacy scaffold
//! `ZenDragAndDrop` struct in `lib.rs` models other members at other
//! positions.

/// The `#dragOverSplit` state object — member carrier for `_splitDropReady`.
///
/// Original observation: the private field `#dragOverSplit = {}` (`:74`)
/// holds the split-drag-over state; the observed members are `canDrop`
/// (read `:910`, assigned `true` at `:1023` and `null` at `:1040`), `data`,
/// `timer`, and `fakeTab` (`:979-1011` — other positions). This carrier
/// holds the single member the unit reads, projected through the unit's `!!`
/// coercion: the observed value domain of `canDrop` is `undefined` (the
/// initial `{}` — the property is absent), `true`, and `null`, and `!!` maps
/// `undefined`/`null` to `false` and `true` to `true` (B014 fold precedent).
/// The other members are not read at this position and are not fabricated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DragOverSplit {
    /// The `!!`-projected `canDrop` member (see the struct doc).
    pub can_drop: bool,
}

/// Clean-room port: Split-drop readiness (`_splitDropReady`, `ZenDragAndDrop.js:909-911`, Q0873)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn split_drop_ready(drag_over_split: &DragOverSplit) -> bool {
    drag_over_split.can_drop
}

/// An element carrying screen coordinates — carrier for `_placeOf`.
///
/// Original observation: `_placeOf(element)` (`:1192-1194`) reads
/// `element.screenX` and `element.screenY`. The elements are the dragged tab
/// elements (the consumers `:1163-1167` map `this.#draggedElements(event)`
/// and `:1232` compares the places). `screenX`/`screenY` are DOM `long`
/// (signed 32-bit) values on the elements — modeled as `i32` (inference from
/// the DOM type; the original interpolates whatever number the member
/// holds — recorded). The rest of the element's member set is not read at
/// this position and is not fabricated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DraggedElement {
    /// The `screenX` member (see the struct doc).
    pub screen_x: i32,
    /// The `screenY` member (see the struct doc).
    pub screen_y: i32,
}

/// Clean-room port: Place string of an element (`_placeOf`, `ZenDragAndDrop.js:1192-1194`, Q0879)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn place_of(element: &DraggedElement) -> String {
    format!("{},{}", element.screen_x, element.screen_y)
}

/// Disposition of the `ZenDragAndDrop` `_moveTogetherSelectedTabs` override.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZenDragAndDropMoveTogetherDisposition {
    /// The base class's default behavior — moving the selected tabs
    /// together — is intentionally suppressed by the empty override body.
    Suppressed,
}

/// Clean-room port: `_moveTogetherSelectedTabs` (`ZenDragAndDrop.js:1597-1599`, Q0887). Original observation
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn move_together_selected_tabs() -> ZenDragAndDropMoveTogetherDisposition {
    ZenDragAndDropMoveTogetherDisposition::Suppressed
}

// --- Q1001: isMovingTab (ZenDragAndDrop.js:673) ---

/// Carrier for the `_tabbrowserTabs` host element: the injected
/// `hasAttribute` method handle (`LibraryCopyTarget` carrier precedent).
///
/// Original observation: `#isMovingTab` (`:673-675`) dereferences
/// `this._tabbrowserTabs` unconditionally at `:674`; the same receiver is
/// dereferenced unconditionally elsewhere in the file (`:305-336` — the
/// `.verticalMode` reads). The element itself is host state — the base
/// class `TabDragAndDrop` is not vendored under `src/` (unknown,
/// recorded) — so the carrier holds the injected method handle, never the
/// element. No `?.` hop is observed: a nullish receiver would throw in
/// the original; absence is not representable here and no absence
/// semantics are fabricated (ShareDialogBoost chain precedent).
#[derive(Clone, Copy)]
pub struct TabBrowserTabs {
    /// The injected `hasAttribute` method handle (the DOM contract
    /// `(attr) -> bool`).
    pub has_attribute: fn(&str) -> bool,
}

/// Clean-room port: Moving-tab state probe (`isMovingTab`, `ZenDragAndDrop.js:673-675`, Q1001)
/// details: archive/FUNCTIONS_modules_B036.md.
#[must_use]
pub fn is_moving_tab(tabbrowser_tabs: TabBrowserTabs) -> bool {
    (tabbrowser_tabs.has_attribute)("movingtab")
}

// --- Q1023: isTabGroupLabel (ZenDragAndDrop.js:12) ---

/// Clean-room port: Tab-group-label probe (`isTabGroupLabel`,
/// `ZenDragAndDrop.js:12`, Q1023). Pure delegation: the module-block
/// const arrow `element => gBrowser.isTabGroupLabel(element)` forwards
/// the element handle to the browser's own probe and returns its
/// answer UNCHANGED (no coercion — the answer domain is the DOM
/// contract's `{true, false}`; the `is_moving_tab` precedent). The
/// `gBrowser` global is host state — the base tabbrowser side is not
/// vendored under `src/` (unknown, recorded; the module header
/// observation) — so the probe travels as the injected handle. Probe
/// b164_probe.js C1–C3.
#[must_use]
pub fn is_tab_group_label(
    element: u64,
    browser_is_tab_group_label: impl FnOnce(u64) -> bool,
) -> bool {
    browser_is_tab_group_label(element)
}

// --- Q1024: isEssentialsPromo (ZenDragAndDrop.js:13-14) ---

/// Clean-room port: Essentials-promo tag probe (`isEssentialsPromo`,
/// `ZenDragAndDrop.js:13-14`, Q1024). The optional chaining
/// `element?.tagName` models the element's absence (null/undefined)
/// as `Option<u64>`: the ABSENT element short-circuits to `undefined`
/// and `undefined == "ZEN-ESSENTIALS-PROMO"` is FALSE — the tag seam
/// is NOT called (the short-circuit pin, probe C8). A present element
/// reads `tagName` — the DOM element contract: an element WITHOUT
/// `tagName` (a text node, a plain object) would throw on the
/// `.toUpperCase()` hop in the original; the host contract passes
/// only tagged elements, so the seam returns `String` and the
/// in-element absence is not fabricated (the `TabBrowserTabs`
/// no-absence precedent above). The loose `==` collapses to the
/// STRICT string equality — both operands are strings on the
/// present path (`to_uppercase()` output vs the literal) and the
/// absent path never reaches the comparison (probe C9). `.toUpperCase()`
/// maps to `to_uppercase()` — IDENTICAL for ASCII tag names (the
/// observed consumers pass HTML/SVG tag names); the non-ASCII
/// Unicode case-mapping corner is recorded, and a homoglyph tag
/// (Cyrillic `е` U+0435 inside the word) does NOT match the Latin
/// literal — codepoint-exact comparison (probe C10). The literal
/// `"ZEN-ESSENTIALS-PROMO"` is port-owned VERBATIM (the `movingtab`
/// literal-pin precedent). Probe b164_probe.js C4–C10, P22.
#[must_use]
pub fn is_essentials_promo(element: Option<u64>, get_tag_name: impl FnOnce(u64) -> String) -> bool {
    match element {
        Some(el) => get_tag_name(el).to_uppercase() == "ZEN-ESSENTIALS-PROMO",
        None => false,
    }
}

// --- B324: drag-over/drop visual lifecycle (Q1036/Q1042/Q1055/Q1062/Q1073/Q1077/Q1078) ---

/// Clean-room port: greatest overlap percentage (`greatestOverlap`,
/// `ZenDragAndDrop.js:456-475`, Q1036). A nested function DECLARATION
/// inside `_animateTabMove` (the scanner's own-line row) — the only
/// true function among the B324 candidates (the sibling `getTabShift`
/// and `getOverlappedElement` rows are lambda assignments inside the
/// same body — SKIP §8 call-site artifacts). Pure geometry: the
/// overlap fraction of two tab-strip boxes, from the LARGER
/// element's perspective (`Math.max` of the two fractions), saturated
/// at 1. Quirks pinned by probe b324_probe.js (74/74): (1) the branch
/// is `p1 < p2` STRICT — equal positions take the else arm (probe
/// G4); (2) `overlapSize <= 0` returns the literal 0 BEFORE any
/// division (probe G1/G10); (3) a zero size on the overlap path
/// divides to Infinity and `Math.min` saturates it to 1 (probe G6);
/// (4) NaN PROPAGATES — `Math.max`/`Math.min` yield NaN for a NaN
/// operand, while Rust `f64::max`/`f64::min` would IGNORE it, so the
/// NaN arms are explicit (probe G8); (5) the saturation cap is the
/// literal 1 (probe G2). The `<= 0` guard also passes the NaN overlap
/// through (NaN comparisons are false — matching the original).
#[must_use]
pub fn greatest_overlap(p1: f64, s1: f64, p2: f64, s2: f64) -> f64 {
    // JS: if (p1 < p2) { overlapSize = p1 + s1 - p2; }
    //     else { overlapSize = p2 + s2 - p1; }
    let overlap_size = if p1 < p2 { p1 + s1 - p2 } else { p2 + s2 - p1 };
    // JS: if (overlapSize <= 0) { return 0; }
    if overlap_size <= 0.0 {
        return 0.0;
    }
    // JS: let overlapPercent = Math.max(overlapSize / s1, overlapSize / s2);
    let first = overlap_size / s1;
    let second = overlap_size / s2;
    // JS Math.max: a NaN operand yields NaN (the f64::max NaN-ignoring
    // semantics would DIVERGE — the explicit arms pin the original).
    let overlap_percent = if first.is_nan() || second.is_nan() {
        f64::NAN
    } else if first > second {
        first
    } else {
        second
    };
    // JS: return Math.min(overlapPercent, 1); — Math.min: NaN yields NaN.
    if overlap_percent.is_nan() {
        f64::NAN
    } else if overlap_percent > 1.0 {
        1.0
    } else {
        overlap_percent
    }
}

/// Clean-room port: Space-switch timer clear (`clearSpaceSwitchTimer`,
/// `ZenDragAndDrop.js:737-742`, Q1042). The timer-state reset: the
/// `#changeSpaceTimer` member is cleared when TRUTHY. QUIRK pinned by
/// probe b324_probe.js (74/74): the JS truthiness — the timer id 0 is
/// FALSY, so `Some(0)` skips BOTH the clear call and the reset (the
/// B320 DA4 falsy-handle precedent; probe T3/T3b/T7). The carrier is
/// the `&mut Option<u64>` state (the zen_window_sync state-write
/// precedent); the `clearTimeout` global travels as the injected
/// `FnOnce(u64)` seam. The reset is NONE (the original assigns null).
pub fn clear_space_switch_timer(
    change_space_timer: &mut Option<u64>,
    clear_timeout: impl FnOnce(u64),
) {
    // JS: if (this.#changeSpaceTimer) { clearTimeout(this.#changeSpaceTimer);
    //     this.#changeSpaceTimer = null; }
    // The JS truthiness: the id 0 is FALSY (the B320 DA4 precedent).
    match *change_space_timer {
        Some(id) if id != 0 => {
            clear_timeout(id);
            *change_space_timer = None;
        }
        _ => {}
    }
}

/// Clean-room port: Window drag-enter handler (`handle_windowDragEnter`,
/// `ZenDragAndDrop.js:1043-1053`, Q1055). The guard-then-reset handler:
/// the moving-tab probe and the out-of-window flag gate the body; the
/// flag resets to false; the extra drag images restore (the `?? []`
/// nullish domain — None iterates NOTHING) and the drag-image update
/// fires LAST (the spread `...this.originalDragImageArgs` — the args
/// are host state, the seam represents the call). The moving-tab probe
/// is host-extracted (the `is_moving_tab` port is consumer-wired — the
/// eager extraction of a pure probe does not diverge: the guard reads
/// it unconditionally first). Pinned by probe b324_probe.js (74/74):
/// the guard order (probe W1/W2), the state write before the legs
/// (probe W3/W7), the restore-then-update order (probe W3b/W8).
pub fn handle_window_drag_enter(
    is_moving_tab: bool,
    is_out_of_window: &mut bool,
    extra_drag_images: Option<Vec<u64>>,
    mut restore_extra_drag_image: impl FnMut(u64),
    update_drag_image: impl FnOnce(),
) {
    // JS: if (!this.#isMovingTab() || !this.#isOutOfWindow) { return; }
    if !is_moving_tab || !*is_out_of_window {
        return;
    }
    // JS: this.#isOutOfWindow = false;
    *is_out_of_window = false;
    // JS: for (const extra of this._extraDragImages ?? []) {
    //     this.#restoreExtraDragImage(extra); }
    if let Some(extras) = extra_drag_images {
        for extra in extras {
            restore_extra_drag_image(extra);
        }
    }
    // JS: dt.updateDragImage(...this.originalDragImageArgs);
    update_drag_image();
}

/// Clean-room port: Drag-image landing (`landDragImage`,
/// `ZenDragAndDrop.js:1205-1212`, Q1062). The landing wrapper: the
/// visuals clear fires UNCONDITIONALLY (BEFORE the motion guard —
/// probe L3), the `gReduceMotion` global (host-extracted bool) short-
/// circuits the landing, and the delegated elements/places pair
/// forwards verbatim. The `placesBefore` carrier is the Map projection
/// `Vec<(u64, String)>` (the element handle to the `_placeOf` string —
/// the Q1061 carrier precedent); the `#draggedElements(event)` and
/// `_landDragImageOnElements` delegations travel as the injected
/// seams (consumer-port-takes-seams). Pinned by probe b324_probe.js
/// (74/74): the clear-first order (L1-L3), the pass-through fidelity
/// (L4/L5), the single-fire counts (L7).
pub fn land_drag_image(
    reduce_motion: bool,
    clear_visuals: impl FnOnce(),
    dragged_elements: impl FnOnce() -> Vec<u64>,
    places_before: Vec<(u64, String)>,
    land_on_elements: impl FnOnce(Vec<u64>, Vec<(u64, String)>),
) {
    // JS: this.clearDragOverVisuals(); — the default indicator domain.
    clear_visuals();
    // JS: if (gReduceMotion) { return; }
    if reduce_motion {
        return;
    }
    // JS: this._landDragImageOnElements(this.#draggedElements(event), placesBefore);
    let elements = dragged_elements();
    land_on_elements(elements, places_before);
}

/// Clean-room port: Drag-over visuals clear (`clearDragOverVisuals`,
/// `ZenDragAndDrop.js:1568-1574`, Q1073). The three-leg cleanup: the
/// background removal and the pinned-tab class removal are
/// UNCONDITIONAL; the split-drop-indicator clear is gated by the
/// destructured `clearSplitDropIndicator` member (the `= true` default
/// and the `= {}` empty-object default are host-resolved — the eager
/// bool param; the one observed false-domain call site passes
/// `{ clearSplitDropIndicator: false }` at `:1007`). The three
/// delegations travel as the injected seams (consumer-port-takes-
/// seams). Pinned by probe b324_probe.js (74/74): the order
/// background then split then pinned (V1/V3), the false-domain skip
/// (V2/V5), the single-fire counts (V4).
pub fn clear_drag_over_visuals(
    clear_split_drop_indicator: bool,
    remove_drag_over_background: impl FnOnce(),
    clear_drag_over_split: impl FnOnce(),
    remove_tab_containers_dragover_class: impl FnOnce(),
) {
    // JS: this.#removeDragOverBackground();
    remove_drag_over_background();
    // JS: if (clearSplitDropIndicator) { this._clearDragOverSplit(); }
    if clear_split_drop_indicator {
        clear_drag_over_split();
    }
    // JS: gZenPinnedTabManager.removeTabContainersDragoverClass();
    remove_tab_containers_dragover_class();
}

/// Clean-room port: Drag-image offset (`getDragImageOffset`,
/// `ZenDragAndDrop.js:1772-1784`, Q1077). The placement offset: the
/// multi-tab domain (more than 1 dragged tabs) returns the FIXED
/// literal pair (18, 18) WITHOUT reading the rect (probe O8 — the
/// null rect is safe in the original); the single/zero-tab domain
/// reads the tab box and computes the pointer-minus-origin offsets.
/// The rect rides the DOMRect 4-tuple convention (left, top, width,
/// height — the `calculate_hover_side` precedent); only left/top are
/// read (the width/height are UNUSED — probe O6). The dragging tabs
/// ride the `Vec<u64>` carrier (the length is the only read). Pinned
/// by probe b324_probe.js (74/74): the length threshold STRICT > 1
/// (O1-O4), the literal pair (O3), the negative offsets (O5).
#[must_use]
pub fn get_drag_image_offset(
    dragging_tabs: Vec<u64>,
    client_x: f64,
    client_y: f64,
    rect: (f64, f64, f64, f64),
) -> (f64, f64) {
    // JS: if (draggingTabs.length > 1) { return { offsetX: 18, offsetY: 18 }; }
    if dragging_tabs.len() > 1 {
        return (18.0, 18.0);
    }
    // JS: const rect = tab.getBoundingClientRect();
    //     return { offsetX: event.clientX - rect.left,
    //              offsetY: event.clientY - rect.top };
    // The rect is the DOMRect 4-tuple (left, top, width, height).
    (client_x - rect.0, client_y - rect.1)
}

/// Clean-room port: Essential-columns count (`countEssentialColumns`,
/// `ZenDragAndDrop.js:1801-1814`, Q1078). The grid-column count off
/// the FIRST child's `offsetTop`: the leading children sharing the
/// first offset are counted, the first MISMATCH breaks the loop, and
/// the `columns || null` fold maps the zero count to null. QUIRK
/// pinned by probe b324_probe.js (74/74): the `!first` guard models
/// the ELEMENT truthiness — an absent first child is None, but
/// offsetTop 0 is VALID (the element is truthy — probe C7); the
/// `!==` strict comparison rides the f64 `!=` (NaN breaks — matching
/// the original). The children offsets ride the host-extracted
/// `Vec<f64>` (document order). Pinned: the absent-first null (C1),
/// the prefix count (C2/C3), the zero-fold null (C4/C5).
#[must_use]
pub fn count_essential_columns(
    first_offset_top: Option<f64>,
    child_offsets: Vec<f64>,
) -> Option<u64> {
    // JS: const first = container?.firstElementChild;
    //     if (!first) { return null; }
    let first = first_offset_top?;
    // JS: let columns = 0;
    //     for (const child of container.children) {
    //       if (child.offsetTop !== first.offsetTop) { break; }
    //       columns++; }
    let mut columns = 0u64;
    for child_offset in child_offsets {
        if child_offset != first {
            break;
        }
        columns += 1;
    }
    // JS: return columns || null; — the zero count is FALSY.
    if columns == 0 {
        None
    } else {
        Some(columns)
    }
}
