// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The RSS-PROVIDER family wirings —
//! src/zen/live-folders/providers/RssLiveFolder.sys.mjs (316 lines):
//! the RSS live-folder provider subclass. Slice 1 (INTEGRATION-176):
//! SEVEN pub ports — the family DONE-tier (fetchItems Q1885 /
//! _buildRadioOption Q1888 / _buildItemLimitOptions Q1889 /
//! _buildTimeRangeOptions Q1891 / options Q1893 / getMetadata Q1894 /
//! serialize Q1898; the SEVEN NS rows stay layer 5, UNTOUCHED: map
//! Q1886/Q1890/Q1892 — THREE name-colliding inline arrows / filter
//! Q1887 / promptForFeedUrl Q1895 / getMetadata Q1896 — the instance
//! delegate / onOptionTrigger Q1897). The ports live in
//! src/zen/live_folders/rss_provider.rs (:96/:134/:173/:248/:284 —
//! 288 lines) + the TWO base-stub positions (src/zen/live_folders/
//! live_folder.rs :31/:37). The SIBLING family is the base class
//! (ZenLiveFolder — b175, SEVEN ports wired under the live_folder_*
//! keys) + the MANAGER side (ZenLiveFoldersManager — b163, FIFTEEN
//! ports under zen_live_folders_*); the witness bins SHARE the
//! zen_live_folders_* bin prefix. The wire prefix rss_provider_* is
//! FREE (verified against the registry — no collision).
//!
//! The leg conventions: legs EMPTY for ALL SEVEN ports — the ports
//! are PURE data-builders + the TWO stubs (no seams exist: no
//! arguments carry a callback, no carrier to touch; the request_save
//! b175 precedent — the observable is the RESULT itself).
//!
//! The RESULT conventions: fetch_items/get_metadata = {"error":
//! message} (the Err side — the message rides VERBATIM, 13 bytes;
//! the Ok side UNREACHABLE at the stub positions); build_radio_option
//! = the record {type, key, value, l10n_id, l10n_args, checked};
//! build_item_limit_options/build_time_range_options = the entry
//! arrays (the separator record {type: "separator"}); options = the
//! 3-entry settings array (the feedURL leg options: null);
//! serialize = {"state": N} (the envelope).
//!
//! The HOST-SIDE stands: the state values ride HOST-EXTRACTED facts
//! (None = the undefined leg — the constructor defaults ?? 10 / ?? 0
//! are host-side); the `checked` leg is the STRICT === (the state
//! read is host-side, the === is PORT-side); the DOMParser/
//! Services.io/PlacesUtils/l10n/Services.prompt territory of the
//! REAL provider bodies (fetchItems :29-107 / the static
//! getMetadata :186-235 / promptForFeedUrl :237-266 / onOptionTrigger
//! :275-309) is host-side — NOT ported (the stub positions record
//! it; the bin family-pins hold the sisters' names).
//!
//! The QUIRKS (RECORDED, not fixed): (1) the CANONICAL-NAME
//! COLLISION — the queue rows fetchItems Q1885 / getMetadata Q1894
//! (the RssLiveFolder family) attribute BY NAME to the BASE-STUB
//! ports (live_folder.rs :31/:37 — the Q1825/Q1826 positions); the
//! real provider behavior (the XML parse / the fetch-and-meta
//! pipeline) is host-territory and recorded, NOT fabricated — the
//! stub contract is the unconditional Err "Unimplemented" (13 bytes,
//! the zero-sized error); (2) build_radio_option — the `checked`
//! leg is the STRICT === (Some(v)==v true / None false / Some(0)==0
//! true — the zero edge is NOT coerced, unlike a falsy check); the
//! type leg is PORT-OWNED VERBATIM "radio"; (3) build_item_limit_
//! options — the entries [5,10,25,50] are PORT-OWNED VERBATIM + the
//! composition with the radio sibling is IN-PORT (the B175 affinity);
//! (4) build_time_range_options — the HOUR_MS/DAY_MS constants are
//! VERBATIM; the ALL-TIME entry is FIRST (value 0, NO args leg); the
//! SEPARATOR sits at index 1; the isDays branch ("days" in entry)
//! selects the days id + {days} args vs the hours id + {hours} args;
//! the JS `1 * HOUR_MS` no-op factor is carried as HOUR_MS (the
//! clippy no-effect lint — the VALUE is identical); the entries are
//! strictly increasing (the list order IS the display order);
//! (5) options — NON-FLAT: the flat `options` name belongs to the
//! base Q1831 stub + the B398 github triple Q1881 (the glob-
//! collision trio); access via rss_provider::options; the feedURL
//! entry NEVER carries an options leg (the disjoint shape);
//! (6) serialize — the flat name is unique crate-wide (the Github
//! sibling Q1884 :425 — a DIFFERENT body — keeps the future flat
//! claim; the B190 guard); the state rides as an OPAQUE host handle
//! (identity pass-through — the port WRAPS, never inspects; the zero
//! handle still wraps); (7) the static getMetadata (url, window)
//! signature belongs to Q1894 (recorded, not ported — the base stub
//! position owns the name); the instance delegate Q1896 is NS
//! layer 5.
//!
//! The witness contract — the SEVEN family bins (they ARE the
//! contract table): fetch_items 7 / get_metadata 7 /
//! build_radio_option 10 (R1-R10) / build_item_limit_options 9
//! (L1-L9) / build_time_range_options 13 (T1-T11 + the 2 branch
//! sweeps) / rss_options 8 (O1-O8) / serialize 7 (S1-S7) — 61 tests
//! (the b355 probe family). The generator pins the replica against
//! the bins (61 pin checks transcribed from the 61 bin tests) and
//! the emitted cells cross-check it (42 — the observables: the
//! result + the leg order; TOTAL 103 checks).

