/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::partition_container_deletions;

#[test]
fn test_partition() {
    let keys = vec!["a".into(), "nope".into(), "b".into()];
    let (removed, rest) = partition_container_deletions(&keys, |k| match k {
        "a" | "b" => Some(1),
        _ => None,
    });
    assert_eq!(removed, vec!["a", "b"]);
    assert_eq!(rest, vec!["nope"]);
}

#[test]
fn test_security_inert() {
    let keys = vec!["<script>alert(1)</script>".into()];
    let _ = partition_container_deletions(&keys, |_| None); // no execution
}
