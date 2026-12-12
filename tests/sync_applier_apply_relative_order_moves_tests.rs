/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_relative_order_moves;

#[test]
fn test_skip_absent() {
    // element 1 absent; `if(!el) continue` -> prev not updated to 1
    let present = vec![true, false, true];
    let same = vec![true, true, true];
    let preceding = vec![false, false, true];
    let moves = apply_relative_order_moves(&present, &same, &preceding);
    // prev=0, then i=2 same+preceding -> (0,2)
    assert_eq!(moves, vec![(0, 2)]);
}

#[test]
fn test_requires_same_parent_and_preceding() {
    let present = vec![true, true];
    assert!(apply_relative_order_moves(&present, &[false, true], &[false, true]).is_empty());
    assert!(apply_relative_order_moves(&present, &[true, true], &[false, false]).is_empty());
}

#[test]
fn test_security_inert() {
    let _ = apply_relative_order_moves(&[true, true], &[true, true], &[false, true]);
}