use crate::zen::live_folders::rss_provider::options;
use crate::zen::live_folders::{
    build_item_limit_options, build_radio_option, build_time_range_options, fetch_items,
    get_metadata, serialize, LiveFolderOption, RadioOption, SettingsOption,
};

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};

use serde_json::Value;
use std::collections::BTreeMap;

/// The l10n-args JSON leg — the BTreeMap object rides VERBATIM;
/// the absent leg (the all-time entry shape) is null.
fn args_to_json(args: &Option<BTreeMap<String, i64>>) -> Value {
    match args {
        Some(m) => Value::Object(
            m.iter()
                .map(|(k, v)| (k.clone(), Value::from(*v)))
                .collect(),
        ),
        None => Value::Null,
    }
}

/// The radio-record JSON leg — the six-field shape {type, key,
/// value, l10n_id, l10n_args, checked}.
fn radio_to_json(r: &RadioOption) -> Value {
    serde_json::json!({
        "type": r.type_,
        "key": r.key,
        "value": r.value,
        "l10n_id": r.l10n_id,
        "l10n_args": args_to_json(&r.l10n_args),
        "checked": r.checked,
    })
}

/// The nested-option JSON leg — a radio record OR the separator
/// record {type: "separator"} (the time-range list only).
fn option_to_json(o: &LiveFolderOption) -> Value {
    match o {
        LiveFolderOption::Radio(r) => radio_to_json(r),
        LiveFolderOption::Separator => serde_json::json!({"type": "separator"}),
    }
}

/// The settings-entry JSON leg — {l10n_id, key, options?} (the
/// feedURL entry carries NO options leg -> null).
fn settings_to_json(s: &SettingsOption) -> Value {
    let options_value = match &s.options {
        Some(v) => Value::Array(v.iter().map(option_to_json).collect()),
        None => Value::Null,
    };
    serde_json::json!({
        "l10n_id": s.l10n_id,
        "key": s.key,
        "options": options_value,
    })
}

