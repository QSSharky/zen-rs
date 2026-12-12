/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::update_tab_identity_core;

#[test]
fn test_identity_changed() {
    let r = update_tab_identity_core(
        "http://x",
        Some("T"),
        None,
        None,
        Some("http://y"),
        Some("T"),
        None,
        None,
        None,
        false,
        None,
        true,
    );
    assert!(r.identity_changed);
    assert!(r.set_pinned_initial_state);
}

#[test]
fn test_pinned_false_no_set() {
    let r = update_tab_identity_core(
        "http://x",
        None,
        None,
        Some(false),
        None,
        None,
        None,
        None,
        None,
        false,
        None,
        true,
    );
    assert!(!r.set_pinned_initial_state);
}

#[test]
fn test_retarget_unloaded() {
    let r = update_tab_identity_core(
        "http://x",
        None,
        None,
        None,
        Some("http://y"),
        None,
        None,
        None,
        None,
        false,
        None,
        false,
    );
    assert!(r.retarget_unloaded);
}

#[test]
fn test_static_label() {
    let r = update_tab_identity_core(
        "http://x",
        None,
        None,
        None,
        Some("http://x"),
        Some(""),
        None,
        Some("L"),
        Some("X"),
        false,
        None,
        true,
    );
    assert!(r.set_static_label);
    assert_eq!(r.static_label, Some("L".into()));
}

#[test]
fn test_static_icon() {
    let r = update_tab_identity_core(
        "http://x",
        None,
        Some("data:image/png;base64,x"),
        None,
        Some("http://x"),
        Some(""),
        None,
        None,
        None,
        true,
        None,
        false,
    );
    assert!(r.zen_static_icon.is_some());
    assert!(r.set_icon);
}

#[test]
fn test_security_inert() {
    let _ = update_tab_identity_core(
        "<script>alert(1)</script>",
        Some("; rm -rf /"),
        Some("javascript:alert(1)"),
        None,
        None,
        None,
        None,
        Some("<script>x</script>"),
        None,
        false,
        None,
        false,
    );
}
