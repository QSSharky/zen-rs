/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_ordering_core;
use serde_json::json;

#[test]
fn test_apply_ordering_core() {
    let cur = vec!["a".into(), "b".into()];
    let (spaces, essentials) = apply_ordering_core(
        &[],
        Some(&["b".into(), "a".into()]),
        &json!({"k":["x","y"]}),
        &cur,
    );
    assert_eq!(spaces, vec!["b", "a"]);
    assert_eq!(essentials, vec![vec!["x", "y"]]);
}

#[test]
fn test_no_layout_keeps_current() {
    let cur = vec!["a".into(), "b".into()];
    let (spaces, _) = apply_ordering_core(&[], None, &json!({}), &cur);
    assert_eq!(spaces, cur);
}

#[test]
fn test_security_inert() {
    let cur = vec![
        "<script>alert(1)</script>".into(),
        "javascript:alert(1)".into(),
    ];
    let _ = apply_ordering_core(
        &[],
        Some(&[
            "javascript:alert(1)".into(),
            "<script>alert(1)</script>".into(),
        ]),
        &json!({}),
        &cur,
    );
}
