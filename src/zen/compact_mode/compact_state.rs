// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! State getter of the compact-mode singleton
//! (`src/zen/compact-mode/ZenCompactMode.mjs`, queue Q0811 `shouldBeCompact`).
//!
//! Original observation: `get shouldBeCompact() { return
//! !gZenVerticalTabsManager.hidesTabsToolbar; }` (`:162-164`). The operand
//! `gZenVerticalTabsManager.hidesTabsToolbar` is host state — a getter on
//! the global vertical-tabs manager (its own producer side: the string
//! `"hidesTabsToolbar"` appears in `ZenVerticalTabsManager.mjs:747` and the
//! value is consumed at `:405`; it is NOT a queue position — recorded). At
//! this position the value is injected as the computed `bool`, never
//! recomputed (B011 `add_zap_selector` injection precedent).
//!
//! Observed consumer: `set preference(value)` (`:168-170`: `if
//! (!this.shouldBeCompact) { ... }`) — a separate position; the library-open
//! guard above it (`lazy.ZenLibrary.isLibrarySlightlyOpen`, `:169`... `:166`)
//! is host state, not fabricated here.

/// Whether compact mode should be active (`shouldBeCompact`,
/// `ZenCompactMode.mjs:162-164`).
///
/// The plain negation of the injected `hidesTabsToolbar` host value. The
/// `bool` carrier makes the operand total — no `undefined`/truthiness side
/// to model (the JS `!` coerces; the producer's value domain is pinned by
/// the getter type — recorded, not fabricated).
#[must_use]
pub fn should_be_compact(hides_tabs_toolbar: bool) -> bool {
    !hides_tabs_toolbar
}
