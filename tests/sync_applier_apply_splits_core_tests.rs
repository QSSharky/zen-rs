/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_splits_core;

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn test_members_filter_valid() {
    let r = apply_splits_core(
        &s(&["a", "nope", "b"]),
        None,
        None,
        false,
        &[],
        &s(&["a", "b"]),
    );
    assert_eq!(r.members, s(&["a", "b"]));
    assert!(r.split);
}

#[test]
fn test_split_len2() {
    assert!(
        apply_splits_core(
            &s(&["a", "b"]),
            Some("grid"),
            None,
            false,
            &[],
            &s(&["a", "b"])
        )
        .split
    );
    assert!(!apply_splits_core(&s(&["a"]), None, None, false, &[], &s(&["a"])).split);
}

#[test]
fn test_remove_not_wanted() {
    let r = apply_splits_core(
        &s(&["a", "b"]),
        None,
        None,
        true,
        &s(&["a", "x"]),
        &s(&["a", "b"]),
    );
    assert_eq!(r.remove_not_wanted, s(&["x"]));
}

#[test]
fn test_security_inert() {
    let _ = apply_splits_core(
        &s(&["<script>alert(1)</script>", "javascript:alert(1)"]),
        Some("; rm -rf /"),
        None,
        false,
        &[],
        &s(&["<script>alert(1)</script>", "javascript:alert(1)"]),
    );
}
