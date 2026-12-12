/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_folder_membership_core;

#[test]
fn test_noop_same() {
    assert!(apply_folder_membership_core(Some("f"), Some("f"), true).noop);
    assert!(apply_folder_membership_core(None, None, false).noop);
}

#[test]
fn test_add_to_folder() {
    assert!(apply_folder_membership_core(None, Some("f"), true).add_to_folder);
}

#[test]
fn test_add_not_zen_folder() {
    assert!(!apply_folder_membership_core(None, Some("f"), false).add_to_folder);
}

#[test]
fn test_ungroup() {
    assert!(apply_folder_membership_core(Some("f"), None, false).ungroup);
}

#[test]
fn test_security_inert() {
    let _ =
        apply_folder_membership_core(Some("<script>alert(1)</script>"), Some("; rm -rf /"), true);
}
