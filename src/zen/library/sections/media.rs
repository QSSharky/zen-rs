// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub struct ZenLibraryMediaSection {
    pub id: String,
    pub label: String,
}

impl ZenLibraryMediaSection {
    pub fn new() -> Self {
        Self {
            id: "media".to_string(),
            label: "library-media-section-title".to_string(),
        }
    }

    pub fn render(&self, library: &crate::zen::library::ZenLibrary) -> String {
        format!("<zen-library-media-section data-section=\"{}\" .library=\"{}\"></zen-library-media-section>", self.id, library.id)
    }
}

// --- Q1630: searchPlaceholderL10nId (ZenLibraryMediaSection.mjs:104) ---

/// Clean-room port: the media-section search-placeholder l10n id
/// (`get searchPlaceholderL10nId()`, `src/zen/library/sections/ZenLibraryMediaSection.mjs:104-106`,
/// Q1630 — size 3). ZERO-SEAM literal getter: the body IS the
/// literal «library-media-search-placeholder» — port-owned
/// VERBATIM (probe L1); no host state, no arguments (probe L4);
/// PURE (probe P-L). FAMILY: the third of the THREE pairwise-
/// DISTINCT same-name placeholders (downloads Q1531 + search
/// Q1657 — their own binaries; probe L3 — the B168 lesson).
#[must_use]
pub fn search_placeholder_l10n_id() -> String {
    // JS: return "library-media-search-placeholder";
    "library-media-search-placeholder".to_string()
}

// --- Q1635: get #enabled (ZenLibraryMediaSection.mjs:147) ---

/// The observed media-section enabled pref key — SHARED with the
/// Q1636 `enable` setter direction below (the ONE literal source —
/// the B173 PREF_NAME-sharing precedent; dots NOT underscores —
/// probe P-T2). Module-private: both directions live in THIS
/// module, so no cross-module sharing is needed.
const ENABLED_PREF: &str = "zen.library.media.enabled";

/// Clean-room port: the media-section enabled getter
/// (`get #enabled()`, `src/zen/library/sections/ZenLibraryMediaSection.mjs:147-149`,
/// Q1635 — size 3). ONE hop: `Services.prefs.getBoolPref(ENABLED_PREF, false)`
/// — the dotted key + the default `false` are port-owned literals
/// (probe E1/E5); the host answer passes back VERBATIM (probe E2 —
/// no coercion, no clamping). The leading-`#` private convention
/// is DROPPED by the port (the `_isOwner` B171 precedent). FAMILY:
/// the Q1636 `enable` setter direction in THIS module writes the
/// SAME key literal (probe E4 round-trip); the unrelated
/// `share::enabled` port (Q2304/Q2994's home) is a DIFFERENT
/// position — the parent level keeps `zen::enabled` bound to
/// share via the B176 explicit glob-shadow (zen/mod.rs NOTE).
#[must_use]
pub fn enabled(get_bool_pref: impl FnOnce(&str, bool) -> bool) -> bool {
    // JS: return Services.prefs.getBoolPref(ENABLED_PREF, false);
    get_bool_pref(ENABLED_PREF, false)
}

// --- Q1636: #enable (ZenLibraryMediaSection.mjs:151) ---

/// Clean-room port: the media-section enable setter
/// (`#enable()`, `src/zen/library/sections/ZenLibraryMediaSection.mjs:151-153`,
/// Q1636 — size 3). ONE hop: `Services.prefs.setBoolPref(ENABLED_PREF, true)`
/// — the SAME shared key literal (the module-private const above —
/// one source, structural sharing) with the value `true` VERBATIM
/// (probe E3 — no arguments, NO return: the JS expression evaluates
/// to undefined → `()`); the round-trip enable→enabled answers
/// true (probe E4).
pub fn enable(set_bool_pref: impl FnOnce(&str, bool)) {
    // JS: Services.prefs.setBoolPref(ENABLED_PREF, true);
    set_bool_pref(ENABLED_PREF, true);
}

// --- Q1631: filterTitleL10nId (ZenLibraryMediaSection.mjs:108) ---

/// Clean-room port: the media-section filter-title l10n id
/// (`get filterTitleL10nId()`,
/// `src/zen/library/sections/ZenLibraryMediaSection.mjs:108-110`,
/// Q1631 — size 3). ZERO-SEAM literal getter: the body IS the
/// literal «library-media-filter-title» — port-owned VERBATIM
/// (probe L2); no host state, no arguments (probe L4); PURE.
/// FAMILY: the filter-title set (the B168/B173 lesson —
/// pairwise-DISTINCT literals, probe L3): the downloads Q1469
/// («library-downloads-filter-title»), the history Q1598
/// («library-history-filter-title»), the search port, this media
/// one — their own binaries; the sections-level glob re-export is
/// NOT touched (the canonical name already lives in the downloads
/// module — the full module path is the reached one, the
/// B169/B173/B174 precedent).
#[must_use]
pub fn filter_title_l10n_id() -> String {
    // JS: return "library-media-filter-title";
    "library-media-filter-title".to_string()
}

// --- Q1633: onFiltersChanged (ZenLibraryMediaSection.mjs:128) ---

/// Clean-room port: the media-section filters-changed handler
/// (`onFiltersChanged()`,
/// `src/zen/library/sections/ZenLibraryMediaSection.mjs:128-130`,
/// Q1633 — size 3): `this.requestUpdate();` — ONE render-schedule
/// dispatch per filters change, NO return value (probe P3 — the JS
/// expression evaluates to undefined → `()`). The `requestUpdate`
/// member belongs to the MozLitElement base (host-side render
/// scheduling); injected as the seam (the B177 `on_download_changed`
/// precedent). SHAPE-TWIN of the boosts search-changed handler
/// (Q1513 — dispatch-only; probe twin pin). FAMILY: the
/// on_filters_changed collision set — the base empty hook (Q1662 —
/// `search.rs`), the downloads limit-reset variant (Q1535 — B190),
/// this media dispatch-only variant, the history complex override
/// (Q1603 — recorded, not modelled); the sections-level glob
/// re-export stays the base hook (the B174/B189/B190 explicit-
/// shadow convention — UNCHANGED).
pub fn on_filters_changed(request_update: &dyn Fn()) {
    // JS: this.requestUpdate();
    request_update();
}
