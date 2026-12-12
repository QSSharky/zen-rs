/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::delete_splits_core;

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn test_find() {
    assert_eq!(delete_splits_core(&s(&["a", "b"]), &s(&["a"])), vec![0]);
}

#[test]
fn test_missing() {
    assert!(delete_splits_core(&s(&["a"]), &s(&["nope"])).is_empty());
}

#[test]
fn test_sorted_desc() {
    let r = delete_splits_core(&s(&["a", "b", "c"]), &s(&["a", "c"]));
    assert_eq!(r, vec![2, 0]);
}

#[test]
fn test_security_inert() {
    let _ = delete_splits_core(&s(&["<script>alert(1)</script>"]), &s(&["; rm -rf /"]));
}
