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
