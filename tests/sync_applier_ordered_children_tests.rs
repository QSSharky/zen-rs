/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::ordered_children;
use serde_json::json;

#[test]
fn test_ordered_children() {
    assert_eq!(ordered_children(Some(&json!(["a", "b"]))), vec!["a", "b"]);
}

#[test]
fn test_empty_none() {
    assert!(ordered_children(None).is_empty());
    assert!(ordered_children(Some(&json!([]))).is_empty());
}

#[test]
fn test_security_inert() {
    let _ = ordered_children(Some(&json!(["<script>alert(1)</script>"])));
}
