// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! State getter and the flip of the compact-mode singleton
//! (`src/zen/compact-mode/ZenCompactMode.mjs`, queue Q0811 `shouldBeCompact`;
//! B271 adds Q0979 `toggle`).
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

// --- Q0979: toggle (ZenCompactMode.mjs:590) ---

/// B271 clean-room carrier: the two observable effects of `toggle()`
/// (`src/zen/compact-mode/ZenCompactMode.mjs:590-594`, Q0979 — size 5).
pub struct ToggleOutcome {
    /// The new `_ignoreNextHover` value — JS
    /// `ignoreHover && !this.preference`: the operand reads the OLD
    /// preference (taken BEFORE the assignment — probe T8). The JS
    /// `&&` may yield a falsy NON-bool (the left operand itself —
    /// probe P1: 0/null/undefined/"" pass through); the port domain
    /// is the total `bool` (the B011 carrier convention — recorded).
    pub ignore_next_hover: bool,
    /// The return value — JS `(this.preference = !this.preference)`:
    /// an assignment expression evaluates to the ASSIGNED value
    /// (probe P2), NOT to the post-set state. The setter (Q0960 —
    /// standing-deferred, dom=yes) may REFUSE the write (library-open
    /// guard / shouldBeCompact coercion / spam guard — `:166-188`);
    /// the return can then DIVERGE from the actual state (probe T7 —
    /// recorded, NOT fixed).
    pub assigned_preference: bool,
}

/// Clean-room port: the compact-mode flip (`toggle()`,
/// `ZenCompactMode.mjs:590-594`, Q0979 — size 5, easy). Seams: the
/// preference READ rides the injected `bool` (the getter Q0958 —
/// `document.documentElement` attribute — host side); the setter
/// WRITE rides `impl FnOnce(bool)` (Q0960 standing-deferred — its
/// guards are NOT this port's concern; the assignment-expression
/// value is taken regardless of the setter outcome). The JS default
/// parameter `ignoreHover = false` rides the caller (host passes it
/// explicitly — probe T9). The armed-hazard note (B363 rejection):
/// the canon "toggle" is occupied by the METHOD
/// `nsZenCollapsiblePins::toggle` (Q2521 — a different namespace);
/// this free function is the sole flat `toggle` at the zen level
/// (verified at design time); future same-name rows (Q1361/Q1515)
/// ride the B176-B254 shadow-binding precedent. Probe b271_probe.js
/// T1-T9 + P1-P3.
#[must_use]
pub fn toggle(
    ignore_hover: bool,
    preference: bool,
    set_preference: impl FnOnce(bool),
) -> ToggleOutcome {
    // JS: this._ignoreNextHover = ignoreHover && !this.preference;
    let ignore_next_hover = ignore_hover && !preference;
    // JS: return (this.preference = !this.preference);
    // The setter call happens BEFORE the expression value is taken;
    // the value is the ASSIGNED !preference regardless of what the
    // setter did (the Q0960 guards may refuse — recorded).
    set_preference(!preference);
    ToggleOutcome {
        ignore_next_hover,
        assigned_preference: !preference,
    }
}
