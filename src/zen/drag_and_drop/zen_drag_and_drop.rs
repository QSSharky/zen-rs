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
