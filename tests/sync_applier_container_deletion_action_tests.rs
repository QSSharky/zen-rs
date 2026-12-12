/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::container_deletion_action;

#[test]
fn test_remove() {
    assert_eq!(container_deletion_action(Some(1), true), "remove");
}

#[test]
fn test_rest() {
    assert_eq!(container_deletion_action(None, true), "rest");
    assert_eq!(container_deletion_action(Some(1), false), "rest");
}
