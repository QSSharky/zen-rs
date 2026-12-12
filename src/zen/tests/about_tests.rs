// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#[cfg(test)]
mod tests {
    use crate::zen::about::ZenAboutDialog;

    #[test]
    fn test_about_dialog_new() {
        let dialog = ZenAboutDialog::new();
        assert_eq!(dialog.version, "1.0.0");
    }

    #[test]
    fn test_is_rolling_version() {
        assert!(ZenAboutDialog::is_rolling_version("1.0.0-t"));
        assert!(!ZenAboutDialog::is_rolling_version("1.0.0"));
    }

    #[test]
    fn test_build_date() {
        assert_eq!(ZenAboutDialog::build_date("20230101"), "2023-01-01");
        assert_eq!(ZenAboutDialog::build_date("invalid"), "2026-12-05");
    }

    #[test]
    fn test_get_build_info() {
        let dialog = ZenAboutDialog::new();
        assert_eq!(dialog.get_build_info(), "ZenBrowser 1.0.0 (x86-64)\nFirefox 1.0.0\nBuild ID 20261205120000\nLinux 6.1.0");
    }
}
