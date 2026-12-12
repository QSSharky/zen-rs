/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::container_apply_action;

#[test]
fn test_update() {
    assert_eq!(container_apply_action(Some(1), true), "update");
}

#[test]
fn test_create() {
    assert_eq!(container_apply_action(Some(1), false), "create");
    assert_eq!(container_apply_action(None, true), "create");
    assert_eq!(container_apply_action(None, false), "create");
}
