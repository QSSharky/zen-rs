/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::container_apply_fields;
use serde_json::json;

#[test]
fn test_fields() {
    let r = container_apply_fields(
        "g",
        &json!({"name":"Work","icon":"briefcase","color":"orange"}),
    )
    .unwrap();
    assert_eq!(
        r,
        (
            "g".into(),
            "Work".into(),
            "briefcase".into(),
            "orange".into()
        )
    );
}

#[test]
fn test_skip_empty_name() {
    assert!(container_apply_fields("g", &json!({"name":""})).is_none());
    assert!(container_apply_fields("g", &json!({})).is_none());
}

#[test]
fn test_defaults() {
    let r = container_apply_fields("g", &json!({"name":"Work"})).unwrap();
    assert_eq!(r.2, "");
    assert_eq!(r.3, "");
}

#[test]
fn test_security_inert() {
    let _ = container_apply_fields("<script>alert(1)</script>", &json!({"name":"; rm -rf /"}));
}
