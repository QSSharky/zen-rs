/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_relative_order_advance_prev;

#[test]
fn test_advance() {
    assert_eq!(apply_relative_order_advance_prev(3), Some(3));
    assert_eq!(
        apply_relative_order_advance_prev(usize::MAX),
        Some(usize::MAX)
    );
}

#[test]
fn test_security_inert() {
    let _ = apply_relative_order_advance_prev(0);
}
