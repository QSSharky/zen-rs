// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B259 (2026-12-27): backs queue Q2588 getLastChangeTimestamp --
// original src/zen/spaces/ZenSpaceBookmarksStorage.js:152-159 (size 8,
// dom=no ffi=no). The self-acquired connection (promiseDBConnection +
// promiseInitialized) is HOST-SIDE (the Q2655 doctrine -- the seam is
// TOTAL). The f64 return carries NaN (the JS number domain: parseInt
// of a digit-less value is NaN -- the B090/B091 float-class pin).
// The connection acquisition order (:153 db BEFORE :154 await) is
// recorded but HOST-SIDE (the B133 linearization).
#![forbid(unsafe_code)]
use rewritten_rust::zen::spaces::bookmarks_storage::{
    get_last_change_timestamp, ZenDbRow, ZenDbValue,
};

// The VERBATIM template literal (:155-157).
const LAST_CHANGE_SQL: &str =
    "\n      SELECT value FROM moz_meta WHERE key = 'zen_bookmarks_workspaces_last_change'\n    ";

fn rows_value(v: ZenDbValue) -> Vec<ZenDbRow> {
    vec![vec![("value".to_string(), v)]]
}

#[test]
fn t1_unit_int_value() {
    // P3.1: the stored integer milliseconds round-trip EXACTLY
    // (parseInt(Int, 10) is the identity on integers).
    let out = get_last_change_timestamp(|_| rows_value(ZenDbValue::Int(1_703_689_677_000)));
    assert_eq!(out, 1_703_689_677_000.0, "int value must round-trip");
}

#[test]
fn t2_domain_text_leading_digits() {
    // P3.2: parseInt(Text, 10) semantics -- leading whitespace,
    // optional sign, digits; the parse STOPS at the first non-digit.
    let cases = [
        (ZenDbValue::Text("123abc".into()), 123.0),
        (ZenDbValue::Text("  42  ".into()), 42.0),
        (ZenDbValue::Text("-5".into()), -5.0),
        (ZenDbValue::Text("+7".into()), 7.0),
        (ZenDbValue::Text("0".into()), 0.0),
    ];
    for (v, expected) in cases {
        let out = get_last_change_timestamp(move |_| rows_value(v.clone()));
        assert!(
            (out - expected).abs() < f64::EPSILON,
            "parseInt leading-digits must match"
        );
    }
}

#[test]
fn t3_edge_no_digits_nan() {
    // P3.3 (QUIRK K3): a digit-less value parses to NaN -- the f64
    // return CARRIES it (the JS number domain has no Int-only form).
    for v in [ZenDbValue::Text("abc".into()), ZenDbValue::Text("".into())] {
        let out = get_last_change_timestamp(move |_| rows_value(v.clone()));
        assert!(out.is_nan(), "digit-less value must fold to NaN");
    }
}

#[test]
fn t4_edge_null_nan() {
    // P3.4: getResultByName == null -> parseInt(null, 10) stringifies
    // "null" -> NO leading digits -> NaN (the JS coercion chain).
    let out = get_last_change_timestamp(|_| rows_value(ZenDbValue::Null));
    assert!(out.is_nan(), "null value must fold to NaN");
}

#[test]
fn t5_edge_no_rows_zero() {
    // P3.5: result.length == 0 -> the ternary takes the 0 leg
    // (NOT NaN -- the empty-result guard precedes the parse).
    let out = get_last_change_timestamp(|_| Vec::new());
    assert_eq!(out, 0.0, "empty result must fold to 0");
}

#[test]
fn t6_behavioral_radix10_stops() {
    // P3.6: radix 10 -- "0x10" parses 0 (stops at 'x'; hex is NOT
    // interpreted); "1e3" parses 1 (stops at 'e'; no exponent).
    let out = get_last_change_timestamp(|_| rows_value(ZenDbValue::Text("0x10".into())));
    assert_eq!(out, 0.0, "radix 10 must stop at 'x'");
    let out = get_last_change_timestamp(|_| rows_value(ZenDbValue::Text("1e3".into())));
    assert_eq!(out, 1.0, "radix 10 must stop at 'e'");
}

#[test]
fn t7_purity_and_sql_verbatim() {
    // P3.7: two identical calls agree (purity) AND the seam receives
    // the VERBATIM executeCached template (:155-157).
    let out1 = get_last_change_timestamp(|_| rows_value(ZenDbValue::Int(9)));
    let mut captured: Option<String> = None;
    let out2 = get_last_change_timestamp(|sql| {
        captured = Some(sql.to_string());
        rows_value(ZenDbValue::Int(9))
    });
    assert_eq!(out1, out2, "two calls must agree");
    assert_eq!(captured.as_deref(), Some(LAST_CHANGE_SQL), "SQL VERBATIM");
}
