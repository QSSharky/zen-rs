/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_tab_update_core;

#[test]
fn test_promote_essential() {
    let r = apply_tab_update_core(true, false, false, None, true, None, None, None);
    assert!(r.promote_essential);
    assert!(!r.pin);
}

#[test]
fn test_demote_essential() {
    let r = apply_tab_update_core(false, true, false, None, true, None, None, None);
    assert!(r.demote_essential);
}

#[test]
fn test_essential_return() {
    let r = apply_tab_update_core(true, true, false, Some(false), false, None, None, None);
    assert!(r.return_early);
    assert!(!r.unpin);
}

#[test]
fn test_in_split_return() {
    let r = apply_tab_update_core(false, false, true, Some(false), true, None, None, None);
    assert!(r.return_early);
    assert!(!r.unpin);
}

#[test]
fn test_pin_unpin() {
    assert!(apply_tab_update_core(false, false, false, Some(true), false, None, None, None).pin);
    assert!(apply_tab_update_core(false, false, false, Some(false), true, None, None, None).unpin);
}

#[test]
fn test_move_workspace_only_without_folder() {
    assert!(
        apply_tab_update_core(false, false, false, None, true, None, Some("ws"), None)
            .move_to_workspace
    );
    assert!(
        !apply_tab_update_core(false, false, false, None, true, Some("f"), Some("ws"), None)
            .move_to_workspace
    );
}

#[test]
fn test_security_inert() {
    let _ = apply_tab_update_core(
        false,
        false,
        false,
        None,
        true,
        Some("<script>alert(1)</script>"),
        Some("; rm -rf /"),
        None,
    );
}
