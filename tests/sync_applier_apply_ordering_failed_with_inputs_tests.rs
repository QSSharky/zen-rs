/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_ordering_failed_with_inputs;

#[test]
fn test_failed() {
    let mut f = vec![];
    apply_ordering_failed_with_inputs(&["a".into()], &mut f, "rec", "e");
    assert_eq!(f, vec!["rec"]);
}

#[test]
fn test_security_inert() {
    let mut f = vec![];
    apply_ordering_failed_with_inputs(
        &["<script>alert(1)</script>".into()],
        &mut f,
        "x",
        "; rm -rf /",
    );
}
