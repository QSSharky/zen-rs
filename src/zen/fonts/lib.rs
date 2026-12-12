// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub struct ZenFonts;

impl ZenFonts {
    pub fn new() -> Self {
        Self {}
    }

    pub fn get_font_family(&self, _font_name: &str) -> String {
        // Mocked
        "Sans-Serif".to_string()
    }
}
