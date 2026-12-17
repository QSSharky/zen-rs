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
