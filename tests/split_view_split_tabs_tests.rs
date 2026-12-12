/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::split_view::{filter_split_tabs, ZenViewSplitter};

// Unit: split_tabs creates data with grid default
#[test]
fn test_split_tabs_default_grid() {
    let mut s = ZenViewSplitter::new();
    let d = s.split_tabs(vec!["a".into(), "b".into()], None, 0).unwrap();
    assert_eq!(d.grid_type, "grid");
    assert_eq!(d.tabs, vec!["a", "b"]);
    assert_eq!(s.data.len(), 1);
}

// Unit: explicit grid type
#[test]
fn test_split_tabs_vsep() {
    let mut s = ZenViewSplitter::new();
    let d = s
        .split_tabs(vec!["a".into(), "b".into()], Some("vsep".into()), 0)
        .unwrap();
    assert_eq!(d.grid_type, "vsep");
}

// Edge: <2 tabs returns None
#[test]
fn test_split_tabs_too_few() {
    let mut s = ZenViewSplitter::new();
    assert!(s.split_tabs(vec!["a".into()], None, 0).is_none());
    assert!(s.split_tabs(vec![], None, 0).is_none());
    // duplicates reduce to 1
    assert!(s
        .split_tabs(vec!["a".into(), "a".into()], None, 0)
        .is_none());
}

// Edge: can_split false
#[test]
fn test_split_tabs_can_split_false() {
    let mut s = ZenViewSplitter::new();
    s.can_split = false;
    assert!(s
        .split_tabs(vec!["a".into(), "b".into()], None, 0)
        .is_none());
}

// Unit filter_split_tabs
#[test]
fn test_filter_split_tabs() {
    let out = filter_split_tabs(
        vec![
            "a".into(),
            "".into(),
            "a".into(),
            "zen-empty-tab".into(),
            "b".into(),
        ],
        8,
    );
    assert_eq!(out, vec!["a", "b"]);
}

// Edge max_tabs cap
#[test]
fn test_filter_split_tabs_max() {
    let out = filter_split_tabs(vec!["1".into(), "2".into(), "3".into()], 2);
    assert_eq!(out, vec!["1", "2"]);
}

// Security inert payloads
#[test]
fn test_split_tabs_security_inert() {
    let mut s = ZenViewSplitter::new();
    let d = s
        .split_tabs(
            vec![
                "<script>alert(1)</script>".into(),
                "javascript:alert(1)".into(),
            ],
            None,
            0,
        )
        .unwrap();
    assert_eq!(d.tabs.len(), 2); // no execution
                                 // NUL inert
    let _ = s.split_tabs(vec!["a\0".into(), "b".into()], None, 0);
}
