// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! B259 (2026-12-27): the ZenSpaceBookmarksStorage cluster -- the
//! Places-DB storage behind workspace bookmarks (original
//! src/zen/spaces/ZenSpaceBookmarksStorage.js, read-only oracle;
//! window.ZenWorkspaceBookmarksStorage).
//!
//! Cluster (this batch): Q2585 is_schema_current (:40) / Q2587
//! update_last_change_timestamp (:135) / Q2588 get_last_change_timestamp
//! (:152) / Q2589 get_bookmark_workspaces (:161) / Q2590
//! get_bookmark_guids_by_workspace (:192) / Q2591 get_changed_ids (:216) /
//! Q2592 clear_changed_ids (:238). EXCLUDED (later batch): Q2584 init (:9,
//! ffi=yes -- async orchestration + ChromeUtils.defineESModuleGetters)
//! and Q2586 _ensureTable (:56, complex -- the DDL rebuild).
//!
//! Seam doctrine (Q2655): the DB handle NEVER crosses the port border.
//! The three acquisition shapes in the original -- db parameter (:40/:135),
//! self-acquired promiseDBConnection (:152/:161/:192/:216), and
//! withConnectionWrapper (:238) -- all converge onto TOTAL closures. The
//! `await this.promiseInitialized` ordering (every function but
//! _isSchemaCurrent awaits it) is HOST-SIDE (the B133 async
//! linearization); Date.now() is ambient -- a HOST-EXTRACTED parameter
//! (Q2587); the :now / :bookmark_guid named bindings are host-side; the
//! try/catch leg of Q2589 is host-side (the seam is TOTAL by contract).
//!
//! NON-FLAT: get_changed_ids -- the canonical name collides with
//! sync/engine_ops.rs:70 (Q2912) which src/zen/mod.rs:73 globs into zen::
//! -- the sync/mod.rs:22-27 observe precedent (canonical path only:
//! zen::spaces::bookmarks_storage::get_changed_ids). The six remaining
//! names are repo-wide unique (B355) -- flat re-exported in spaces/mod.rs.
//! The carrier types (ZenDbValue/ZenDbRow) stay canonical -- shared DB
//! vocabulary, no flat-namespace pollution.

/// Q2585 (:41-44) -- the schema-version probe (VERBATIM template
/// literal: newlines + the 6-space / 4-space indentation).
const SCHEMA_VERSION_SQL: &str = "\n      SELECT value FROM moz_meta\n      WHERE key = 'zen_bookmarks_workspaces_schema_version'\n    ";

/// Q2587 (:139-142) -- the last-change stamp write. The :now named
/// binding is host-side; the port passes the i64 positionally.
const LAST_CHANGE_INSERT_SQL: &str = "\n      INSERT OR REPLACE INTO moz_meta (key, value)\n      VALUES ('zen_bookmarks_workspaces_last_change', :now)\n    ";

/// Q2588 (:155-157) -- the cached last-change read.
const LAST_CHANGE_SELECT_SQL: &str =
    "\n      SELECT value FROM moz_meta WHERE key = 'zen_bookmarks_workspaces_last_change'\n    ";

/// Q2589 (:167-171) -- the per-guid workspace read. The
/// :bookmark_guid named binding is host-side.
const WORKSPACES_SQL: &str = "\n      SELECT workspace_uuid\n      FROM zen_bookmarks_workspaces\n      WHERE bookmark_guid = :bookmark_guid\n    ";

/// Q2590 (:195-199) -- the grouped guid read (GROUP_CONCAT).
const GUIDS_SQL: &str = "\n      SELECT workspace_uuid, GROUP_CONCAT(bookmark_guid) as bookmark_guids\n      FROM zen_bookmarks_workspaces\n      GROUP BY workspace_uuid\n    ";

/// Q2591 (:219-222) -- the changes-table read (4 columns).
const CHANGES_SQL: &str = "\n      SELECT bookmark_guid, workspace_uuid, change_type, timestamp\n      FROM zen_bookmarks_workspaces_changes\n    ";

