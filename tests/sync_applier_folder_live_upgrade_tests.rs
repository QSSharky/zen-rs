/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::folder_live_upgrade;

#[test]
fn test_upgrade() {
    assert!(folder_live_upgrade(false, true));
    assert!(!folder_live_upgrade(true, true));
    assert!(!folder_live_upgrade(false, false));
}

#[test]
fn test_security_inert() {
    let _ = folder_live_upgrade(false, true);
}
