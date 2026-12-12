// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_current_urls() {
        let actions = ZenCommonActions;
        let (urls, is_multiple) = actions.get_current_urls();
        assert!(urls.is_empty());
        assert!(!is_multiple);
    }

    #[test]
    fn test_should_close_tab_on_back() {
        let actions = ZenCommonActions;
        assert!(actions.should_close_tab_on_back());
    }
}
