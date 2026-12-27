// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B259 (2026-12-27): backs queue Q2590 getBookmarkGuidsByWorkspace --
// original src/zen/spaces/ZenSpaceBookmarksStorage.js:192-209 (size 18,
// dom=no ffi=no). The JS result OBJECT (uuid -> guid array) becomes a
// Vec of pairs in INSERTION order (the B394 lesson: JS object key
// order rides; the C13 carrier class). The falsy leg (QUIRK K5):
// GROUP_CONCAT null OR "" -> [] (the JS ternary); the split(",")
// keeps trailing empties (the JS split semantics). The self-acquired
// connection is HOST-SIDE (the Q2655 doctrine).
#![forbid(unsafe_code)]
use rewritten_rust::zen::spaces::bookmarks_storage::{
    get_bookmark_guids_by_workspace, ZenDbRow, ZenDbValue,
};

// The VERBATIM template literal (:195-199).
const GUIDS_SQL: &str = "\n      SELECT workspace_uuid, GROUP_CONCAT(bookmark_guid) as bookmark_guids\n      FROM zen_bookmarks_workspaces\n      GROUP BY workspace_uuid\n    ";

fn row(uuid: ZenDbValue, guids: ZenDbValue) -> ZenDbRow {
    vec![
        ("workspace_uuid".to_string(), uuid),
        ("bookmark_guids".to_string(), guids),
    ]
}

#[test]
fn t1_unit_group_pairs() {
    // P5.1: one GROUP BY row -> (uuid, split guid array).
    let out = get_bookmark_guids_by_workspace(|_| {
        vec![row(
            ZenDbValue::Text("u1".into()),
            ZenDbValue::Text("g1,g2".into()),
        )]
    });
    assert_eq!(
        out,
        vec![("u1".to_string(), vec!["g1".to_string(), "g2".to_string()])]
    );
}

#[test]
fn t2_edge_null_guids_empty() {
    // P5.2 (QUIRK K5): a null GROUP_CONCAT -> falsy -> [].
    let out = get_bookmark_guids_by_workspace(|_| {
        vec![row(ZenDbValue::Text("u1".into()), ZenDbValue::Null)]
    });
    assert_eq!(out, vec![("u1".to_string(), Vec::new())]);
}

#[test]
fn t3_edge_empty_string_guids() {
    // P5.3 (QUIRK K5): "" is falsy in JS -> [] (NOT [""] -- the
    // ternary precedes the split).
    let out = get_bookmark_guids_by_workspace(|_| {
        vec![row(
            ZenDbValue::Text("u1".into()),
            ZenDbValue::Text("".into()),
        )]
    });
    assert_eq!(out, vec![("u1".to_string(), Vec::new())]);
}

#[test]
fn t4_behavioral_split_trailing_empty() {
    // P5.4: "g1," splits to ["g1", ""] -- the JS split KEEPS the
    // trailing empty (the Rust split(',') matches).
    let out = get_bookmark_guids_by_workspace(|_| {
        vec![row(
            ZenDbValue::Text("u1".into()),
            ZenDbValue::Text("g1,".into()),
        )]
    });
    assert_eq!(
        out,
        vec![("u1".to_string(), vec!["g1".to_string(), "".to_string()])]
    );
}

#[test]
fn t5_behavioral_insertion_order() {
    // P5.5: the pair Vec preserves the ROW order (the JS object key
    // insertion order -- u2 BEFORE u1 as the rows arrive).
    let out = get_bookmark_guids_by_workspace(|_| {
        vec![
            row(ZenDbValue::Text("u2".into()), ZenDbValue::Text("g2".into())),
            row(ZenDbValue::Text("u1".into()), ZenDbValue::Text("g1".into())),
        ]
    });
    assert_eq!(out[0].0, "u2", "first row stays first");
    assert_eq!(out[1].0, "u1", "second row stays second");
}

#[test]
fn t6_sql_verbatim() {
    // P6.1: the GROUP_CONCAT template (:195-199) is VERBATIM.
    let mut captured: Option<String> = None;
    get_bookmark_guids_by_workspace(|sql| {
        captured = Some(sql.to_string());
        Vec::new()
    });
    assert_eq!(captured.as_deref(), Some(GUIDS_SQL), "SQL VERBATIM");
}

#[test]
fn t7_purity_and_key_stringification() {
    // P7.1: two calls agree (purity); a non-Text uuid KEY rides via
    // the JS key-stringification (Int -> decimal string -- the object
    // key coerces; the schema is TEXT NOT NULL so this is a witness).
    let mk = || vec![row(ZenDbValue::Int(5), ZenDbValue::Text("g1".into()))];
    let out1 = get_bookmark_guids_by_workspace(|_| mk());
    let out2 = get_bookmark_guids_by_workspace(|_| mk());
    assert_eq!(out1, out2, "two calls must agree");
    assert_eq!(out1[0].0, "5", "Int key must stringify to decimal");
}
