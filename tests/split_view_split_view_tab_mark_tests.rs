/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::split_view::{split_view_tab_mark, ZenViewSplitter};

#[test]
fn test_mark() {
    let mut s = ZenViewSplitter::new();
    split_view_tab_mark(&mut s, "a", true);
    assert!(s.split_view_tabs.contains("a"));
    split_view_tab_mark(&mut s, "a", false);
    assert!(s.split_view_tabs.is_empty());
}

#[test]
fn test_security_inert() {
    let mut s = ZenViewSplitter::new();
    split_view_tab_mark(&mut s, "<script>alert(1)</script>", true);
}
