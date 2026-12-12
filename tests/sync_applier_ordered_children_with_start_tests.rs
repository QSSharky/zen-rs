/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::ordered_children_with_start;

#[test]
fn test_start_null() {
    assert_eq!(
        ordered_children_with_start(false, false, vec!["a".into()]),
        vec![None, Some("a".into())]
    );
}

#[test]
fn test_start_zen_empty() {
    assert_eq!(
        ordered_children_with_start(true, true, vec!["a".into()]),
        vec![Some("zen-empty-tab".into()), Some("a".into())]
    );
}

#[test]
fn test_security_inert() {
    let _ = ordered_children_with_start(true, true, vec!["<script>alert(1)</script>".into()]);
}
