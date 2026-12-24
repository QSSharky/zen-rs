// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The LIVE-FOLDER (singular) family wirings —
//! src/zen/live-folders/ZenLiveFolder.sys.mjs (344 lines): the
//! base live-folder provider class. Slice 1 (INTEGRATION-175):
//! SEVEN pub ports — the family DONE-tier (refresh Q1827 / stop
//! Q1829 / #fetchLiveFolder Q1830 / onActionButtonClick Q1833 /
//! requestSave Q1834 / sniffCharset Q1836 /
//! normalizeAndValidateEncodingLabel Q1837; the SIX NS rows stay
//! layer 5, UNTOUCHED: fetchItems Q1825 / getMetadata Q1826 (the
//! abstract stubs) / start Q1828 / options Q1831 / onOptionTrigger
//! Q1832 / fetch Q1835). The ports live in
//! src/zen/live_folders/live_folder.rs (:95/:125/:155/:203/:49/
//! :298/:231 — 367 lines). The SIBLING family is the MANAGER side
//! (ZenLiveFoldersManager — b163, FIFTEEN ports wired under the
//! zen_live_folders_* keys; the item-side witness bins SHARE the
//! zen_live_folders_* bin prefix — the _item suffix marks the
//! onActionButtonClick bin). The wire prefix live_folder_* is
//! FREE (verified against the registry — no collision).
//!
//! The leg conventions: refresh legs = disarm/fetch/arm PER call
//! (the R1 order; the arm fires EVEN on a null result — R3); stop
//! legs = disarm per Some task (the null GATE — S2); fetch legs =
//! fetch-items then (ok) save + dispatch:{id}:{last_fetched} /
//! (err) NOTHING; click legs = refresh per EXACT call;
//! request_save legs = EMPTY (the mocked callee — the observable
//! is the completion itself); sniff legs = decode-head:{len} +
//! validate:{label} per normalize call; normalize legs =
//! validate:{trimmed} when the label is non-empty.
//!
//! The RESULT conventions: refresh = "items"/null (the fetch
//! outcome of the LAST call); stop = null; fetch =
//! {result, last_fetched} (the state observable — the mutation
//! lands BEFORE save; the dispatch leg SEES the mutated state);
//! click = null; request_save = "done"; sniff = the charset
//! string; normalize = the label / "" / null.
//!
//! The HOST-SIDE stands: the KNOWN-labels validate map (the probe
//! table utf-8/UTF-8/utf-16/iso-8859-1 + the "weird" -> "" entry
//! pinning the N7/C8 truthy-gate split); the windows-1252 decode
//! stand-in (String::from_utf8_lossy — identical for the ASCII
//! pins); the DeferredTask handle (#task — HOST-SIDE; disarm/arm
//! are functional seams); the async barriers HOST-RESOLVED
//! (B406 — the mirrors are synchronous; the call ORDER is the
//! pin).
//!
//! The QUIRKS (RECORDED, not fixed): (1) refresh R4 — the JS
//! throw-escape leg (a throwing fetch seam ESCAPES refresh; the
//! arm NEVER runs) is host-resolved (the Rust seam is TOTAL); R5
//! — #task starts null, refresh() BEFORE start() throws TypeError
//! in the JS (ungated dereference — a host-contract violation);
//! (2) the stop GATE vs the refresh UNGATED dereference
//! asymmetry — recorded, NOT unified; (3) the fetch catch{}
//! SWALLOWS ANY throw -> null (the error type unobservable; the
//! base stub ALWAYS Errs — Q1825; the wire calls the REAL
//! fetch_items port for the base_stub cell); the JS catch ALSO
//! wraps the post-fetch body (the Rust seams are TOTAL —
//! recorded); (4) click — the SINGLE VERBATIM case
//! "zen-live-folder-failed-fetch", case-sensitive, NO default
//! (nullish/other ids silent); (5) request_save — the delegation
//! to the MOCKED save_state (the delegation shape IS the whole
//! contract — the Q0997 precedent territory); (6) sniff — the
//! BOM table VERBATIM (the length gates >= 3 / >= 2; BE before
//! LE), the meta scan PRECEDES the header (the misconfigured-
//! server heuristic), the truthy gates ("" is FALSY — skipped),
//! the 8KB boundary (Math.min(len, 8192)), the JS catch
//! fall-through host-resolved; (7) normalize — the trim PRECEDES
//! the gate; the seam result rides VERBATIM (N7 — Some("") stays
//! Some(""); the caller truthy gate is THAT leg's business); the
//! JS <WS> trim includes U+200B/U+FEFF vs the Rust trim excludes
//! them — pathological-label-only, recorded.
//!
//! The witness contract — the SEVEN port-phase bins (they ARE
//! the contract table): refresh 8 (R1-R5) / stop 7 (S1-S3) /
//! fetch_live_folder 9 (F1-F6) / on_action_button_click_item 7
//! (A1-A3) / request_save 7 / sniff_charset 16 (C1-C13) /
//! normalize_and_validate_encoding_label 9 (N1-N7) — 63 tests
//! (the b411 probe family). The generator pins the replica
//! against the bins (76 pin checks transcribed from the 63 bin
//! tests) and the emitted cells cross-check it (52 — the
//! observables: result + leg order; TOTAL 128 checks).

