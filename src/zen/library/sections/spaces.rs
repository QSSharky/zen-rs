// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::HashMap;

pub struct ZenLibrarySpacesSection {
    pub id: String,
    pub label: String,
}

impl ZenLibrarySpacesSection {
    pub fn new() -> Self {
        Self {
            id: "spaces".to_string(),
            label: "library-spaces-section-title".to_string(),
        }
    }

    pub fn render(&self, library: &crate::zen::library::ZenLibrary) -> String {
        format!("<zen-library-spaces-section data-section=\"{}\" .library=\"{}\"></zen-library-spaces-section>", self.id, library.id)
    }
}

/// Clean-room port of the section's shown hook (`:216-218`, Q1691): the
/// original is a single delegation — the hook calls the private width
/// update (`this.#updateLibraryWidth();`) and nothing else. No super
/// call: unlike the three sisters (Downloads `:199` resets its refreshed
/// WeakSet and requests an update; SpaceRouting `:80` re-snapshots
/// routes; Search `:258` is the async fade handler — all reach the base
/// hook first), this override replaces the shown hook with sizing only.
/// Recorded as an observation, not fixed.
///
/// Seam: an opaque `impl Fn()` stand-in for the private width update
/// (Q1698, `:286`, pending — DOM-heavy: the `#zen-library-side` and
/// `.zen-library-spaces` queries, `window.windowUtils
/// .getBoundsWithoutFlushing`, the `--zen-library-content-width` style
/// write with an unchanged-width idempotency guard); no DOM type
/// fabricated. The contract pins exactly one seam call per invocation.
///
/// Divergent family: the queue holds four rows with the canonical name
/// `onShown` — Q1691 (this position, rank 1 head) plus sisters Q1516
/// (Downloads `:199`, rank 289), Q1657 (SpaceRouting `:80`, rank 294)
/// and Q1647 (Search `:258`, rank 877), ranks verified against the
/// saved pre-flip queue copy; the mechanical audit flips all four on
/// this port (DONE = name, equivalence unverified).
pub fn on_shown(update_library_width: impl Fn()) {
    update_library_width();
}

/// Clean-room port of the copy-to-real element lookup (`:705-707`,
/// Q1714): the original returns `this.#realElements.get(copy)` — JSDoc
/// `:701-704`: the param is "A copied tab, group or folder", the
/// return "The real element it stands for" (`Element|undefined`).
///
/// Carrier: the section's `realElements` WeakMap (`:135`), mapping
/// copy-element identity to real-element identity; the writers are
/// `.set(copy, node)` at `:561`/`:575`, the other readers `:601`,
/// `:631`, `:647`, `:682`, `:685`, `:731`. The WeakMap is modeled as a
/// `HashMap` over opaque `u64` element identities (the widget.rs
/// `LibraryElement`/`identity` convention); weakness/GC semantics lie
/// outside the pure logic (the section retains the carriers). No DOM,
/// no FFI.
///
/// `undefined` collapses to `None` (exact key match — HashMap `get`
/// semantics). The consumer `ZenLibraryDragAndDrop.mjs:20` adds its
/// own `?? element` fallback on a miss — consumer-side, not fabricated
/// here. Family: the queue holds exactly one row (Q1714).
pub fn real_element_for(real_elements: &HashMap<u64, u64>, copy: u64) -> Option<u64> {
    real_elements.get(&copy).copied()
}

/// Clean-room port of the immediate strip refresh (`:713-715`,
/// Q1715): the original is `this.#fillStrips(true)` — JSDoc `:709-712`:
/// "Rebuilds every card's copies immediately, so a just-moved tab's new
/// copy exists to read or animate."
///
/// Seam: an opaque `impl Fn(bool)` stand-in for the private strip
/// rebuild (Q1707, `:417`, pending — DOM-heavy: per-card strip
/// rebuilding, `gZenWorkspaces.workspaceElement`, row positions,
/// in-view gating); no DOM type fabricated. The literal argument
/// `true` is the immediate-rebuild flag — pinned (the debounced `false`
/// path and the uuid-filtered `true` path belong to other positions:
/// `:203`/`:241`/`:275` and `:402`). The callee's defaults
/// (`uuids = null`, `cards = this.#cards`) are the callee's business,
/// not this position's.
///
/// Consumer: `:719` (`beginTabLanding` — the rebuild happens before
/// the copy's rect is read). Family: the queue holds exactly one row
/// (Q1715).
pub fn refresh_strips_now(fill_strips: impl Fn(bool)) {
    fill_strips(true);
}

/// Clean-room port of the plus-button click handler
/// (`:1114-1116`, Q1736): the original is a single delegation — the
/// handler calls the global workspace-creation opener
/// (`gZenWorkspaces.openWorkspaceCreation();`) and nothing else. No
/// JSDoc at the position; no super call.
///
/// Seam: an opaque `impl Fn()` stand-in for the global opener
/// (Q2652 `openWorkspaceCreation`, `ZenSpaceManager.mjs:1670`,
/// pending — async, 35 lines); no workspace/manager type fabricated.
/// The contract pins exactly one seam call per invocation.
///
/// Consumer: the click binding `@click=${this.#onPlusButtonClick}`
/// (`:1123`, inside `#renderPlusButton` — the plus-button badge).
/// Family: the queue holds exactly one row (Q1736).
pub fn on_plus_button_click(open_workspace_creation: impl Fn()) {
    open_workspace_creation();
}
