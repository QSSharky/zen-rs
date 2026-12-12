/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::model::{builtin_id_for_guid, ZenSpacesSyncModel};

fn m() -> ZenSpacesSyncModel {
    ZenSpacesSyncModel::new("")
}

// Unit empty -> None
#[test]
fn test_context_id_empty() {
    assert_eq!(m().context_id_for_guid(""), None);
}

// Unit builtin-1..4
#[test]
fn test_builtin_id_for_guid() {
    assert_eq!(builtin_id_for_guid("builtin-1"), Some(1));
    assert_eq!(builtin_id_for_guid("builtin-4"), Some(4));
    assert_eq!(builtin_id_for_guid("builtin-5"), None);
    assert_eq!(builtin_id_for_guid("builtin-0"), None);
    assert_eq!(builtin_id_for_guid("builtin-x"), None);
    assert_eq!(builtin_id_for_guid("nope"), None);
}

// Unit builtin guid resolves if no mapping (mock always public)
#[test]
fn test_context_id_builtin() {
    assert_eq!(m().context_id_for_guid("builtin-1"), Some(1));
}

// Security inert payloads
#[test]
fn test_context_id_security_inert() {
    let m = m();
    let _ = m.context_id_for_guid("<script>alert(1)</script>");
    let _ = m.context_id_for_guid("javascript:alert(1)");
    let _ = m.context_id_for_guid("a\0b");
    let _ = m.context_id_for_guid("builtin-99999999999999999999");
}