use crate::zen::live_folders::live_folder::on_action_button_click;
use crate::zen::live_folders::{
    fetch_items, fetch_live_folder, normalize_and_validate_encoding_label, refresh, request_save,
    sniff_charset, stop, LiveFolder, LiveFolderItems, LiveFolderProviderError, LiveFolderState,
    ZenLiveFoldersManager,
};

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};

use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

/// The KNOWN-labels validate map — the host-side TextDecoder
/// stand-in (the probe mirror: known labels normalize; unknown ->
/// None mirrors the constructor throw). The "weird" -> "" entry
/// pins the N7/C8 truthy-gate split (Some("") is FALSY at the
/// caller — the normalize leg itself rides it VERBATIM).
fn known_charset(label: &str) -> Option<String> {
    match label {
        "utf-8" => Some("utf-8".to_owned()),
        "UTF-8" => Some("utf-8".to_owned()),
        "utf-16" => Some("utf-16".to_owned()),
        "iso-8859-1" => Some("iso-8859-1".to_owned()),
        "weird" => Some(String::new()),
        _ => None,
    }
}

/// The windows-1252 decode stand-in — String::from_utf8_lossy
/// (identical for the ASCII pins; the non-UTF8 BOM bytes never
/// reach the scan leg — the BOM gates fire first).
fn decode_head_lossy(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// The hex fact reader — the trace carries the response bytes as
/// a hex string (the sniff_charset input; the empty string = the
/// len-0 cell).
fn bytes_from_hex(hex: &str) -> Vec<u8> {
    let b = hex.as_bytes();
    let mut out = Vec::with_capacity(b.len() / 2);
    let mut i = 0;
    while i + 1 < b.len() {
        let hi = (b[i] as char)
            .to_digit(16)
            .expect("the live_folder traces carry the hex bytes");
        let lo = (b[i + 1] as char)
            .to_digit(16)
            .expect("the live_folder traces carry the hex bytes");
        out.push((hi * 16 + lo) as u8);
        i += 2;
    }
    out
}

/// The folder builder — the witness-bin folder() mirror (the
/// base-class carrier: the id + the fresh state; the manager
/// handle rides Arc::new(ZenLiveFoldersManager::new())).
fn folder_from_facts(id: &str, initial_last_fetched: u64) -> LiveFolder {
    LiveFolder {
        id: id.to_owned(),
        type_: "rss".to_owned(),
        state: LiveFolderState {
            interval: 0,
            last_fetched: initial_last_fetched,
            options: HashMap::new(),
            last_error_id: None,
        },
        tabs_state: Vec::new(),
        manager: Arc::new(ZenLiveFoldersManager::new()),
    }
}

/// The Q1827 refresh wiring (:29-34): the async re-schedule —
/// disarm THEN fetch THEN arm per call; the arm fires EVEN when
/// the fetch result is null (R3 — no early exit); the result
/// rides the fetch outcome (the LAST call — the repeated cells
/// pin the leg DOUBLING). The #task handle rides HOST-SIDE (the
/// seams are functional). QUIRK (R4/R5): the JS throw-escape and
/// the null-task TypeError are host-resolved (recorded).
pub(in crate::host::equivalence) fn wire_live_folder_refresh(spec: &TraceSpec) -> Verdict {
    let calls: u64 = serde_json::from_value(spec.call["calls"].clone())
        .expect("the live_folder traces carry the calls count");
    let fetch_outcome: String = serde_json::from_value(spec.call["fetch_outcome"].clone())
        .expect("the live_folder traces carry the fetch_outcome fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let mut result = serde_json::json!(null);
    for _ in 0..calls {
        let outcome = fetch_outcome.clone();
        let out = refresh(
            || legs.borrow_mut().push("disarm".to_owned()),
            || {
                legs.borrow_mut().push("fetch".to_owned());
                if outcome == "some" {
                    Some(LiveFolderItems)
                } else {
                    None
                }
            },
            || legs.borrow_mut().push("arm".to_owned()),
        );
        result = if out.is_some() {
            serde_json::json!("items")
        } else {
            serde_json::json!(null)
        };
    }
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1829 stop wiring (:67-71): the gated disarm — Some task
/// -> disarm x1; None (the JS null) -> 0 calls, NO throw (the S2
/// gate — the refresh asymmetry, recorded NOT unified).
pub(in crate::host::equivalence) fn wire_live_folder_stop(spec: &TraceSpec) -> Verdict {
    let tasks: Vec<String> = serde_json::from_value(spec.call["tasks"].clone())
        .expect("the live_folder traces carry the tasks sequence");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    for task in &tasks {
        if task == "some" {
            let disarm = || legs.borrow_mut().push("disarm".to_owned());
            stop(Some(&disarm));
        } else {
            stop(None);
        }
    }
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1830 #fetchLiveFolder wiring (:73-84): the fetch leg —
/// the ok sequence fetch-items -> state mutation (now_ms
/// VERBATIM) -> save -> dispatch:{id}:{last_fetched} (the
/// dispatch seam SEES the mutated state); ANY Err (incl. the
/// base stub — the wire calls the REAL fetch_items port, which
/// ALWAYS Errs: Q1825) -> null with the state UNTOUCHED and the
/// save/dispatch seams silent (the catch{} swallows — the error
/// type unobservable). The RESULT carries the state observable
/// {result, last_fetched}.
pub(in crate::host::equivalence) fn wire_live_folder_fetch_live_folder(
    spec: &TraceSpec,
) -> Verdict {
    let id: String = serde_json::from_value(spec.call["id"].clone())
        .expect("the live_folder traces carry the folder id");
    let initial: u64 = serde_json::from_value(spec.call["initial_last_fetched"].clone())
        .expect("the live_folder traces carry the initial last_fetched");
    let calls: Vec<Value> = serde_json::from_value(spec.call["calls"].clone())
        .expect("the live_folder traces carry the calls sequence");
    let mut live = folder_from_facts(&id, initial);
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let mut result = serde_json::json!({
        "result": serde_json::json!(null),
        "last_fetched": initial,
    });
    for call in &calls {
        let now_ms: u64 = serde_json::from_value(call["now_ms"].clone())
            .expect("the live_folder traces carry the now_ms fact");
        let outcome: String = serde_json::from_value(call["outcome"].clone())
            .expect("the live_folder traces carry the call outcome");
        let fetch_seam = || -> Result<LiveFolderItems, LiveFolderProviderError> {
            legs.borrow_mut().push("fetch-items".to_owned());
            if outcome == "base_stub" {
                // the REAL Q1825 stub port — ALWAYS Errs (F6)
                fetch_items().map(|()| LiveFolderItems)
            } else if outcome == "ok" {
                Ok(LiveFolderItems)
            } else {
                Err(LiveFolderProviderError)
            }
        };
        let save_seam = || legs.borrow_mut().push("save".to_owned());
        let dispatch_seam = |f: &LiveFolder, _items: &LiveFolderItems| {
            legs.borrow_mut()
                .push(format!("dispatch:{}:{}", f.id, f.state.last_fetched));
        };
        let out = fetch_live_folder(&mut live, now_ms, fetch_seam, save_seam, dispatch_seam);
        result = serde_json::json!({
            "result": if out.is_some() {
                serde_json::json!("items")
            } else {
                serde_json::json!(null)
            },
            "last_fetched": live.state.last_fetched,
        });
    }
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1833 onActionButtonClick wiring (:112-119): the item-side
/// action dispatcher — the SINGLE VERBATIM case
/// "zen-live-folder-failed-fetch" (case-sensitive, NO default);
/// any other/nullish id passes silently. The callee refresh()
/// rides the BARE dispatch seam (the B410 delete_folder ->
/// save_state precedent). NON-FLAT port path (the flat name is
/// OWNED by the B410 manager-side port).
pub(in crate::host::equivalence) fn wire_live_folder_on_action_button_click(
    spec: &TraceSpec,
) -> Verdict {
    let error_id: Option<String> = serde_json::from_value(spec.call["error_id"].clone())
        .expect("the live_folder traces carry the error_id fact");
    let calls: u64 = serde_json::from_value(spec.call["calls"].clone())
        .expect("the live_folder traces carry the calls count");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    for _ in 0..calls {
        on_action_button_click(error_id.as_deref(), || {
            legs.borrow_mut().push("refresh".to_owned());
        });
    }
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1834 requestSave wiring (:121-123): the unconditional
/// delegation to the ported save_state (the AS-IS MOCKED
/// `save_state(&self)` — the delegation shape IS the whole
/// contract; the Q0997 precedent territory). The observable is
/// the completion itself — the legs EMPTY, the result "done".
pub(in crate::host::equivalence) fn wire_live_folder_request_save(spec: &TraceSpec) -> Verdict {
    let invocations: u64 = serde_json::from_value(spec.call["invocations"].clone())
        .expect("the live_folder traces carry the invocations count");
    let manager = ZenLiveFoldersManager::new();
    for _ in 0..invocations {
        request_save(&manager);
    }
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!("done")),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1836 sniffCharset wiring (:266-323): the 4-step charset
/// chain — (1) the BOM table VERBATIM (EF BB BF -> utf-8; FE FF
/// -> utf-16be; FF FE -> utf-16le; the length gates + the BE-
/// before-LE order); (2) the first-8KB meta scan (the decode
/// stand-in + the TWO static regexes, charset BEFORE http-equiv;
/// the capture rides VERBATIM through normalize); (3) the header
/// charset (the "" default host-resolved; the truthy gate);
/// (4) the "utf-8" default. The legs: decode-head:{len} +
/// validate:{label} per call (the BOM cells carry NO legs — the
/// gates fire before the scan).
pub(in crate::host::equivalence) fn wire_live_folder_sniff_charset(spec: &TraceSpec) -> Verdict {
    let bytes_hex: String = serde_json::from_value(spec.call["bytes_hex"].clone())
        .expect("the live_folder traces carry the bytes_hex fact");
    let header_charset: String = serde_json::from_value(spec.call["header_charset"].clone())
        .expect("the live_folder traces carry the header_charset fact");
    let bytes = bytes_from_hex(&bytes_hex);
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let decode = |b: &[u8]| -> String {
        legs.borrow_mut().push(format!("decode-head:{}", b.len()));
        decode_head_lossy(b)
    };
    let validate = |l: &str| -> Option<String> {
        legs.borrow_mut().push(format!("validate:{}", l));
        known_charset(l)
    };
    let result = sniff_charset(&bytes, &header_charset, &decode, &validate);
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1837 normalizeAndValidateEncodingLabel wiring (:331-343):
/// the charset-label validator — (label || "").trim() -> falsy
/// (empty) -> None (the validate seam NEVER runs); otherwise the
/// TextDecoder stand-in validates + normalizes — the seam result
/// rides VERBATIM (N7 — Some("") stays Some(""); the caller
/// truthy gate is THAT leg's business).
pub(in crate::host::equivalence) fn wire_live_folder_normalize_and_validate_encoding_label(
    spec: &TraceSpec,
) -> Verdict {
    let label: String = serde_json::from_value(spec.call["label"].clone())
        .expect("the live_folder traces carry the label operand");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let validate = |l: &str| -> Option<String> {
        legs.borrow_mut().push(format!("validate:{}", l));
        known_charset(l)
    };
    let out = normalize_and_validate_encoding_label(&label, &validate);
    let result = match out {
        Some(s) => serde_json::json!(s),
        None => serde_json::json!(null),
    };
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
