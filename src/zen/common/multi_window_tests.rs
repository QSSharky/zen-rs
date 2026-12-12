// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_browsers() {
        let browsers = ZenMultiWindowFeature::get_browsers();
        assert!(!browsers.is_empty());
    }

    #[test]
    fn test_get_current_browser() {
        let current = ZenMultiWindowFeature::get_current_browser();
        assert_eq!(current, "browser_1");
    }

    #[test]
    fn test_is_active_window() {
        let feature = ZenMultiWindowFeature::new();
        assert!(feature.is_active_window("browser_1"));
        assert!(!feature.is_active_window("browser_2"));
    }

    #[test]
    fn test_window_is_active() {
        let feature = ZenMultiWindowFeature::new();
        assert!(feature.window_is_active("browser_1"));
        assert!(!feature.window_is_active("browser_2"));
    }
}
