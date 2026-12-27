// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B259 (2026-12-27): backs queue Q2585 _isSchemaCurrent --
// original src/zen/spaces/ZenSpaceBookmarksStorage.js:40-50 (size 11,
// dom=no ffi=no). The port name is is_schema_current: canonical_name
//('_isSchemaCurrent') = 'is_schema_current' -- the leading underscore
// is TRIMMED by canonical_name (the R3 precheck MISS on
// '_is_schema_current'; the B269/B123 rename class). Ground truth:
// probe b259_probe.js (pins P1.1-P1.7). The db parameter is
// HOST-SIDE (the Q2655 doctrine -- the seams are TOTAL by contract):
// query_rows folds db.execute + rows[0]?.getResultByName("value");
// table_exists folds db.tableExists. The JS relational coercion
// (undefined/null >= 1 -> false; Text -> ToNumber) is mirrored.
#![forbid(unsafe_code)]
use rewritten_rust::zen::spaces::bookmarks_storage::{is_schema_current, ZenDbRow, ZenDbValue};

// The VERBATIM template literal (:41-44 -- newlines + indentation
// preserved; the B305/B8 literal-verbatim doctrine).
const SCHEMA_VERSION_SQL: &str = "\n      SELECT value FROM moz_meta\n      WHERE key = 'zen_bookmarks_workspaces_schema_version'\n    ";

fn rows_value(v: ZenDbValue) -> Vec<ZenDbRow> {
    vec![vec![("value".to_string(), v)]]
}

fn run(query: ZenDbValue, tables: bool) -> (bool, Vec<String>) {
    let mut sqls: Vec<String> = Vec::new();
    let out = is_schema_current(
        |sql| {
            sqls.push(sql.to_string());
            rows_value(query.clone())
        },
        move |_table| tables,
    );
    (out, sqls)
}

#[test]
fn t1_unit_schema_current_true() {
    // P1.1: version 1 + both tables present -> true (the steady
    // state the :17-18 comment describes).
    let (out, _) = run(ZenDbValue::Int(1), true);
    assert_eq!(out, true, "version 1 + tables must be current");
}

#[test]
fn t2_domain_ge_one_reference() {
    // P1.2: the independent >= 1 reference across the integer
    // domain (1/2/100 true; 0/-1/-100 false).
    for v in [1i64, 2, 100] {
        let (out, _) = run(ZenDbValue::Int(v), true);
        assert_eq!(out, true, "Int({v}) must satisfy >= 1");
    }
    for v in [0i64, -1, -100] {
        let (out, _) = run(ZenDbValue::Int(v), true);
        assert_eq!(out, false, "Int({v}) must NOT satisfy >= 1");
    }
}

#[test]
fn t3_edge_no_rows_false() {
    // P1.3 (QUIRK K1): rows[0] is undefined on an empty result --
    // undefined >= 1 is false in JS; the seam returns an EMPTY vec.
    let out = is_schema_current(|_sql| Vec::new(), |_table| true);
    assert_eq!(out, false, "empty rows must fold to false (K1)");
}

#[test]
fn t4_edge_null_value_false() {
    // P1.4: getResultByName("value") == null -> null >= 1 is false.
    let out = is_schema_current(|_| rows_value(ZenDbValue::Null), |_table| true);
    assert_eq!(out, false, "null value must fold to false");
}

#[test]
fn t5_edge_text_coercion() {
    // P1.5 (QUIRK K2): the relational comparison coerces Text via
    // ToNumber -- "1"/"2.5" true; "abc"/"" false ("" -> 0).
    let cases = [
        (ZenDbValue::Text("1".into()), true),
        (ZenDbValue::Text("2.5".into()), true),
        (ZenDbValue::Text("abc".into()), false),
        (ZenDbValue::Text("".into()), false),
    ];
    for (v, expected) in cases {
        let out = is_schema_current(move |_| rows_value(v.clone()), |_table| true);
        assert_eq!(out, expected, "Text coercion must mirror JS ToNumber");
    }
}

#[test]
fn t6_behavioral_table_gates() {
    // P1.6: the && chain -- version true but a missing table vetoes;
    // the FIRST table gate fires before the second (source order).
    let out = is_schema_current(
        |_| rows_value(ZenDbValue::Int(1)),
        |table| table != "zen_bookmarks_workspaces",
    );
    assert_eq!(out, false, "missing first table must veto");
    let out = is_schema_current(
        |_| rows_value(ZenDbValue::Int(1)),
        |table| table != "zen_bookmarks_workspaces_changes",
    );
    assert_eq!(out, false, "missing second table must veto");
}

#[test]
fn t7_purity_and_sql_verbatim() {
    // P1.7: two identical calls agree (purity) AND the seam receives
    // the VERBATIM template literal (:41-44) -- newlines + the 6-space
    // / 4-space indentation EXACTLY as the JS source.
    let (a, sqls) = run(ZenDbValue::Int(1), true);
    let (b, _) = run(ZenDbValue::Int(1), true);
    assert_eq!(a, b, "two calls must agree");
    assert_eq!(sqls.len(), 1, "query_rows must fire exactly once");
    assert_eq!(sqls[0], SCHEMA_VERSION_SQL, "SQL must be VERBATIM");
}
