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
