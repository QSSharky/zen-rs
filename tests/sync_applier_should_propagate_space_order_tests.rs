/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::should_propagate_space_order;

#[test]
fn test_propagate() {
    assert!(should_propagate_space_order(true, 2, 2));
}

#[test]
fn test_no_propagate() {
    assert!(!should_propagate_space_order(false, 2, 2));
    assert!(!should_propagate_space_order(true, 1, 2));
}
