/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::split_view::ZenViewSplitter;

fn s() -> ZenViewSplitter {
    let mut s = ZenViewSplitter::new();
    s.split_tabs(vec!["a".into(), "b".into(), "c".into()], None, 0);
    s
}

// Unit: find group when None
#[test]
fn test_remove_tab_find_group() {
    let mut s = s();
    s.remove_tab_from_group("a", None);
    assert!(!s.data[0].tabs.contains(&"a".to_string()));
}

// Unit: explicit group index
#[test]
fn test_remove_tab_explicit() {
    let mut s = s();
    s.remove_tab_from_group("a", Some(0));
    assert_eq!(s.data[0].tabs, vec!["b", "c"]);
}

// Behavioral: len<3 removes group (original `group.tabs.length < 3`)
#[test]
fn test_remove_tab_removes_group() {
    let mut s = ZenViewSplitter::new();
    s.split_tabs(vec!["a".into(), "b".into()], None, 0);
    s.remove_tab_from_group("a", Some(0));
    assert!(s.data.is_empty());
}

// Edge: missing tab no-op
#[test]
fn test_remove_tab_missing() {
    let mut s = s();
    s.remove_tab_from_group("nope", None);
    assert_eq!(s.data[0].tabs.len(), 3);
}

// Security: oob no panic; inert payload
#[test]
fn test_remove_tab_security() {
    let mut s = s();
    s.remove_tab_from_group("<script>alert(1)</script>", Some(999)); // no panic
    s.remove_tab_from_group("a\0", Some(usize::MAX)); // no panic
    assert_eq!(s.data[0].tabs.len(), 3);
}
