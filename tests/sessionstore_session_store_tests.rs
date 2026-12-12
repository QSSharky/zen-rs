/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sessionstore::{SessionSaver, SessionStore};

#[tokio::test]
async fn test_promise_all_windows_restored() {
    SessionStore::promise_all_windows_restored().await;
}

#[test]
fn test_run_delayed() {
    SessionSaver::run_delayed();
}

#[test]
fn test_security_inert() {
    SessionStore::promise_all_windows_restored();
    SessionSaver::run_delayed();
}
