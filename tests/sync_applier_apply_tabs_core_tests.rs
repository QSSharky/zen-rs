/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_tabs_core;
use serde_json::json;

#[test]
fn test_skip_url() {
    let r = apply_tabs_core(vec![("t".into(), json!({"url":""}), "r".into())], &[]);
    assert!(r.actions.is_empty());
}

#[test]
fn test_skip_about_blank() {
    let r = apply_tabs_core(
        vec![("t".into(), json!({"url":"about:blank"}), "r".into())],
        &[],
    );
    assert!(r.actions.is_empty());
}

#[test]
fn test_update_vs_create() {
    let tabs = vec![
        ("a".into(), json!({"url":"http://x"}), "r".into()),
        ("b".into(), json!({"url":"http://y"}), "r".into()),
    ];
    let r = apply_tabs_core(tabs, &["a".to_string()]);
    assert!(r.actions[0].update);
    assert!(!r.actions[1].update);
}

#[test]
fn test_security_inert() {
    let _ = apply_tabs_core(
        vec![(
            "<script>alert(1)</script>".into(),
            json!({"url":"javascript:alert(1)"}),
            "x".into(),
        )],
        &[],
    );
}
