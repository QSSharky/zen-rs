// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub struct ZenTokens;

impl ZenTokens {
    pub fn new() -> Self {
        Self {}
    }

    pub fn get_token(&self, _key: &str) -> String {
        // Mocked
        "value".to_string()
    }
}
