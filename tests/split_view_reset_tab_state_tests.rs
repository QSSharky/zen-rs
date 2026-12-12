/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::split_view::ZenViewSplitter;

#[test]
fn test_reset_tab_state() {
    let mut s = ZenViewSplitter::new();
    s.apply_grid_to_tabs(&["a".into(), "b".into()]);
    s.reset_tab_state("a", true);
    assert!(!s.split_view_tabs.contains("a"));
    assert!(s.split_view_tabs.contains("b"));
}

#[test]
fn test_reset_missing() {
    let mut s = ZenViewSplitter::new();
    s.reset_tab_state("nope", false);
}

#[test]
fn test_security_inert() {
    let mut s = ZenViewSplitter::new();
    s.apply_grid_to_tabs(&["<script>alert(1)</script>".into()]);
    s.reset_tab_state("<script>alert(1)</script>", false);
    assert!(s.split_view_tabs.is_empty());
}
