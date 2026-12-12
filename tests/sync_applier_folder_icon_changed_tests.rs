/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::{folder_icon_changed, folder_parent_changed};

#[test]
fn test_icon_changed() {
    assert!(folder_icon_changed(None, Some("i")));
    assert!(!folder_icon_changed(Some("i"), Some("i")));
    assert!(folder_icon_changed(Some("a"), Some("b")));
    assert!(!folder_icon_changed(None, None));
}

#[test]
fn test_parent_changed() {
    assert!(folder_parent_changed(None, Some("p")));
    assert!(!folder_parent_changed(Some("p"), Some("p")));
}

#[test]
fn test_security_inert() {
    let _ = folder_icon_changed(Some("<script>alert(1)</script>"), Some("; rm -rf /"));
}
