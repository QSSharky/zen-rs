/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::ordered_folders_by_depth;

#[test]
fn test_parents_before_children() {
    let f = vec![
        ("child".to_string(), Some("parent".to_string())),
        ("parent".to_string(), None),
    ];
    let ordered = ordered_folders_by_depth(&f);
    assert_eq!(ordered, vec!["parent", "child"]);
}

#[test]
fn test_cycle_guard() {
    let f = vec![
        ("a".to_string(), Some("b".to_string())),
        ("b".to_string(), Some("a".to_string())),
    ];
    let ordered = ordered_folders_by_depth(&f); // no infinite loop
    assert_eq!(ordered.len(), 2);
}

#[test]
fn test_unknown_parent() {
    let f = vec![("a".to_string(), Some("nope".to_string()))];
    assert_eq!(ordered_folders_by_depth(&f), vec!["a"]);
}

#[test]
fn test_security_inert() {
    let _ = ordered_folders_by_depth(&[(
        "<script>alert(1)</script>".to_string(),
        Some("; rm -rf /".to_string()),
    )]);
}
