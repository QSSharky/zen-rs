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

/// Split-drop readiness (`_splitDropReady`, `ZenDragAndDrop.js:909-911`,
/// Q0873).
///
/// Original observation:
/// ```js
/// get _splitDropReady() {
///     return !!this.#dragOverSplit.canDrop;
/// }
/// ```
/// The getter projects the `canDrop` member of the receiver's
/// `#dragOverSplit` state object through the double negation — a boolean
/// answer; the carrier holds the projection (see the struct doc). Observed
/// consumers: `ZenLibraryDragAndDrop.mjs:262` (truthiness guard) and the
/// in-file direct reads of the member at `:1033`/`:1162`/`:1289`/`:1353`
/// (the member itself, not the getter — recorded). No DOM, no FFI, no
/// unknown kind.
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

/// Place string of an element (`_placeOf`, `ZenDragAndDrop.js:1192-1194`,
/// Q0879).
///
/// Original observation:
/// ```js
/// _placeOf(element) {
///     return `${element.screenX},${element.screenY}`;
/// }
/// ```
/// The template interpolates the two integer members with a comma between
/// them — the output is the place key; the consumer `:1163-1167` builds a
/// `Map<Element, string>` of places and `:1232` compares a place string
/// against the map entry (string equality only — no parsing, no arithmetic).
/// Rust's `i32` display matches the JS integer stringification over the
/// observed domain (negatives keep the `-` sign; no separators, no exponent
/// — pinned by the type). No DOM, no FFI, no unknown kind.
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

/// `_moveTogetherSelectedTabs` (`ZenDragAndDrop.js:1597-1599`, Q0887).
///
/// Original observation:
/// ```js
/// _moveTogetherSelectedTabs() {
///     // Override the default behavior of only moving together selected tabs.
/// }
/// ```
/// An empty-body override inside `class extends window.TabDragAndDrop`
/// (`:63`): the base's default behavior (moving the selected tabs together
/// on a drag) is intentionally suppressed — the observed intent is the
/// comment's own words. The base's definition is not vendored under `src/`
/// (the host's tabbrowser side — unknown, recorded; the patch side shows the
/// related `_moveTogetherSelectedTabsData` item member at
/// `drag-and-drop-js.patch:261-280`). No arguments, no receiver member, no
/// DOM, no FFI (the `change_item_id`/`track_remaining_changes` disposition
/// precedent). The queue's `no_op_risk` flag: the empty body IS the
/// behavior — the suppression is pinned by the disposition, not by a call.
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

/// Moving-tab state probe (`isMovingTab`, `ZenDragAndDrop.js:673-675`,
/// Q1001).
///
/// Original observation:
/// ```js
/// #isMovingTab() {
///   return this._tabbrowserTabs.hasAttribute("movingtab");
/// }
/// ```
/// A private method (queue position per the audit): the `hasAttribute`
/// answer for the literal `"movingtab"` pinned at `:674`, over the
/// injected `_tabbrowserTabs` receiver. The DOM answer domain is
/// `{true, false}` (`is_library_copy` precedent — the projection is
/// exact). Observed consumers: `:1044` and `:1106` (both
/// `!this.#isMovingTab()` guards — the call sites, recorded). No DOM, no
/// FFI.
#[must_use]
pub fn is_moving_tab(tabbrowser_tabs: TabBrowserTabs) -> bool {
    (tabbrowser_tabs.has_attribute)("movingtab")
}
