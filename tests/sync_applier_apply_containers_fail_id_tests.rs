/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_containers_fail_id;

#[test]
fn test_fail_id() {
    assert_eq!(apply_containers_fail_id("c1", "e"), "c1");
}

#[test]
fn test_security_inert() {
    assert_eq!(
        apply_containers_fail_id("<script>alert(1)</script>", "x"),
        "<script>alert(1)</script>"
    );
}
