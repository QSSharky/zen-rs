// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B259 (2026-12-27): backs queue Q2591 getChangedIDs --
// original src/zen/spaces/ZenSpaceBookmarksStorage.js:216-233 (size 18,
// dom=no ffi=no). NON-FLAT export: the canonical name get_changed_ids
// COLLIDES with sync/engine_ops.rs:70 (Q2912 DONE, ZenSpacesSync.sys.mjs)
// which zen/mod.rs:73 globs into zen:: -- the B355/B395 precedent (the
// sync/mod.rs:22-27 observe comment is the SAME shape). Access path:
// zen::spaces::bookmarks_storage::get_changed_ids. The JS changes
// OBJECT ("guid:uuid" -> {type, timestamp}) becomes a Vec of triples
// (insertion order; the template key is VERBATIM). QUIRK K6: the
// changes table has NO UNIQUE constraint -- a duplicate key rides
// LAST-WINS (the JS object reassign; the pair KEEPS its first-insert
// position).
#![forbid(unsafe_code)]
use rewritten_rust::zen::spaces::bookmarks_storage::{get_changed_ids, ZenDbRow, ZenDbValue};

// The VERBATIM template literal (:219-222).
const CHANGES_SQL: &str = "\n      SELECT bookmark_guid, workspace_uuid, change_type, timestamp\n      FROM zen_bookmarks_workspaces_changes\n    ";

fn row(guid: ZenDbValue, uuid: ZenDbValue, ctype: ZenDbValue, ts: ZenDbValue) -> ZenDbRow {
    vec![
        ("bookmark_guid".to_string(), guid),
        ("workspace_uuid".to_string(), uuid),
        ("change_type".to_string(), ctype),
        ("timestamp".to_string(), ts),
    ]
}

#[test]
fn t1_unit_key_template() {
    // P6.1: the template key "{guid}:{uuid}" rides VERBATIM; type and
    // timestamp follow their schema types (TEXT / INTEGER).
    let out = get_changed_ids(|_| {
        vec![row(
            ZenDbValue::Text("g1".into()),
            ZenDbValue::Text("u1".into()),
            ZenDbValue::Text("add".into()),
            ZenDbValue::Int(123),
        )]
    });
    assert_eq!(out, vec![("g1:u1".to_string(), "add".to_string(), 123i64)]);
}

#[test]
fn t2_behavioral_duplicate_last_wins() {
    // P6.2 (QUIRK K6): the same key twice -> ONE entry holding the
    // SECOND values; the entry KEEPS its first-insert position (the
    // JS object reassign semantics).
    let out = get_changed_ids(|_| {
        vec![
            row(
                ZenDbValue::Text("g1".into()),
                ZenDbValue::Text("u1".into()),
                ZenDbValue::Text("add".into()),
                ZenDbValue::Int(1),
            ),
            row(
                ZenDbValue::Text("g1".into()),
                ZenDbValue::Text("u1".into()),
                ZenDbValue::Text("remove".into()),
                ZenDbValue::Int(2),
            ),
        ]
    });
    assert_eq!(out.len(), 1, "duplicate key must collapse");
    assert_eq!(out[0].0, "g1:u1");
    assert_eq!(out[0].1, "remove", "last write wins");
    assert_eq!(out[0].2, 2);
}

#[test]
fn t3_edge_template_stringification() {
    // P6.3: the template interpolates the RAW values -- a null rides
    // as the string "null", an Int as its decimal (the JS ${}
    // stringification; the schema is NOT NULL so this is a witness).
    let out = get_changed_ids(|_| {
        vec![row(
            ZenDbValue::Null,
            ZenDbValue::Text("u1".into()),
            ZenDbValue::Text("add".into()),
            ZenDbValue::Int(1),
        )]
    });
    assert_eq!(out[0].0, "null:u1", "null must stringify as «null»");
    let out = get_changed_ids(|_| {
        vec![row(
            ZenDbValue::Text("g1".into()),
            ZenDbValue::Int(7),
            ZenDbValue::Text("add".into()),
            ZenDbValue::Int(1),
        )]
    });
    assert_eq!(out[0].0, "g1:7", "Int must stringify decimal");
}

#[test]
fn t4_sql_verbatim() {
    // P6.4: the 4-column SELECT template (:219-222) is VERBATIM.
    let mut captured: Option<String> = None;
    get_changed_ids(|sql| {
        captured = Some(sql.to_string());
        Vec::new()
    });
    assert_eq!(captured.as_deref(), Some(CHANGES_SQL), "SQL VERBATIM");
}

#[test]
fn t5_domain_timestamp_i64() {
    // P7.1: the INTEGER timestamp rides the full i64 domain (the port
    // performs NO range arithmetic).
    let out = get_changed_ids(|_| {
        vec![row(
            ZenDbValue::Text("g1".into()),
            ZenDbValue::Text("u1".into()),
            ZenDbValue::Text("add".into()),
            ZenDbValue::Int(i64::MAX),
        )]
    });
    assert_eq!(out[0].2, i64::MAX, "i64::MAX must ride unchanged");
}

#[test]
fn t6_edge_empty_rows() {
    // P7.2: no change rows -> an EMPTY pair Vec (not null).
    let out = get_changed_ids(|_| Vec::new());
    assert!(out.is_empty(), "empty result must yield an empty Vec");
}

#[test]
fn t7_purity_two_calls() {
    // P7.3: two independent calls (fresh seams -- FnOnce) agree; the
    // port is STATELESS (the changes Vec is rebuilt per call).
    let mk = || {
        vec![row(
            ZenDbValue::Text("g1".into()),
            ZenDbValue::Text("u1".into()),
            ZenDbValue::Text("add".into()),
            ZenDbValue::Int(9),
        )]
    };
    let out1 = get_changed_ids(|_| mk());
    let out2 = get_changed_ids(|_| mk());
    assert_eq!(out1, out2, "two calls must agree");
    assert_eq!(out1[0].2, 9);
}
