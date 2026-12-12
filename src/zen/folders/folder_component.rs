// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub struct ZenFolderComponent {
    pub markup: String,
    pub raw_icon: String,
    pub label_element: String,
}

impl ZenFolderComponent {
    pub fn new() -> Self {
        Self {
            markup: String::new(),
            raw_icon: String::new(),
            label_element: String::new(),
        }
    }

    pub fn on_rename_finished(&self) {
        println!("Rename finished");
        // To be implemented
    }
}
