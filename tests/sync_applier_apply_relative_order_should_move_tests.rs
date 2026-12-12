/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_relative_order_should_move;

#[test]
fn test_move() {
    assert!(apply_relative_order_should_move(
        true,
        Some("p"),
        Some("p"),
        2
    ));
}

#[test]
fn test_no_prev() {
    assert!(!apply_relative_order_should_move(
        false,
        Some("p"),
        Some("p"),
        2
    ));
}

#[test]
fn test_no_parent() {
    assert!(!apply_relative_order_should_move(true, None, Some("p"), 2));
}

#[test]
fn test_no_preceding() {
    assert!(!apply_relative_order_should_move(
        true,
        Some("p"),
        Some("p"),
        1
    ));
}

#[test]
fn test_security_inert() {
    let _ = apply_relative_order_should_move(
        true,
        Some("<script>alert(1)</script>"),
        Some("; rm -rf /"),
        u32::MAX,
    );
}