/// Q2592 (:243) -- the bare DELETE (template literal, single line).
const CHANGES_DELETE_SQL: &str = "DELETE FROM zen_bookmarks_workspaces_changes";

/// Q2592 (:241) -- the wrapper label, VERBATIM.
const CLEAR_LABEL: &str = "ZenWorkspaceBookmarksStorage.clearChangedIDs";

/// A raw named-column value -- the getResultByName domain. The three
/// observable shapes the Places driver yields for these columns
/// (TEXT -> Text, INTEGER -> Int, SQL NULL -> Null).
#[derive(Clone, Debug)]
pub enum ZenDbValue {
    Null,
    Int(i64),
    Text(String),
}

/// One result row as NAMED pairs -- the getResultByName lookup domain
/// (linear-find; the C13 carrier class). The host folds the driver rows
/// into this shape at the seam.
pub type ZenDbRow = Vec<(String, ZenDbValue)>;

/// The named-column lookup (linear-find -- the JS object-property
/// lookup domain).
fn column_value<'a>(row: &'a ZenDbRow, name: &str) -> Option<&'a ZenDbValue> {
    row.iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value)
}

/// The JS String() coercion of a raw value (the object-key + template
/// interpolation domain): Text rides as-is, Int as decimal, Null as
/// "null". A MISSING column (unreachable per the NOT NULL schema -- the
/// seam contract: rows carry their named columns) stringifies as
/// "undefined" -- the JS String(undefined) fold.
fn js_stringify(value: Option<&ZenDbValue>) -> String {
    match value {
        Some(ZenDbValue::Text(text)) => text.clone(),
        Some(ZenDbValue::Int(number)) => number.to_string(),
        Some(ZenDbValue::Null) => String::from("null"),
        None => String::from("undefined"),
    }
}

/// The JS ToNumber coercion for a decimal-literal string (the strict
/// grammar the relational comparison admits): leading/trailing
/// whitespace trims, optional sign, digits, optional fraction,
/// optional exponent. "" folds to 0; anything else malformed (and
/// Rust's "inf"/"nan"/"1_000" parse extras) folds to NaN -- the JS
/// domain where ToNumber("abc") is NaN.
fn js_number(text: &str) -> f64 {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return 0.0;
    }
    let bytes = trimmed.as_bytes();
    let mut index = 0;
    if index < bytes.len() && (bytes[index] == b'+' || bytes[index] == b'-') {
        index += 1;
    }
    let mut digits = 0;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        index += 1;
        digits += 1;
    }
    if index < bytes.len() && bytes[index] == b'.' {
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            index += 1;
            digits += 1;
        }
    }
    if digits == 0 {
        return f64::NAN;
    }
    if index < bytes.len() && (bytes[index] == b'e' || bytes[index] == b'E') {
        index += 1;
        if index < bytes.len() && (bytes[index] == b'+' || bytes[index] == b'-') {
            index += 1;
        }
        let mut exponent_digits = 0;
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            index += 1;
            exponent_digits += 1;
        }
        if exponent_digits == 0 {
            return f64::NAN;
        }
    }
    if index != bytes.len() {
        return f64::NAN;
    }
    trimmed.parse::<f64>().unwrap_or(f64::NAN)
}

/// The parseInt(text, 10) semantics: leading whitespace, optional
/// sign, digits; the parse STOPS at the first non-digit ("0x10" -> 0,
/// "1e3" -> 1 -- hex/exponent are NOT interpreted). A digit-less value
/// (after the optional sign) folds to NaN.
fn js_parse_int_radix10(text: &str) -> f64 {
    let trimmed = text.trim();
    let bytes = trimmed.as_bytes();
    let mut index = 0;
    let mut negative = false;
    if index < bytes.len() && (bytes[index] == b'+' || bytes[index] == b'-') {
        negative = bytes[index] == b'-';
        index += 1;
    }
    let mut accumulator = 0.0_f64;
    let mut digits = 0;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        accumulator = accumulator * 10.0 + f64::from(bytes[index] - b'0');
        index += 1;
        digits += 1;
    }
    if digits == 0 {
        return f64::NAN;
    }
    if negative {
        -accumulator
    } else {
        accumulator
    }
}

