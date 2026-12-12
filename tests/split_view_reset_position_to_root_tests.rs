/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::split_view::nodes::{reset_position_to_root, Node, ZenViewSplitterNodes};

#[test]
fn test_reset() {
    let mut n = ZenViewSplitterNodes::new();
    let i = n.add_leaf("x".into(), 50.0);
    n.apply_grid_layout(i);
    reset_position_to_root(&mut n.nodes, i);
    let p = n.nodes[i].position_to_root();
    assert_eq!(p.top, 0.0);
}

#[test]
fn test_oob() {
    let mut n = ZenViewSplitterNodes::new();
    reset_position_to_root(&mut n.nodes, 999);
} // no panic

#[test]
fn test_security_inert() {
    let mut n = ZenViewSplitterNodes::new();
    n.add_leaf("<script>alert(1)</script>".into(), 50.0);
    reset_position_to_root(&mut n.nodes, 0);
}
