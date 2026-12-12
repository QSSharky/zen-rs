/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_spaces_resolve;
use serde_json::json;

fn resolve_ok(_g: Option<&str>) -> Result<u64, String> {
    Ok(0)
}
fn resolve_err(_g: Option<&str>) -> Result<u64, String> {
    Err("unknown container guid x".into())
}

#[test]
fn test_resolve_ok() {
    let r = apply_spaces_resolve(
        vec![],
        vec![(json!({"uuid":"u"}), "rec".into())],
        resolve_ok,
    );
    assert_eq!(r.list.len(), 1);
    assert!(r.failed.is_empty());
}

#[test]
fn test_resolve_err_fail() {
    let r = apply_spaces_resolve(
        vec![],
        vec![(json!({"uuid":"u","containerGuid":"x"}), "rec".into())],
        resolve_err,
    );
    assert!(r.list.is_empty());
    assert_eq!(r.failed, vec!["rec"]);
}

#[test]
fn test_skip_empty_uuid() {
    let r = apply_spaces_resolve(vec![], vec![(json!({"uuid":""}), "rec".into())], resolve_ok);
    assert!(r.list.is_empty());
    assert!(r.failed.is_empty());
}

#[test]
fn test_security_inert() {
    let _ = apply_spaces_resolve(
        vec![],
        vec![(
            json!({"uuid":"<script>alert(1)</script>","containerGuid":"; rm -rf /"}),
            "<script>x</script>".into(),
        )],
        resolve_ok,
    );
}
