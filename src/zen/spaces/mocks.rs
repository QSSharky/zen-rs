// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
// Mocking external dependencies for now
pub struct AppConstants;
impl AppConstants {
    pub fn platform() -> &'static str {
        "linux"
    }
}

pub struct WindowUtils;
impl WindowUtils {
    pub fn get_bounds_without_flushing(element: &str) -> (i32, i32, i32, i32) {
        (1000, 1000, 1000, 1000) // Mocked values
    }
}

pub struct ZenUIManager;
impl ZenUIManager {
    pub fn update_tabs_toolbar(event: bool) {
        println!("Updating tabs toolbar: {}", event);
    }
}

pub struct ZenPinnedTabManager;
impl ZenPinnedTabManager {
    pub fn expanded_sidebar_mode() -> bool {
        false
    }
}

pub mod mocks {
    pub use super::*;
}
