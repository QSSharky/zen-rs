/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::DOCUMENT_POSITION_PRECEDING;

#[test]
fn test_const() {
    assert_eq!(DOCUMENT_POSITION_PRECEDING, 2);
}

#[test]
fn test_security_inert() {
    let _ = DOCUMENT_POSITION_PRECEDING;
}
