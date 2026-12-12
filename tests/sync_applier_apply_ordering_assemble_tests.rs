/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_ordering_assemble;
use serde_json::json;

#[test]
fn test_assemble() {
    let space = vec![("s".to_string(), json!({"children":["a","b"]}))];
    let layout = json!({"spaces":["s","x"],"essentials":{"k":["e1","e2"]}});
    let cur = vec!["s".to_string(), "x".to_string()];
    let (lists, ordered, ess, _changed, propagate) =
        apply_ordering_assemble(&space, &[], Some(&layout), &cur);
    assert_eq!(lists.len(), 1);
    assert_eq!(ordered, cur);
    assert_eq!(ess, vec![vec!["e1", "e2"]]);
    assert!(!propagate);
}

#[test]
fn test_no_layout() {
    let (_l, ordered, _e, _c, _p) = apply_ordering_assemble(&[], &[], None, &["a".to_string()]);
    assert_eq!(ordered, vec!["a"]);
}

#[test]
fn test_security_inert() {
    let _ = apply_ordering_assemble(
        &[(
            "<script>alert(1)</script>".to_string(),
            json!({"children":["javascript:alert(1)"]}),
        )],
        &[],
        None,
        &[],
    );
}
