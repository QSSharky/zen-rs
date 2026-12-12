/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_relative_order_should_move_check;

#[test]
fn test_check() {
    assert!(apply_relative_order_should_move_check(
        true,
        Some("p"),
        Some("p"),
        2
    ));
    assert!(!apply_relative_order_should_move_check(
        true,
        None,
        Some("p"),
        2
    ));
    assert!(!apply_relative_order_should_move_check(
        false,
        Some("p"),
        Some("p"),
        2
    ));
}

#[test]
fn test_security_inert() {
    let _ = apply_relative_order_should_move_check(
        true,
        Some("<script>alert(1)</script>"),
        Some("x"),
        u32::MAX,
    );
}
