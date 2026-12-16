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

// ---- P4 RETRO zen/sync: per-branch tests for context_id_for_guid ----
// Hosts model.rs :1101. The "found but identity gone -> remove mapping"
// branch is UNREACHABLE through the public API: the mock
// get_public_identity_from_id always returns Some via its or_else fallback
// (noted in FINDINGS).

// Branch: a registered mapping resolves to its context id.
#[test]
fn branch_context_id_found_mapping() {
    let m = m();
    m.register_container_guid("g-fixed", 10);
    assert_eq!(m.context_id_for_guid("g-fixed"), Some(10));
}

// Branch: a builtin id already present in `containers` blocks the builtin
// fallback (`!data.containers.contains_key(&builtin_id)` fails) -> None.
#[test]
fn branch_context_id_builtin_shadowed_by_mapping() {
    let m = m();
    m.register_container_guid("custom", 2);
    assert_eq!(m.context_id_for_guid("builtin-2"), None);
}

// Branch: unknown non-builtin guid -> not found, no builtin id -> None.
#[test]
fn branch_context_id_unmapped_non_builtin() {
    assert_eq!(m().context_id_for_guid("some-random-guid"), None);
}

// Branch: builtin prefix but the numeric id is out of 1..=4 -> None.
#[test]
fn branch_context_id_builtin_out_of_range() {
    assert_eq!(m().context_id_for_guid("builtin-9"), None);
}
