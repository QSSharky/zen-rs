/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_relative_order_moves_pairs;

#[test]
fn test_pairs() {
    assert_eq!(
        apply_relative_order_moves_pairs(&[true, true], &[true, true], &[false, true]),
        vec![(0, 1)]
    );
}

#[test]
fn test_security_inert() {
    let _ = apply_relative_order_moves_pairs(&[true, true], &[true, true], &[false, true]);
}
