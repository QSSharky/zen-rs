// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The SYNC family wirings — slice 1 of the ZenSpacesSync
//! family (the canonical/digest cluster of
//! ZenSpacesSyncModel.sys.mjs: syncableIconUrl Q2942 +
//! sortedClone Q2943 + canonicalJSON Q2944 + recordDigest
//! Q2945). ALL FOUR ports are PURE — the zero-leg form (the
//! result-only comparison; the empty legs vec rides the
//! compare).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::sync::model::{canonical_json, record_digest, sorted_clone, syncable_icon_url};

/// The Q2942 syncableIconUrl wiring — the falsy guard (the JS
/// `!icon || typeof icon !== "string"` — the typeof check is
/// HOST-RESOLVED, the Rust domain is &str) + the
/// moz-remote-image: branch (the simple split on «url=» — the
/// percent-decoding is NOT ported, the documented
/// simplification) + LOCAL_ICON_PROTOCOLS (data:, chrome:,
/// about:, resource:) VERBATIM. Result: the string (the empty
/// string = rejected).
pub(in crate::host::equivalence) fn wire_sync_model_syncable_icon_url(spec: &TraceSpec) -> Verdict {
    let icon: String = serde_json::from_value(spec.call["icon"].clone())
        .expect("the syncable_icon_url trace carries the icon");
    let answer = syncable_icon_url(&icon);
    let actual = serde_json::to_value(answer).expect("the String serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2943 sortedClone wiring — the Array branch keeps the
/// ORDER (probe C6) + the truthy-object branch sorts the keys +
/// recurses + the leaf passthrough (the undefined domain is
/// HOST-RESOLVED — Null rides, probe C5; the null guard
/// excludes null from the object branch — probe C4). Result:
/// the Value (the order-insensitive compare — the key order
/// becomes observable via canonical_json).
pub(in crate::host::equivalence) fn wire_sync_model_sorted_clone(spec: &TraceSpec) -> Verdict {
    let value: serde_json::Value = serde_json::from_value(spec.call["value"].clone())
        .expect("the sorted_clone trace carries the value");
    let answer = sorted_clone(&value);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2944 canonicalJSON wiring — JSON.stringify(sortedClone
/// (value)) — the deterministic serialization with the
/// recursively sorted keys; the STRING form makes the key
/// order OBSERVABLE; the serde_json::to_string compact form
/// matches for the ASCII/integer domains. QUIRK (note C14(4)
/// of the sortedClone docs): the integer-like keys — the Rust
/// BTreeMap sorts the BYTES lexicographic while the JS engine
/// renormalizes them to the NUMERIC order — recorded, NOT
/// fixed (the trace pins the RUST value).
pub(in crate::host::equivalence) fn wire_sync_model_canonical_json(spec: &TraceSpec) -> Verdict {
    let value: serde_json::Value = serde_json::from_value(spec.call["value"].clone())
        .expect("the canonical_json trace carries the value");
    let answer = canonical_json(&value);
    let actual = serde_json::to_value(answer).expect("the String serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2945 recordDigest wiring — the SHA-256 of
/// canonicalJSON({kind, data}) -> base64 (the JS rides
/// nsICryptoHash; the Rust rides sha2 + base64 STANDARD — the
/// same algorithm); the payload keys sort (data < kind).
pub(in crate::host::equivalence) fn wire_sync_model_record_digest(spec: &TraceSpec) -> Verdict {
    let kind: String = serde_json::from_value(spec.call["kind"].clone())
        .expect("the record_digest trace carries the kind");
    let data: serde_json::Value = serde_json::from_value(spec.call["data"].clone())
        .expect("the record_digest trace carries the data");
    let answer = record_digest(&kind, &data);
    let actual = serde_json::to_value(answer).expect("the String serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}