/// The Q1885 fetch_items wiring (the base-stub position,
/// live_folder.rs:31): the stub contract is the UNCONDITIONAL Err —
/// the message rides VERBATIM ("Unimplemented", 13 bytes); the Ok
/// side is UNREACHABLE (the bin family-pin records the sisters'
/// names: the real async fetchers are host-territory). Legs EMPTY
/// (no seams — the throw precedes every statement).
pub(in crate::host::equivalence) fn wire_rss_provider_fetch_items(spec: &TraceSpec) -> Verdict {
    let invocations: u64 = serde_json::from_value(spec.call["invocations"].clone())
        .expect("the rss_provider traces carry the invocations count");
    let mut message = String::new();
    for _ in 0..invocations {
        // the Ok side is UNREACHABLE at the stub position
        // (bin-pinned) — the stub has no return path; only the
        // Err side carries the verbatim message.
        if let Err(e) = fetch_items() {
            message = e.message().to_owned();
        }
    }
    let result = serde_json::json!({"error": message});
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1894 get_metadata wiring (the base-stub position,
/// live_folder.rs:37): the SAME stub contract — the unconditional
/// Err, the message VERBATIM; the static (url, window) signature
/// belongs to the queue row (recorded, not ported — the base stub
/// position owns the name; the instance delegate Q1896 is NS).
pub(in crate::host::equivalence) fn wire_rss_provider_get_metadata(spec: &TraceSpec) -> Verdict {
    let invocations: u64 = serde_json::from_value(spec.call["invocations"].clone())
        .expect("the rss_provider traces carry the invocations count");
    let mut message = String::new();
    for _ in 0..invocations {
        // the Ok side is UNREACHABLE at the stub position
        // (bin-pinned) — the stub has no return path; only the
        // Err side carries the verbatim message.
        if let Err(e) = get_metadata() {
            message = e.message().to_owned();
        }
    }
    let result = serde_json::json!({"error": message});
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1888 build_radio_option wiring (rss_provider.rs:96): the
/// radio RECORD builder — the type leg PORT-OWNED VERBATIM "radio" +
/// the key/value/l10nId/l10nArgs fields travel VERBATIM + the
/// `checked` leg is the STRICT === (the state value is
/// HOST-EXTRACTED; None -> false; Some(0) === 0 true — the zero edge
/// is NOT coerced). Legs EMPTY (pure builder).
pub(in crate::host::equivalence) fn wire_rss_provider_build_radio_option(
    spec: &TraceSpec,
) -> Verdict {
    let key: String = serde_json::from_value(spec.call["key"].clone())
        .expect("the rss_provider traces carry the key operand");
    let value: i64 = serde_json::from_value(spec.call["value"].clone())
        .expect("the rss_provider traces carry the value operand");
    let l10n_id: String = serde_json::from_value(spec.call["l10n_id"].clone())
        .expect("the rss_provider traces carry the l10n_id operand");
    let l10n_args: Option<BTreeMap<String, i64>> =
        serde_json::from_value(spec.call["l10n_args"].clone())
            .expect("the rss_provider traces carry the l10n_args operand");
    let state_value: Option<i64> = serde_json::from_value(spec.call["state_value"].clone())
        .expect("the rss_provider traces carry the state_value operand");
    let out = build_radio_option(&key, value, &l10n_id, l10n_args, state_value);
    let result = radio_to_json(&out);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1889 build_item_limit_options wiring (rss_provider.rs:134):
/// the items-limit options — the entries [5,10,25,50] IN ORDER
/// (PORT-OWNED VERBATIM) + the id/l10n-args/key VERBATIM + the
/// composition with the radio sibling IN-PORT. `max_items` = the
/// HOST-EXTRACTED state (None = the undefined state — the
/// constructor default ?? 10 is host-side). Legs EMPTY.
pub(in crate::host::equivalence) fn wire_rss_provider_build_item_limit_options(
    spec: &TraceSpec,
) -> Verdict {
    let max_items: Option<i64> = serde_json::from_value(spec.call["max_items"].clone())
        .expect("the rss_provider traces carry the max_items operand");
    let out = build_item_limit_options(max_items);
    let result = Value::Array(out.iter().map(option_to_json).collect());
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1891 build_time_range_options wiring (rss_provider.rs:173):
/// the time-range options — the HOUR_MS/DAY_MS VERBATIM arithmetic +
/// the ALL-TIME entry FIRST (value 0, NO args leg) + the SEPARATOR
/// at index 1 + the entries [1h, 6h, 12h, 24h, 3d] with the isDays
/// branch. `time_range` = the HOST-EXTRACTED state. Legs EMPTY.
pub(in crate::host::equivalence) fn wire_rss_provider_build_time_range_options(
    spec: &TraceSpec,
) -> Verdict {
    let time_range: Option<i64> = serde_json::from_value(spec.call["time_range"].clone())
        .expect("the rss_provider traces carry the time_range operand");
    let out = build_time_range_options(time_range);
    let result = Value::Array(out.iter().map(option_to_json).collect());
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1893 options wiring (rss_provider.rs:248): the 3-entry
/// settings list — the feedURL entry (NO options leg -> null) + the
/// item-limit entry (composes the limit builder) + the time-range
/// entry (composes the time builder). NON-FLAT import (the flat
/// `options` name belongs to the base Q1831 stub + the B398 github
/// triple Q1881 — the glob-collision trio). Legs EMPTY.
pub(in crate::host::equivalence) fn wire_rss_provider_options(spec: &TraceSpec) -> Verdict {
    let max_items: Option<i64> = serde_json::from_value(spec.call["max_items"].clone())
        .expect("the rss_provider traces carry the max_items operand");
    let time_range: Option<i64> = serde_json::from_value(spec.call["time_range"].clone())
        .expect("the rss_provider traces carry the time_range operand");
    let out = options(max_items, time_range);
    let result = Value::Array(out.iter().map(settings_to_json).collect());
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1898 serialize wiring (rss_provider.rs:284): the
/// {state: this.state} ENVELOPE — the identity pass-through of the
/// opaque host handle (the port WRAPS, never inspects; the zero
/// handle still wraps — no truthiness leg). Flat import (the name
/// is unique crate-wide; the Github sibling Q1884 keeps the future
/// flat claim — the B190 guard). Legs EMPTY.
pub(in crate::host::equivalence) fn wire_rss_provider_serialize(spec: &TraceSpec) -> Verdict {
    let state: u64 = serde_json::from_value(spec.call["state"].clone())
        .expect("the rss_provider traces carry the state operand");
    let out = serialize(state);
    let result = serde_json::json!({"state": out.state});
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