/// Q2585 _isSchemaCurrent (:40-50) -- the schema probe.
///
/// Seams: query_rows folds `db.execute(SQL)` (the :41-44 probe);
/// table_exists folds `db.tableExists(name)` -- the :47-48 pair, source
/// order. QUIRK K1: `rows[0]?.getResultByName("value")` -- an empty
/// result makes the probe undefined; `undefined >= 1` is false in JS.
/// QUIRK K2: the relational comparison coerces a Text value via
/// ToNumber ("" -> 0 -> false; "abc" -> NaN -> false). The
/// read-only-connection acquisition is host-side (init passes it in).
pub fn is_schema_current(
    query_rows: impl FnOnce(&str) -> Vec<ZenDbRow>,
    mut table_exists: impl FnMut(&str) -> bool,
) -> bool {
    let rows = query_rows(SCHEMA_VERSION_SQL);
    let version_current = match rows.first().and_then(|row| column_value(row, "value")) {
        None => false,
        Some(ZenDbValue::Null) => false,
        Some(ZenDbValue::Int(number)) => *number >= 1,
        Some(ZenDbValue::Text(text)) => js_number(text) >= 1.0,
    };
    version_current
        && table_exists("zen_bookmarks_workspaces")
        && table_exists("zen_bookmarks_workspaces_changes")
}

/// Q2587 updateLastChangeTimestamp (:135-145) -- the stamp write.
///
/// `Date.now()` (:136) is ambient -- HOST-EXTRACTED as `now` (the B394
/// ??-defaults-in-port class inverted: the AMBIENT leg leaves the
/// port). The :now named binding (:143) is host-side; the port passes
/// the i64 positionally to the exec seam. The `await
/// this.promiseInitialized` ordering (:137 -- the stamp is read BEFORE
/// the await fires) is host-side (the B133 linearization).
pub fn update_last_change_timestamp(db_exec: impl FnOnce(&str, i64), now: i64) {
    db_exec(LAST_CHANGE_INSERT_SQL, now);
}

/// Q2588 getLastChangeTimestamp (:152-159) -- the cached read.
///
/// QUIRK K3: parseInt(value, 10) -- a leading-digits parse; a
/// digit-less value folds to NaN (the f64 return CARRIES it -- the JS
/// number domain has no Int-only form). Null stringifies "null" -> NaN.
/// An empty result takes the 0 leg (the ternary :158 precedes the
/// parse). The self-acquired connection (promiseDBConnection :153
/// BEFORE the promiseInitialized await :154) is host-side.
pub fn get_last_change_timestamp(query_cached_rows: impl FnOnce(&str) -> Vec<ZenDbRow>) -> f64 {
    let rows = query_cached_rows(LAST_CHANGE_SELECT_SQL);
    if rows.is_empty() {
        return 0.0;
    }
    match column_value(&rows[0], "value") {
        Some(ZenDbValue::Int(number)) => *number as f64,
        Some(ZenDbValue::Text(text)) => js_parse_int_radix10(text),
        Some(ZenDbValue::Null) | None => f64::NAN,
    }
}

/// Q2589 getBookmarkWorkspaces (:161-179) -- the per-guid read.
///
/// QUIRK K4: the try/catch leg (:174-176) is HOST-SIDE -- the seam is
/// TOTAL by contract (the host wires «execute; on throw ->
/// console.error("Error fetching bookmark workspaces:", e) + empty
/// rows»; the two-argument console.error is host-side per the
/// B256/B257 class). The port mirrors the EXPLICIT control flow: rows
/// -> map(getResultByName) (:178). The Vec<Option<String>> return
/// mirrors the JS array of RAW values (a null uuid would ride as
/// null -- the array-push context; the schema is TEXT NOT NULL so the
/// None leg is a divergence witness). The await/promiseDBConnection
/// legs (:162-163) are host-side.
pub fn get_bookmark_workspaces(
    query_rows: impl FnOnce(&str, &str) -> Vec<ZenDbRow>,
    bookmark_guid: &str,
) -> Vec<Option<String>> {
    let rows = query_rows(WORKSPACES_SQL, bookmark_guid);
    rows.iter()
        .map(|row| match column_value(row, "workspace_uuid") {
            Some(ZenDbValue::Text(text)) => Some(text.clone()),
            Some(ZenDbValue::Int(number)) => Some(number.to_string()),
            Some(ZenDbValue::Null) | None => None,
        })
        .collect()
}

