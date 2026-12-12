/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_relative_order_after_prev;

#[test]
fn test_after_prev() {
    assert_eq!(apply_relative_order_after_prev((1, 2)), (1, 2));
}

#[test]
fn test_security_inert() {
    let _ = apply_relative_order_after_prev((usize::MAX, usize::MAX));
}
