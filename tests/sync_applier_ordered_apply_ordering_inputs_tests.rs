/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::ordered_apply_ordering_inputs;

#[test]
fn test_spaces_then_folders() {
    assert_eq!(
        ordered_apply_ordering_inputs(&["s".into()], &["f".into()]),
        vec!["s", "f"]
    );
}

#[test]
fn test_empty() {
    assert!(ordered_apply_ordering_inputs(&[], &[]).is_empty());
}

#[test]
fn test_security_inert() {
    let _ = ordered_apply_ordering_inputs(
        &["<script>alert(1)</script>".into()],
        &["; rm -rf /".into()],
    );
}
