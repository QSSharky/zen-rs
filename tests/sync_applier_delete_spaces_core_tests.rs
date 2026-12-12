/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::delete_spaces_core;

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn test_remove_if_exists_len_gt1_confirmed() {
    assert!(delete_spaces_core(&s(&["u"]), &s(&["u", "v"]), |_| true)[0].remove_workspace);
}

#[test]
fn test_skip_missing() {
    assert!(!delete_spaces_core(&s(&["nope"]), &s(&["u", "v"]), |_| true)[0].remove_workspace);
}

#[test]
fn test_skip_last_space() {
    assert!(!delete_spaces_core(&s(&["u"]), &s(&["u"]), |_| true)[0].remove_workspace);
}

#[test]
fn test_skip_not_confirmed() {
    assert!(!delete_spaces_core(&s(&["u"]), &s(&["u", "v"]), |_| false)[0].remove_workspace);
}

#[test]
fn test_security_inert() {
    let _ = delete_spaces_core(
        &s(&["<script>alert(1)</script>"]),
        &s(&["; rm -rf /", "x"]),
        |_| true,
    );
}
