/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::model::ContextualIdentityService;

#[test]
fn test_create_get() {
    let s = ContextualIdentityService::default();
    let id = s.create("W", "briefcase", "orange");
    assert_eq!(id.name, "W");
    assert!(s.get_public_identity_from_id(id.user_context_id).is_some());
    assert_eq!(s.get_public_identities().len(), 1);
}

#[test]
fn test_update_remove() {
    let s = ContextualIdentityService::default();
    let id = s.create("W", "i", "c");
    s.update(id.user_context_id, "X", "j", "d");
    assert_eq!(
        s.get_public_identity_from_id(id.user_context_id)
            .unwrap()
            .name,
        "X"
    );
    s.remove(id.user_context_id);
    assert!(s.get_public_identities().is_empty());
}

#[test]
fn test_format_context_label() {
    assert_eq!(
        ContextualIdentityService::default().format_context_label("x"),
        "x"
    );
}

#[test]
fn test_security_inert() {
    let s = ContextualIdentityService::default();
    s.create("<script>alert(1)</script>", "; rm -rf /", "x");
}
