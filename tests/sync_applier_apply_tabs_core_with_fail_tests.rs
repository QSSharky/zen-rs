/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_tabs_core_with_fail;
use serde_json::json;

fn ok(_k: &str, _d: &serde_json::Value) -> Result<(), String> {
    Ok(())
}
fn err(_k: &str, _d: &serde_json::Value) -> Result<(), String> {
    Err("boom".into())
}

#[test]
fn test_failed_record_id() {
    let tabs = vec![(
        "a".to_string(),
        json!({"url":"http://x"}),
        "rec-a".to_string(),
    )];
    let r = apply_tabs_core_with_fail(tabs, &["a".to_string()], err, ok);
    assert_eq!(r.failed, vec!["rec-a"]);
    assert!(r.actions.is_empty());
}

#[test]
fn test_create_update_ok() {
    let tabs = vec![
        ("a".to_string(), json!({"url":"http://x"}), "r".to_string()),
        ("b".to_string(), json!({"url":"http://y"}), "r".to_string()),
    ];
    let r = apply_tabs_core_with_fail(tabs, &["a".to_string()], ok, ok);
    assert_eq!(r.actions.len(), 2);
    assert!(r.failed.is_empty());
}

#[test]
fn test_skip_blank_url() {
    let r = apply_tabs_core_with_fail(
        vec![(
            "a".to_string(),
            json!({"url":"about:blank"}),
            "r".to_string(),
        )],
        &[],
        err,
        err,
    );
    assert!(r.failed.is_empty());
}

#[test]
fn test_security_inert() {
    let _ = apply_tabs_core_with_fail(
        vec![(
            "<script>alert(1)</script>".to_string(),
            json!({"url":"javascript:alert(1)"}),
            "x".to_string(),
        )],
        &[],
        ok,
        ok,
    );
}
