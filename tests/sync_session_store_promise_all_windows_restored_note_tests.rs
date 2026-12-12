/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sessionstore::SessionStore;

#[test]
fn test_note() {
    assert!(SessionStore::promise_all_windows_restored_note().contains("no-op"));
}

#[test]
fn test_security_inert() {
    let _ = SessionStore::promise_all_windows_restored_note();
}
