/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::split_view::ZenViewSplitter;

// Unit: no data -> None
#[test]
fn test_existing_split_tab_none() {
    let s = ZenViewSplitter::new();
    assert_eq!(s.existing_split_tab(&["a".into(), "b".into()]), None);
}

// Unit: finds tab already in a split
#[test]
fn test_existing_split_tab_found() {
    let mut s = ZenViewSplitter::new();
    s.split_tabs(vec!["a".into(), "b".into()], None, 0);
    assert_eq!(
        s.existing_split_tab(&["a".into(), "c".into()]),
        Some("a".into())
    );
}

// Unit: returns first in `tabs` order, not `_data` order
#[test]
fn test_existing_split_tab_first_in_tabs() {
    let mut s = ZenViewSplitter::new();
    s.split_tabs(vec!["a".into(), "b".into()], None, 0);
    s.split_tabs(vec!["c".into(), "d".into()], None, 0);
    assert_eq!(
        s.existing_split_tab(&["d".into(), "a".into()]),
        Some("d".into())
    );
}

// Edge: empty tabs
#[test]
fn test_existing_split_tab_empty() {
    let s = ZenViewSplitter::new();
    assert_eq!(s.existing_split_tab(&[]), None);
}

// Security inert payloads
#[test]
fn test_existing_split_tab_security_inert() {
    let mut s = ZenViewSplitter::new();
    s.split_tabs(
        vec![
            "<script>alert(1)</script>".into(),
            "javascript:alert(1)".into(),
        ],
        None,
        0,
    );
    // no execution
    assert!(s
        .existing_split_tab(&["<script>alert(1)</script>".into()])
        .is_some());
    assert_eq!(s.existing_split_tab(&["nope\0".into()]), None);
}
