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

// --- Q0958: preference (ZenCompactMode.mjs:158) ---

/// Clean-room port: the compact-mode preference getter
/// (`get preference()`, `src/zen/compact-mode/ZenCompactMode.mjs:158-160`,
/// Q0958 — size 3). ONE hop: `document.documentElement.getAttribute
/// ("zen-compact-mode") === "true"` — the attribute literal is
/// port-owned VERBATIM (dashes NOT underscores — probe C1); the
/// answer is compared STRICTLY (===) against «true»: ONLY the exact
/// string yields true — «True»/«1»/«false»/«» all false (probe C2 —
/// case-sensitive strict equality); a MISSING attribute (getAttribute
/// → null) compares === «true» → FALSE — absence is NEVER presence
/// (probe C3 — the null pin); ZERO input surface, the return is the
/// boolean (probe C4). Probe b173_probe.js C1–C4, P-C.
#[must_use]
pub fn preference(get_attribute: impl FnOnce(&str) -> Option<String>) -> bool {
    // JS: return document.documentElement.getAttribute("zen-compact-mode") === "true";
    get_attribute("zen-compact-mode") == Some("true".to_string())
}
