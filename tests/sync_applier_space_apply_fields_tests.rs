/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::{
    space_apply_fields, space_container_changed, space_visual_changed,
};
use serde_json::json;

#[test]
fn test_fields() {
    let f = space_apply_fields(
        &json!({"uuid":"u","name":"N","icon":"i","theme":{"a":1},"containerGuid":"g"}),
        2,
    )
    .unwrap();
    assert_eq!(f.uuid, "u");
    assert_eq!(f.name, "N");
    assert_eq!(f.icon, Some("i".into()));
    assert_eq!(f.container_tab_id, 2);
}

#[test]
fn test_skip_empty_uuid() {
    assert!(space_apply_fields(&json!({"uuid":""}), 0).is_none());
    assert!(space_apply_fields(&json!({}), 0).is_none());
}

#[test]
fn test_defaults() {
    let f = space_apply_fields(&json!({"uuid":"u"}), 0).unwrap();
    assert_eq!(f.name, "");
    assert_eq!(f.icon, None);
    assert_eq!(f.theme, None);
}

#[test]
fn test_visual_changed() {
    let f = space_apply_fields(
        &json!({"uuid":"u","name":"N","icon":"i","theme":{"a":1}}),
        0,
    )
    .unwrap();
    assert!(!space_visual_changed(
        Some("N"),
        Some("i"),
        Some(&json!({"a":1})),
        &f
    ));
    assert!(space_visual_changed(
        Some("X"),
        Some("i"),
        Some(&json!({"a":1})),
        &f
    ));
    assert!(space_visual_changed(None, None, None, &f));
}

#[test]
fn test_container_changed() {
    let f = space_apply_fields(&json!({"uuid":"u"}), 3).unwrap();
    assert!(!space_container_changed(Some(3), &f));
    assert!(space_container_changed(Some(1), &f));
    assert!(space_container_changed(None, &f));
}

#[test]
fn test_security_inert() {
    let _ = space_apply_fields(
        &json!({"uuid":"<script>alert(1)</script>","name":"; rm -rf /"}),
        u64::MAX,
    );
}
