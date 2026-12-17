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

/// Clean-room port of the section's shown hook (`:216-218`, Q1691): the original is a single delegation — the hook calls the private width
/// details: archive/FUNCTIONS_modules_B044.md.
pub fn on_shown(update_library_width: impl Fn()) {
    update_library_width();
}

/// Clean-room port of the copy-to-real element lookup (`:705-707`, Q1714): the original returns `this.realElements.get(copy)` — JSDoc
/// details: archive/FUNCTIONS_modules_B044.md.
pub fn real_element_for(real_elements: &HashMap<u64, u64>, copy: u64) -> Option<u64> {
    real_elements.get(&copy).copied()
}

/// Clean-room port of the immediate strip refresh (`:713-715`, Q1715): the original is `this.fillStrips(true)` — JSDoc `:709-712`
/// details: archive/FUNCTIONS_modules_B044.md.
pub fn refresh_strips_now(fill_strips: impl Fn(bool)) {
    fill_strips(true);
}

/// Clean-room port of the plus-button click handler (`:1114-1116`, Q1736): the original is a single delegation — the
/// details: archive/FUNCTIONS_modules_B045.md.
pub fn on_plus_button_click(open_workspace_creation: impl Fn()) {
    open_workspace_creation();
}

// --- B211: the section-internal helper family (ZenLibrarySpacesSection.mjs
// --- :220/:237/:249/:346/:398) — Q1721/Q1723/Q1724/Q1732/Q1735 — five
// --- ports (top-level pub fn; the glob re-export chain sections/mod.rs +
// --- library/mod.rs carries them — no explicit list edit). All five names
// --- free repo-wide (collision scan 0); one definition each in the
// --- original.

/// Clean-room port: the hidden hook (`onHidden()` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:220`,
/// Q1721 — size 5): `window.clearTimeout(this.#sizingTimer);
/// this.library?.removeAttribute("sizing"); this.library?.style
/// .removeProperty("--zen-library-content-width");` — the CLEAR leg
/// runs UNCONDITIONALLY (first); the TWO library legs are guarded by
/// the OPTIONAL CHAIN (`library?.` — None → both skipped; probe P1
/// witness); the attribute name «sizing» + the CSS property
/// «--zen-library-content-width» are VERBATIM (probe P1); the timer
/// handle + the library handle are injected (host-side).
pub fn on_hidden(
    library: Option<u64>,
    clear_timeout: impl FnOnce(),
    remove_attribute: impl FnOnce(u64, &str),
    remove_style_property: impl FnOnce(u64, &str),
) {
    // JS: window.clearTimeout(this.#sizingTimer); — FIRST leg,
    // unconditional (no optional chain here).
    clear_timeout();
    // JS: this.library?.removeAttribute("sizing"); +
    // this.library?.style.removeProperty(...); — the optional-chain
    // guard (probe P1: None → BOTH legs skipped).
    if let Some(library) = library {
        // The attribute name literal is VERBATIM.
        remove_attribute(library, "sizing");
        // The CSS custom-property literal is VERBATIM (the
        // --zen- prefix + the full name).
        remove_style_property(library, "--zen-library-content-width");
    }
}

/// Clean-room port: the library-opening hook (`onLibraryOpening()` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:237`,
/// Q1723 — size 7): `this.#fillStrips(false, null, this
/// .#activeCards()); this.#watchCards();` — the TWO-leg order
/// (fillStrips → watchCards) is port-side (probe P2); the fillStrips
/// arguments «false» + «null» are VERBATIM (the third argument is
/// the resolved active-cards list — injected; the fillStrips default
/// `cards = this.#cards` semantics are host-side); the comment block
/// at :238-240 documents the intent (no code).
pub fn on_library_opening(
    active_cards: Vec<u64>,
    fill_strips: impl FnOnce(bool, Option<u64>, Vec<u64>),
    watch_cards: impl FnOnce(),
) {
    // JS: this.#fillStrips(false, null, this.#activeCards()); —
    // FIRST leg; the rebuild=false + uuids=null literals are
    // VERBATIM (probe P2).
    fill_strips(false, None, active_cards);
    // JS: this.#watchCards(); — SECOND leg.
    watch_cards();
}

/// Clean-room port: the active-cards filter (`#activeCards()` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:249`,
/// Q1724 — size 4): `const active = gZenWorkspaces.activeWorkspace;
/// return this.#cards.filter(card => card.dataset.uuid === active);`
/// — the FILTER + STRICT-EQUALITY logic IS port-side (probe P3:
/// only the uuid === active cards survive; ORDER preserved; case
/// matters — «A» ≠ «a»; no match → empty; leading-`#` dropped
/// (B171)); the cards list + the active workspace are injected
/// (the gZenWorkspaces read is host-side).
pub fn active_cards(cards: &[(u64, String)], active_workspace: &str) -> Vec<u64> {
    // JS: this.#cards.filter(card => card.dataset.uuid === active);
    // — the strict-equality filter (probe P3 corners).
    cards
        .iter()
        .filter(|(_, uuid)| uuid == active_workspace)
        .map(|&(handle, _)| handle)
        .collect()
}

/// Clean-room port: the cards getter (`get #cards()` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:346`,
/// Q1732 — size 3): `return [...this.querySelectorAll
/// (".zen-library-space")];` — the VERBATIM selector literal
/// «.zen-library-space» lives in the port (probe P4); the spread
/// `[...]` is a copy — the host returns a fresh Vec per call (the
/// leading-`get #` dropped per B171).
pub fn cards(query_selector_all: impl FnOnce(&str) -> Vec<u64>) -> Vec<u64> {
    // JS: return [...this.querySelectorAll(".zen-library-space")];
    // — the selector literal is VERBATIM (class selector).
    query_selector_all(".zen-library-space")
}

/// Clean-room port: the strips refresher (`#refreshStrips(uuids = null)` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:398`,
/// Q1735 — size 6): `if (this.#landing) { return; } this.#fillStrips
/// (true, uuids);` — the LANDING GUARD is port-side (probe P5:
/// landing → SILENT — zero legs); the rebuild argument «true» is
/// VERBATIM; the `uuids = null` DEFAULT PARAMETER maps to
/// `Option<u64>` (None = the default; probe P5); the fillStrips
/// THIRD argument (cards) defaults host-side
/// (`cards = this.#cards` — the original's default parameter).
pub fn refresh_strips(
    landing: bool,
    uuids: Option<u64>,
    fill_strips: impl FnOnce(bool, Option<u64>),
) {
    // JS: if (this.#landing) { return; } — the guard (probe P5
    // witness: landing → fill never runs).
    if landing {
        return;
    }
    // JS: this.#fillStrips(true, uuids); — the rebuild=true literal
    // is VERBATIM; the uuids forward (None = default).
    fill_strips(true, uuids);
}
