/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::{changed_space_order, ordered_space_uuids};

// Unit reorder
#[test]
fn test_ordered_space_uuids_reorder() {
    let cur = vec!["a".into(), "b".into(), "c".into()];
    let data = vec!["c".into(), "a".into(), "b".into()];
    assert_eq!(ordered_space_uuids(&cur, &data), vec!["c", "a", "b"]);
}

// Unit append missing current
#[test]
fn test_ordered_space_uuids_append() {
    let cur = vec!["a".into(), "b".into(), "c".into()];
    let data = vec!["a".into()];
    assert_eq!(ordered_space_uuids(&cur, &data), vec!["a", "b", "c"]);
}

// Unit unknown uuid filtered (`.filter(Boolean)`)
#[test]
fn test_ordered_space_uuids_filter_unknown() {
    let cur = vec!["a".into(), "b".into()];
    let data = vec!["a".into(), "nope".into(), "b".into()];
    assert_eq!(ordered_space_uuids(&cur, &data), vec!["a", "b"]);
}

// changed order
#[test]
fn test_changed_space_order() {
    assert!(changed_space_order(
        &["a".into(), "b".into()],
        &["b".into(), "a".into()]
    ));
    assert!(!changed_space_order(
        &["a".into(), "b".into()],
        &["a".into(), "b".into()]
    ));
}

// Security inert payloads
#[test]
fn test_ordered_space_uuids_security_inert() {
    let cur = vec![
        "<script>alert(1)</script>".into(),
        "javascript:alert(1)".into(),
    ];
    let data = vec![
        "javascript:alert(1)".into(),
        "<script>alert(1)</script>".into(),
    ];
    let _ = ordered_space_uuids(&cur, &data); // no execution/panic
    let _ = ordered_space_uuids(&["a\0".into()], &["a\0".into()]);
}
