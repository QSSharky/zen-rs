// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
use super::*;
use crate::ZenUrlbarController;

#[test]
fn test_new_urlbar_controller() {
    let _controller = ZenUrlbarController::new();
    assert!(true);
}

#[test]
fn test_handle_new_tab() {
    let mut controller = ZenUrlbarController::new();
    assert!(!controller.handle_new_tab(true, true, "tab", false));
}
