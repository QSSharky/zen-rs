// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub struct ZenCommonActions;

impl ZenCommonActions {
    pub fn get_current_urls(&self) -> (Vec<UrlInfo>, bool) {
        // Mocked
        (vec![], false)
    }

    pub fn copy_current_url_to_clipboard(&self) {
        // Mocked
    }

    pub fn copy_current_url_as_markdown_to_clipboard(&self) {
        // Mocked
    }

    pub fn throttle<F, Args>(&self, f: F, delay: u64) -> impl Fn(Args)
    where
        F: Fn(Args),
        Args: Clone,
    {
        // Mocked
        move |_| {}
    }

    pub fn should_close_tab_on_back(&self) -> bool {
        // Mocked
        true
    }
}

#[derive(Debug, Clone)]
pub struct UrlInfo {
    pub uri: String,
    pub title: String,
}
