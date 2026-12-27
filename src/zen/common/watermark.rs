// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room `ZenStartup` watermark-gate units (B249).
//!
//! Observed host: `src/zen/common/modules/ZenStartup.mjs` — the
//! private getter `get #shouldUseWatermark()` (`:35-41`): the
//! watermark decision conjunction — one pref read + TWO host-state
//! reads. The leading-`#` private marker DROPS in the Rust name
//! (the B171 / Q2757 precedent). The two host states
//! (`gZenWorkspaces.shouldHaveWorkspaces`,
//! `gZenVerticalTabsManager.hidesTabsToolbar`) ride through as
//! PRECOMPUTED bool carriers — the glance carrier-note precedent
//! (manager_accessors.rs:20-25: host values injected, never
//! fabricated). CROSS-REF: the call sites `:146`
//! (`if (!this.#shouldUseWatermark)`) and `:159`
//! (`if (this.#shouldUseWatermark)`) gate the watermark flow —
//! openWatermark (Q0771) is the family's next position. No DOM,
//! no FFI beyond the documented pref seam, no panic.

/// Clean-room port: the watermark decision gate
/// (`#shouldUseWatermark()`,
/// `src/zen/common/modules/ZenStartup.mjs:35-41`, Q0766 — size 7;
/// private getter → free-fn convention — the routing_predicates.rs
/// predicate-home precedent): JS :36-40 — the single return
/// conjunction of THREE operands: the pref read
/// `getBoolPref("zen.watermark.enabled", false)` (:37 — the
/// literal pair port-owned VERBATIM),
/// `gZenWorkspaces.shouldHaveWorkspaces` (:38 — read as-is), and
/// `!gZenVerticalTabsManager.hidesTabsToolbar` (:39 — the ONLY
/// negated operand). The pref seam is the ESTABLISHED two-argument
/// bool shape `impl FnOnce(&str, bool) -> bool` (little_window/
/// chrome.rs:382 + host/pref_facts.rs:23). Quirk (recorded, NOT
/// fixed): JS `&&` short-circuits the TWO host reads when the pref
/// is false; the port takes both carriers as values — the host-side
/// read elision is unobservable in the carrier model (the glance
/// carrier-note precedent). Probe b249_probe.js P1.1-P1.7 (9th
/// consecutive first-run pure ASCII).
#[must_use]
pub fn should_use_watermark(
    get_bool_pref: impl FnOnce(&str, bool) -> bool,
    should_have_workspaces: bool,
    hides_tabs_toolbar: bool,
) -> bool {
    // JS :37 — Services.prefs.getBoolPref("zen.watermark.enabled", false).
    // JS :38 — gZenWorkspaces.shouldHaveWorkspaces.
    // JS :39 — !gZenVerticalTabsManager.hidesTabsToolbar (the ONLY
    // negated operand).
    get_bool_pref("zen.watermark.enabled", false) && should_have_workspaces && !hides_tabs_toolbar
}
