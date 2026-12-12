/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::delete_tabs_core;

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn test_remove_existing() {
    let r = delete_tabs_core(&s(&["a"]), &s(&["a"]), &[], &[]);
    assert!(r[0].remove_tab);
}

#[test]
fn test_missing() {
    let r = delete_tabs_core(&s(&["nope"]), &s(&["a"]), &[], &[]);
    assert!(!r[0].remove_tab);
}

#[test]
fn test_essential_in_split() {
    let r = delete_tabs_core(&s(&["a"]), &s(&["a"]), &s(&["a"]), &s(&["a"]));
    assert!(r[0].was_essential);
    assert!(r[0].in_split);
}

#[test]
fn test_security_inert() {
    let _ = delete_tabs_core(
        &s(&["<script>alert(1)</script>"]),
        &s(&["; rm -rf /"]),
        &[],
        &[],
    );
}
