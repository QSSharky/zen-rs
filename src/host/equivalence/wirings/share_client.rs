// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The SHARE-CLIENT family wirings — INTEGRATION-190
//! (the THREE DONE queue rows over ZenShareClient.sys.mjs:
//! baseUrl Q2289 :67-69 + authHeaders Q2290 :71-78 +
//! pruneCache Q2299 :262-275 — lib.rs :36 + client_ops.rs
//! :39 + :97; the nsZenShareClient client units, B359).
//!
//! The getter row is the PURE delegation (the fixture URL rides
//! the closure carrier — the lazy.gBaseUrl host pref plumbing
//! :17-24 is host-side, NOT the row). The auth row: the TRUTHY
//! secret leg answers x-secret-key ALONE (:74-76 — the original
//! :72-73 prose: a secret key authorizes on its own, both keys
//! are NEVER sent); QUIRK (recorded NOT fixed): the JS
//! truthiness — the EMPTY string is falsy (the api leg) and
//! "0" is TRUTHY (the secret leg). The api key rides the host
//! seam (AppConstants.MOZ_MOZILLA_API_KEY) VERBATIM. The prune
//! row: the falsy expiresAt (None / "") keeps with the seam
//! NEVER running — a string runs the parse seam under the STRICT
//! greater-than rule (equal DROPS; None = NaN drops) — the
//! createdAt DESC sort (missing as 0, stable) — the delete-all +
//! re-insert capped at MAX_CACHE_ENTRIES = 200 (VERBATIM :36 —
//! the port-owned local constant, client_ops.rs :71). The parse seam
//! stands in for the host Date.parse with the f64 parse (the
//! probe convention — the seam answers ride the fixture
//! strings). NO witness bin for base_url (the size-3 pure
//! delegation — the b153 precedent). Witness: the TWO family
//! bins zen_share_client_{auth_headers,prune_cache}_tests
//! (19 tests — the bins ARE the contract table; the purity
//! probes stay witness-only).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::share::{auth_headers, base_url, prune_cache, ShareEntry};
use serde_json::Value;
use std::cell::RefCell;

/// The file-local string reader (the house f_* pattern).
fn f_str(call: &Value, key: &str) -> String {
    call[key]
        .as_str()
        .expect("the share-client trace carries the string field")
        .to_string()
}

/// The file-local optional-string reader (null OR absent -> None —
/// the host seam Option; the house f_* pattern).
fn f_opt_str(call: &Value, key: &str) -> Option<String> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(value) => Some(
            value
                .as_str()
                .expect("the share-client trace carries the optional string field")
                .to_string(),
        ),
    }
}

/// The file-local numeric reader (the house f_* pattern).
fn f_f64(call: &Value, key: &str) -> f64 {
    call[key]
        .as_f64()
        .expect("the share-client trace carries the numeric field")
}

/// The file-local optional-f64 reader (null OR absent -> None —
/// the createdAt Option field; a HOME-name duplicate -- the
/// compact_mode / zen_drag_and_drop precedents).
fn f_opt_f64(row: &Value, key: &str) -> Option<f64> {
    match row.get(key) {
        None | Some(Value::Null) => None,
        Some(value) => Some(
            value
                .as_f64()
                .expect("the share-client trace carries the optional numeric field"),
        ),
    }
}

/// The rows builder (the share-cache projection rows -> the
/// caller-owned Vec; NEW unique name).
fn f_share_rows(call: &Value) -> Vec<(String, ShareEntry)> {
    call["rows"]
        .as_array()
        .expect("the share-client trace carries the rows array")
        .iter()
        .map(|row| {
            let key = f_str(row, "key");
            let created_at = f_opt_f64(row, "created_at");
            let expires_at = f_opt_str(row, "expires_at");
            (
                key,
                ShareEntry {
                    created_at,
                    expires_at,
                },
            )
        })
        .collect()
}

/// The pruned-keys render (the record order IS the observable —
/// the delete-all + re-insert pin; NEW unique name).
fn render_keys(shares: &[(String, ShareEntry)]) -> Value {
    let keys: Vec<String> = shares.iter().map(|(key, _)| key.clone()).collect();
    serde_json::json!({
        "keys": keys,
    })
}

// ================================================================
// The getter row (Q2289 — pure delegation)
// ================================================================

/// The Q2289 base_url wiring — the PURE delegation (:67-69): the
/// fixture URL rides the closure carrier and comes back unchanged
/// (the lazy.gBaseUrl host pref — the plumbing is host-side, NOT
/// this row). NO witness bin (the size-3 pure delegation — the
/// b153 precedent).
pub(in crate::host::equivalence) fn wire_share_client_base_url(spec: &TraceSpec) -> Verdict {
    let host_base_url = f_str(&spec.call, "base_url");
    let out = base_url(|| host_base_url);
    let result = Value::String(out);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ================================================================
// The auth-headers row (Q2290)
// ================================================================

/// The Q2290 auth_headers wiring — the TRUTHY secret leg (:74-76)
/// vs the api leg (:77). QUIRK (recorded NOT fixed): the JS
/// truthiness — the EMPTY string is falsy (Some("") takes the api
/// leg) and the string "0" is TRUTHY (the secret leg). The api
/// key rides the host seam VERBATIM. NO legs (the row body has
/// no seam call).
pub(in crate::host::equivalence) fn wire_share_client_auth_headers(spec: &TraceSpec) -> Verdict {
    let secret_key = f_opt_str(&spec.call, "secret_key");
    let api_key = f_str(&spec.call, "api_key");
    let out = auth_headers(secret_key, api_key);
    let result = serde_json::json!({
        "header": out.header,
        "value": out.value,
    });
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ================================================================
// The cache-prune row (Q2299)
// ================================================================

/// The Q2299 prune_cache wiring — the filter (:264-267 — the
/// falsy expiresAt keeps seam-free; a string runs the parse seam
/// with the STRICT > now, equal DROPS, None = NaN drops) — the
/// sort (:268 — createdAt DESC, the missing as 0, stable) — the
/// delete-all + re-insert (:269-274 — capped at
/// MAX_CACHE_ENTRIES = 200). The parse seam stands in for the
/// host Date.parse with the f64 parse (the probe convention).
pub(in crate::host::equivalence) fn wire_share_client_prune_cache(spec: &TraceSpec) -> Verdict {
    let mut shares = f_share_rows(&spec.call);
    let now_ms = f_f64(&spec.call, "now_ms");
    let legs = RefCell::new(Vec::<String>::new());
    prune_cache(&mut shares, now_ms, |value| {
        legs.borrow_mut().push(format!("parse:{value}"));
        value.parse::<f64>().ok()
    });
    let observed = legs.borrow().clone();
    let result = render_keys(&shares);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
