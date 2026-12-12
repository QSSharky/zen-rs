/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::register_container_guid_call;

#[test]
fn test_register() {
    assert_eq!(register_container_guid_call("g", 3), ("g".into(), 3));
}

#[test]
fn test_security_inert() {
    assert_eq!(
        register_container_guid_call("<script>alert(1)</script>", u64::MAX),
        ("<script>alert(1)</script>".into(), u64::MAX)
    );
}
