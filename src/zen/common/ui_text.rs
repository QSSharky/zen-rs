// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! ZenUIManager text-utility ports — the B378 seed. Batch context:
//! a POOL-SATURATION batch (exhaustive triage of ~18 families found
//! no dense ≥4 cluster and no clean same-file pair; every clean
//! function is an isolated singleton from a different family). The
//! purest, fewest-open-questions function (createValidXULText — zero
//! deps, zero state, zero seams) ports here per the conservative
//! night-rule path. ZenUIManager.mjs already has thematic Rust homes
//! in common/ (tabs_toolbar/toast_delegates/popup_tracking/
//! spring_ops/urlbar_delegates) — no text utility existed.

/// Clean-room `createValidXULText` (Q0820 —
/// `src/zen/common/modules/ZenUIManager.mjs:657`, size 6): XML/XUL
/// text-content escaping — `&` to `&amp;`, `<` to `&lt;`, `>` to
/// `&gt;` in THIS ORDER (`&` first). The ORDER is the critical
/// quirk: escaping `&` FIRST means the `&` inside the `&lt;`/`&gt;`
/// replacements is NOT re-escaped (a `<`-first order would turn
/// `"<&"` into `"&amp;lt;&amp;"` instead of the faithful
/// `"&lt;&amp;"` — probe pin E5). Rust `str::replace` replaces ALL
/// occurrences (the JS `/g` mirror), chained in the same order.
///
/// QUIRKS (probe b378_probe.js 12/12 — E1-E12): quotes are NOT
/// escaped (text-content escaping, NOT attribute escaping — E11);
/// NOT idempotent (the `&` inside `"&amp;"` re-escapes to
/// `"&amp;amp;"` — E8); the empty string maps to the empty string
/// (E6); unicode rides VERBATIM while `&`/`<`/`>` escape (E12).
/// The public method carries NO struct state → plain fn (the B360
/// precedent). House: the ui_text.rs seed (module doc above).
#[must_use]
pub fn create_valid_xultext(text: &str) -> String {
    // JS: return text
    //       .replace(/&/g, "&amp;")
    //       .replace(/</g, "&lt;")
    //       .replace(/>/g, "&gt;");
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
