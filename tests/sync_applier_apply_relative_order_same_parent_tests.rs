/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_relative_order_same_parent;

#[test]
fn test_same() {
    assert!(apply_relative_order_same_parent(Some("p"), Some("p")));
    assert!(!apply_relative_order_same_parent(None, Some("p")));
    assert!(!apply_relative_order_same_parent(Some("p"), None));
    assert!(!apply_relative_order_same_parent(None, None));
}

#[test]
fn test_security_inert() {
    let _ = apply_relative_order_same_parent(Some("<script>alert(1)</script>"), Some("; rm -rf /"));
}
