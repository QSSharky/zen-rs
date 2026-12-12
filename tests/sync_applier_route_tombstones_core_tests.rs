/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::route_tombstones_core;

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn test_route() {
    let keys = s(&["tab", "folder", "split", "space", "nope"]);
    let r = route_tombstones_core(
        &keys,
        &s(&["tab"]),
        &s(&["folder"]),
        &s(&["split"]),
        &s(&["space"]),
    );
    assert_eq!(r.tabs, s(&["tab"]));
    assert_eq!(r.folders, s(&["folder"]));
    assert_eq!(r.splits, s(&["split"]));
    assert_eq!(r.spaces, s(&["space"]));
    assert_eq!(r.unmatched, s(&["nope"]));
}

#[test]
fn test_priority_tab_first() {
    let r = route_tombstones_core(&s(&["x"]), &s(&["x"]), &s(&["x"]), &s(&["x"]), &s(&["x"]));
    assert_eq!(r.tabs.len(), 1);
    assert!(r.folders.is_empty());
}

#[test]
fn test_security_inert() {
    let _ = route_tombstones_core(&s(&["<script>alert(1)</script>"]), &[], &[], &[], &[]);
}
