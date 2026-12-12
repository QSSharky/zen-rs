/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_ordering;
use serde_json::json;

#[test]
fn test_apply_ordering() {
    let (inputs, spaces, _e, _c, _p, failed) = apply_ordering(
        &["s".into()],
        &["f".into()],
        Some(&json!({"spaces":["s","x"],"essentials":{"k":["a","b"]}})),
        &["s".into(), "x".into()],
    );
    assert_eq!(inputs, vec!["s", "f"]);
    assert!(!spaces.is_empty());
    assert!(failed.is_empty());
}

#[test]
fn test_no_layout() {
    let (_i, spaces, _e, changed, propagate, _f) = apply_ordering(&[], &[], None, &["a".into()]);
    assert_eq!(spaces, vec!["a"]);
    assert!(!changed);
    assert!(!propagate);
}

#[test]
fn test_security_inert() {
    let _ = apply_ordering(
        &["<script>alert(1)</script>".into()],
        &["; rm -rf /".into()],
        None,
        &[],
    );
}
