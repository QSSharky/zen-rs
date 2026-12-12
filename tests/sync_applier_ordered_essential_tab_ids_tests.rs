/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::ordered_essential_tab_ids;
use serde_json::json;

#[test]
fn test_filter_len_gt_1() {
    let v = json!({"a":["x","y"],"b":["x"],"c":[]});
    let out = ordered_essential_tab_ids(&v);
    assert_eq!(out, vec![vec!["x", "y"]]);
}

#[test]
fn test_empty() {
    assert!(ordered_essential_tab_ids(&json!({})).is_empty());
}

#[test]
fn test_security_inert() {
    let v = json!({"<script>alert(1)</script>":["javascript:alert(1)","x"]});
    let _ = ordered_essential_tab_ids(&v); // no execution
}
