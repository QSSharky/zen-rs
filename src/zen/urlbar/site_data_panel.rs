// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.

//! Clean-room ports of the connected pair `#canCopyUrl` +
//! `#updateCopyUrlButton` (call-graph: :178 delegates to :430)
//! from `src/zen/urlbar/ZenSiteDataPanel.sys.mjs` — queue Q3064
//! (:430-436, size 7) + Q3051 (:176-183, size 8). Dedicated
//! module — the urlbar_close/target_for_drop precedent (ZenSiteDataPanel
//! had NO Rust host — grep zero; mocks untouched).

/// Clean-room port: the copy-URL eligibility predicate
/// (`#canCopyUrl(uri)`, `src/zen/urlbar/ZenSiteDataPanel.sys.mjs:430-436`,
/// Q3064 — size 7): the guard `if (!uri)` (:431-433) answers FALSE
/// WITHOUT reading the scheme; otherwise `uri.scheme.startsWith("http")`
/// (:435 — VERBATIM "http", PREFIX semantics). The host seam
/// extracts the URI facts (presence + scheme string); the nsIURI
/// object stays host-side. QUIRKS (recorded, not mirrored-away):
/// startsWith is PREFIX-not-word ("httpsfoo" is TRUE — probe N8)
/// and CASE-SENSITIVE ("HTTP://x" is FALSE — probe N9). Probe
/// b367_probe.js 17/17 (pins N1-N9).
#[must_use]
pub fn can_copy_url(uri_exists: bool, scheme: &str) -> bool {
    // JS :431-433 — if (!uri) { return false; } — the guard never
    // reads the scheme (probe N4).
    if !uri_exists {
        return false;
    }
    // JS :435 — return uri.scheme.startsWith("http"); — VERBATIM
    // "http", prefix semantics (probes N8/N9).
    scheme.starts_with("http")
}

/// Requested effects from original `#updateCopyUrlButton`; no DOM
/// is fabricated. The if/else (:178-182) answers EXACTLY ONE flag
/// (the attribute pair "disabled" VERBATIM :179/:181 — the
/// if/else exclusivity, probe U5); the element lookup
/// (getElementById "zen-copy-url-button" :177) stays host-side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CopyUrlButtonEffects {
    /// JS :179 — aElement.setAttribute("disabled", true).
    pub set_disabled: bool,
    /// JS :181 — aElement.removeAttribute("disabled").
    pub remove_disabled: bool,
}

/// Clean-room port: the copy-URL button updater
/// (`#updateCopyUrlButton(aLocation)`,
/// `src/zen/urlbar/ZenSiteDataPanel.sys.mjs:176-183`, Q3051 —
/// size 8): the delegation `if (!this.#canCopyUrl(aLocation))`
/// (:178 — the call-graph link to Q3064; the port mirrors the
/// chain by taking the SAME aLocation facts and delegating
/// internally) routes to setAttribute "disabled" (:179) OR
/// removeAttribute (:181) — EXACTLY ONE flag answers (the
/// if/else exclusivity — probe U5). The host seam extracts the
/// aLocation facts (presence + scheme); the element lookup
/// ("zen-copy-url-button" :177) stays host-side. Probe
/// b367_probe.js 17/17 (pins U1-U6, W1-W2).
#[must_use]
pub fn update_copy_url_button(uri_exists: bool, scheme: &str) -> CopyUrlButtonEffects {
    // JS :178 — if (!this.#canCopyUrl(aLocation)) { — the
    // delegation (the call-graph link to Q3064).
    if !can_copy_url(uri_exists, scheme) {
        // JS :179 — aElement.setAttribute("disabled", true);
        return CopyUrlButtonEffects {
            set_disabled: true,
            remove_disabled: false,
        };
    }
    // JS :181 — aElement.removeAttribute("disabled");
    CopyUrlButtonEffects {
        set_disabled: false,
        remove_disabled: true,
    }
}
