// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B259 (2026-12-27): backs queue Q2589 getBookmarkWorkspaces --
// original src/zen/spaces/ZenSpaceBookmarksStorage.js:161-179 (size 19,
// dom=no ffi=no). The try/catch leg is HOST-SIDE (QUIRK K4 -- the
// Q2655 doctrine: the seams are TOTAL by contract; the host wires
// «execute; on throw -> console.error("Error fetching bookmark
// workspaces:", e) + empty rows» -- the two-argument console.error
// is host-side per the B256/B257 class). The port mirrors the
// EXPLICIT control flow: rows -> map(getResultByName). The
// Vec<Option<String>> return mirrors the JS array of RAW values
// (a null uuid would ride as null -- the array-push context; the
// schema is TEXT NOT NULL so the None leg is a divergence witness).
#![forbid(unsafe_code)]
use rewritten_rust::zen::spaces::bookmarks_storage::{
    get_bookmark_workspaces, ZenDbRow, ZenDbValue,
};

// The VERBATIM template literal (:167-171).
const WORKSPACES_SQL: &str = "\n      SELECT workspace_uuid\n      FROM zen_bookmarks_workspaces\n      WHERE bookmark_guid = :bookmark_guid\n    ";

fn rows_uuids(values: &[ZenDbValue]) -> Vec<ZenDbRow> {
    values
        .iter()
        .map(|v| vec![("workspace_uuid".to_string(), v.clone())])
        .collect()
}

#[test]
fn t1_unit_maps_uuids() {
    // P4.1: each row's workspace_uuid rides into the result IN ORDER
    // (the rows.map structure -- insertion order preserved).
    let out = get_bookmark_workspaces(
        |_, _| rows_uuids(&[ZenDbValue::Text("u1".into()), ZenDbValue::Text("u2".into())]),
        "g1",
    );
    assert_eq!(out, vec![Some("u1".to_string()), Some("u2".to_string())]);
}

#[test]
fn t2_edge_empty_rows() {
    // P4.2: no rows -> the map yields an EMPTY array (not null).
    let out = get_bookmark_workspaces(|_, _| Vec::new(), "g1");
    assert!(out.is_empty(), "empty rows must yield an empty array");
}

#[test]
fn t3_edge_null_uuid_none() {
    // P4.3 (divergence witness): a null uuid would ride into the JS
    // array AS null -- the Option mirrors that; the schema (TEXT NOT
    // NULL) makes the leg unreachable in practice (FINDINGS record).
    let out = get_bookmark_workspaces(
        |_, _| rows_uuids(&[ZenDbValue::Null, ZenDbValue::Text("u1".into())]),
        "g1",
    );
    assert_eq!(out, vec![None, Some("u1".to_string())]);
}

#[test]
fn t4_behavioral_error_host_side() {
    // P4.4 (QUIRK K4): the seam is TOTAL -- the host wires the throw
    // leg to «console.error + empty rows»; the port receiving an
    // EMPTY vec (the host's error fold) returns an EMPTY array.
    let out = get_bookmark_workspaces(|_, _| Vec::new(), "g1");
    assert!(out.is_empty(), "the host error fold must surface as []");
}

#[test]
fn t5_param_passthrough() {
    // P5.1: the bookmark_guid parameter reaches the seam VERBATIM
    // (the :bookmark_guid named binding is host-side).
    let mut seen: Option<String> = None;
    get_bookmark_workspaces(
        |_sql, guid| {
            seen = Some(guid.to_string());
            Vec::new()
        },
        "guid-7",
    );
    assert_eq!(seen.as_deref(), Some("guid-7"), "guid must pass through");
}

#[test]
fn t6_sql_verbatim() {
    // P6.1: the SQL template (:167-171) is VERBATIM -- newlines,
    // indentation, the :bookmark_guid placeholder.
    let mut captured: Option<String> = None;
    get_bookmark_workspaces(
        |sql, _guid| {
            captured = Some(sql.to_string());
            Vec::new()
        },
        "g1",
    );
    assert_eq!(captured.as_deref(), Some(WORKSPACES_SQL), "SQL VERBATIM");
}

#[test]
fn t7_purity_two_calls() {
    // P7.1: two independent calls (fresh seams -- FnOnce) agree; the
    // port is STATELESS (no carrier -- the rows ride per call).
    let out1 = get_bookmark_workspaces(|_, _| rows_uuids(&[ZenDbValue::Text("u1".into())]), "g1");
    let out2 = get_bookmark_workspaces(|_, _| rows_uuids(&[ZenDbValue::Text("u1".into())]), "g1");
    assert_eq!(out1, out2, "two calls must agree");
    assert_eq!(out1.len(), 1, "single-row witness");
}