/// Q2590 getBookmarkGuidsByWorkspace (:192-209) -- the grouped read.
///
/// The JS result OBJECT (uuid -> guid array) becomes a Vec of pairs in
/// INSERTION order (the B394 lesson: JS object key order rides). QUIRK
/// K5: a falsy GROUP_CONCAT (null OR "") folds to [] -- the ternary
/// (:205) precedes the split; split(",") KEEPS trailing empties (the
/// Rust split(',') matches). The GROUP BY guarantees unique uuid keys
/// -- the object-reassign collapse (last-wins, as in Q2591) is
/// unreachable here. The self-acquired connection is host-side.
pub fn get_bookmark_guids_by_workspace(
    query_rows: impl FnOnce(&str) -> Vec<ZenDbRow>,
) -> Vec<(String, Vec<String>)> {
    let rows = query_rows(GUIDS_SQL);
    rows.iter()
        .map(|row| {
            let key = js_stringify(column_value(row, "workspace_uuid"));
            let guids = match column_value(row, "bookmark_guids") {
                Some(ZenDbValue::Text(text)) if !text.is_empty() => {
                    text.split(',').map(str::to_string).collect()
                }
                _ => Vec::new(),
            };
            (key, guids)
        })
        .collect()
}

/// Q2591 getChangedIDs (:216-233) -- the changes read. NON-FLAT export
/// (the canonical-name collision -- module doc).
///
/// The JS changes OBJECT ("guid:uuid" -> {type, timestamp}) becomes a
/// Vec of triples in insertion order; the template key (:226) is
/// VERBATIM. QUIRK K6: the changes table has NO UNIQUE constraint -- a
/// duplicate key rides LAST-WINS holding the SECOND values while the
/// entry KEEPS its first-insert position (the JS object reassign). The
/// timestamp folds the i64 domain (schema INTEGER NOT NULL -- a
/// non-Int leg is a divergence witness, folds to 0). The
/// self-acquired connection is host-side.
pub fn get_changed_ids(
    query_rows: impl FnOnce(&str) -> Vec<ZenDbRow>,
) -> Vec<(String, String, i64)> {
    let rows = query_rows(CHANGES_SQL);
    let mut changes: Vec<(String, String, i64)> = Vec::new();
    for row in &rows {
        let key = format!(
            "{}:{}",
            js_stringify(column_value(row, "bookmark_guid")),
            js_stringify(column_value(row, "workspace_uuid"))
        );
        let change_type = js_stringify(column_value(row, "change_type"));
        let timestamp = match column_value(row, "timestamp") {
            Some(ZenDbValue::Int(number)) => *number,
            _ => 0,
        };
        match changes
            .iter_mut()
            .position(|(existing, _, _)| *existing == key)
        {
            Some(slot) => changes[slot] = (key, change_type, timestamp),
            None => changes.push((key, change_type, timestamp)),
        }
    }
    changes
}

/// Q2592 clearChangedIDs (:238-246) -- the changes-table wipe.
///
/// The withConnectionWrapper(label, callback) nesting rides: the port
/// passes the VERBATIM label (:241) + a callback that forwards the
/// VERBATIM DELETE SQL (:243) to the connection execute leg (host-side
/// -- the wrapper acquires the connection and invokes the callback).
/// The `await this.promiseInitialized` ordering (:239) is host-side
/// (the B133 linearization).
pub fn clear_changed_ids(
    with_connection_wrapper: impl FnOnce(&str, &mut dyn FnMut(&mut dyn FnMut(&str))),
) {
    with_connection_wrapper(CLEAR_LABEL, &mut |execute| {
        execute(CHANGES_DELETE_SQL);
    });
}
