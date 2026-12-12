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
