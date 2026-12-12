/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::delete_folders_core;

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn test_delete_zen_folder() {
    assert!(delete_folders_core(&s(&["f"]), &s(&["f"]))[0].delete);
}

#[test]
fn test_skip_not_zen_folder() {
    assert!(!delete_folders_core(&s(&["f"]), &[][..])[0].delete);
    assert!(!delete_folders_core(&s(&["nope"]), &s(&["f"]))[0].delete);
}

#[test]
fn test_security_inert() {
    let _ = delete_folders_core(&s(&["<script>alert(1)</script>"]), &s(&["; rm -rf /"]));
}
