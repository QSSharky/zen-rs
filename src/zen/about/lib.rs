// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub struct ZenAbout;

impl ZenAbout {
    pub fn new() -> Self {
        Self
    }

    pub fn get_version() -> String {
        "1.0.0".to_string()
    }

    pub fn get_build_info() -> String {
        "Build: 2026-12-05".to_string()
    }
}
