/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::model::ContextualIdentityService;

#[test]
fn test_note() {
    assert_eq!(
        ContextualIdentityService::get_public_identity_from_id_note(),
        "getPublicIdentityFromId"
    );
}

#[test]
fn test_security_inert() {
    let _ = ContextualIdentityService::get_public_identity_from_id_note();
}
