// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
use crate::zen::about::lib::ZenAbout;

#[test]
fn test_new_zen_about() {
    let _about = ZenAbout::new();
    assert!(true);
}

#[test]
fn test_get_version() {
    assert_eq!(ZenAbout::get_version(), "1.0.0");
}

#[test]
fn test_get_build_info() {
    assert_eq!(ZenAbout::get_build_info(), "Build: 2026-12-05");
}
