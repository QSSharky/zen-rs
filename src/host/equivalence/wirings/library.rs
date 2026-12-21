// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The LIBRARY family wirings — ONE file per family (the
//! review-27 watch plan). The UTILS slice (INTEGRATION-45): the
//! thirteen zen_library_utils.rs ports — the early trio (Q1443
//! is_library_copy + Q1450 download_string + Q1452 is_blocked; the
//! FILE markers say Q1097/Q1104/Q1106 but the QUEUE canon says
//! Q1443/Q1450/Q1452 — the recorded discrepancy class, the queue
//! is canon) + the B327 file-type chain (Q1444 extension_of +
//! Q1445 content_type_of + Q1446 media_kind_of + Q1447
//! file_group_of + Q1448 can_draw_thumbnail) + the B350 status
//! trio (Q1451 join_download_status + Q1453 can_retry + Q1458
//! speed_text) + the B357 text pair (Q1449 blocked_text + Q1459
//! transfer_text). The observable: the result projection + the
//! `legs` sequence where a seam fires (the library-sections
//! convention reused); the PURE-shape ports carry the result
//! alone.
//!
//! FIXTURE route (this slice): the utils are module-level exports
//! with NO Lit-element internals — the browser probe COULD reach
//! them, but the traces are hand-fixture (the oracle role stays
//! read-only: the expected side is verified against the
//! ZenLibraryUtils.sys.mjs bodies and the port mirrors). The
//! witnesses: probe b327 (58/58 — the file-type chain), probe
//! b350 (27/27 — the status trio), probe b357 (29/29 — the text
//! pair), the early-batch probes (B005-B027 archive).
//!
//! The MEDIA-PREVIEW slice (INTEGRATION-48): the five
//! media_preview.rs ports — the open-state fold (Q1411
//! is_open; the module doc marker says Q1083 but the QUEUE canon
//! says Q1411 — the recorded discrepancy class REUSED from the
//! utils trio) + the item indexing (Q1412 item; the marker says
//! Q1084) + the keyframe shaping (Q1426 fade_out; the marker
//! says Q1399; the CHROME_OUT constant 0.25 rides VERBATIM) +
//! the stepper (Q1429 step — the B364 marker matches) + the
//! relative-date formatter (Q1433 relative_date — the B379
//! marker matches; the MS_PER_DAY constant rides the sections
//! import VERBATIM). The observable: the result projection +
//! the `legs` sequence where a seam fires (the utils-slice
//! convention reused); the PURE-shape ports (is_open/item/
//! fade_out) carry the result alone. The media-preview units
//! are private #members behind the Lit element — the browser
//! probe cannot reach them; the slice rides the SAME hand-
//! fixture route (the expected side verified against the
//! ZenLibraryMediaPreview.mjs bodies and the port mirrors).
//!
//! The ZEN-LIBRARY slice A (INTEGRATION-52): the fifteen
//! ZenLibrary.mjs accessor/state ports of zen_library.rs —
//! the carrier readers (activeSection Q1345 + activeTab
//! Q1344 + openProgress Q1346 + hasAdoptedButtons Q1348 +
//! createRenderRoot Q1377; the FILE markers say
//! Q1047/Q1040/Q1048/Q1050/Q1067 but the QUEUE canon says
//! Q1345/Q1338/Q1346/Q1348/Q1377 — the recorded discrepancy
//! class REUSED: the early markers ride the ZenDragAndDrop.js
//! NOT_STARTED rows) + the static-getter quartet
//! (isLibraryOpen Q1336 + isLibrarySlightlyOpen Q1337 +
//! libraryProgress Q1338 + libraryOnRight Q1339 — the
//! instance-Option + field-reader-seam template; the
//! ABSENCE asymmetry: None for isLibraryOpen versus the
//! coerced false for isLibrarySlightlyOpen) + the
//! hidden-tabs pipeline (Q1332; the split-trim-filter-dedup
//! chain) + the rail-sections filter (Q1333; the ||
//! short-circuit witness) + the customizing toggle (Q1334;
//! the flip-first order + the optional button leg) + the
//! isHidden setter (Q1342; the requestUpdate-first order) +
//! the compact-mode chain (Q1350; the && / ||
//! short-circuits) + the covers-window-buttons branch
//! (Q1351). The observable: the result projection + the
//! `legs` sequence where a seam fires (the utils-slice
//! convention reused); the PURE-shape ports carry the result
//! alone. The ZenLibrary units are private #members behind
//! the Lit element — the hand-fixture route (the expected
//! side verified against the ZenLibrary.mjs bodies and the
//! port mirrors).
//!
//! The ZEN-LIBRARY slice B (INTEGRATION-53): the fifteen
//! ZenLibrary.mjs motion/lifecycle ports — the animation
//! boundary (animate Q1364 — the call-site artifact; the
//! canon animateProgress Q1362 stays NOT_STARTED; the config
//! literal spring/720/47/1.2 rides the wire-side
//! SpringConfig); the close guard (Q1365 — the falsy-0
//! silent leg, the +0 target); the swipe-readiness predicate
//! (Q1366 — PURE; the indexOf sentinel; the RIGHT-side
//! SIGNED-domain quirk: an empty array with the right side
//! answers TRUE — RS4a); the animation-cancel hook (Q1372 —
//! UNCONDITIONAL, handle 0 fires too); the post-mount focus
//! hook (Q1381 — update-then-tell, the hook literal
//! VERBATIM); the tab-open guard (Q1385 — the double-bool
//! gate; the Q1126/Q2143 counterparts recorded); the
//! keep-open wrapper (Q1386 — TRUE first, the unconditional
//! finally reset, the Result propagation); the lifecycle
//! hook (Q1388 — the optional super gate); the library-ops
//! quartet (restoreWindowButtons Q1356, stopSwipe Q1371,
//! tellSection Q1391, updateMountedSections Q1392 — the FFI
//! manager read and the children list ride host-side); the
//! hidden-tab toggle (Q1335 — PURE data in out: the rail
//! guard, the pref join, the active-tab fix-up); the two
//! lazy getters (Q1329 and Q1330 — the getElementById
//! bodies, the ID literals VERBATIM). The observable: the
//! result projection + the `legs` sequence where a seam fires
//! (the slice-A convention reused); the PURE-shape ports
//! carry the result alone (readySwipeOpenLibrary,
//! toggleTabHidden). The hand-fixture route (the units are
//! private #members behind the Lit element; the expected side
//! verified against the ZenLibrary.mjs bodies and the port
//! mirrors).

use crate::zen::library::drag_and_drop;
use crate::zen::library::lazy_getter_app_content as lazy_app_content;
use crate::zen::library::lazy_getter_toast_container as lazy_toast_container;
use crate::zen::library::library_ops;
use crate::zen::library::media_preview;
use crate::zen::library::toggle_tab_hidden;
use crate::zen::library::zen_library;
use crate::zen::library::zen_library_utils as utils;

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};

use serde_json::Value;

/// The pure-result observable tail (the ZERO-SEAM ports: the
/// guards, the string helpers, the carriers — the result alone,
/// no seam observable; the library_sections family-local copy).
fn pure_verdict(spec: &TraceSpec, actual: Value) -> Verdict {
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The mime-fact table parse — {extension: answer | null}; the null
/// answer stands for the THROW the original catches (the
/// content_type_of :139-141 leg — probe ct:throw-cached).
fn parse_mime_table(raw: &Value) -> std::collections::BTreeMap<String, Option<String>> {
    serde_json::from_value(raw.clone()).expect("the utils traces carry the mime fact table")
}

/// Parse the error carrier — null (the `?.` nullish hop) or
/// {because: bool} (the injected member).
fn parse_error_carrier(raw: &Value) -> Option<utils::BlockedDownloadError> {
    if raw.is_null() {
        return None;
    }
    Some(utils::BlockedDownloadError {
        because_blocked_by_reputation_check: raw["because"]
            .as_bool()
            .expect("the error carrier carries the because boolean"),
    })
}

thread_local! {
    /// The recorded hasAttribute answer (the fn-pointer carrier
    /// shape forbids capture — the thread-scoped cell rides it;
    /// cargo-test threads isolate the state, the set-then-call
    /// sequence is same-thread).
    static COPY_ANSWER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The ambient leg log (the RefCell precedent — thread-scoped).
    static COPY_LOG: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The recorded fn-pointer seam — reads the thread answer + logs
/// the VERBATIM attribute argument (the leg string witnesses the
/// LIBRARY_COPY_ATTRIBUTE literal «zen-library-copy», the B227
/// class).
fn recorded_has_attribute(attr: &str) -> bool {
    COPY_LOG.with(|log| log.borrow_mut().push(format!("has_attribute:{attr}")));
    COPY_ANSWER.with(|answer| answer.get())
}

/// The utils is_library_copy wiring (Q1443 — ZenLibraryUtils.sys.mjs:74-76;
/// the FILE marker says Q1097 but the QUEUE canon says Q1443 —
/// Q1097 is allItems (ZenFolder.mjs), discrepancy recorded): the
/// double-nullish guard `!!target?.hasAttribute?.(ATTR)` — two hops
/// (target nullish → false; method nullish → false) then the answer
/// rides VERBATIM. The seam is a FN POINTER (the carrier shape —
/// NO capture): the recorded answer + the leg log ride the
/// thread-scoped cells (the ambient-mutable RefCell precedent,
/// thread-scoped — cargo-test threads isolate them); the attribute
/// literal is PORT-OWNED (LIBRARY_COPY_ATTRIBUTE — the B227
/// verbatim class, witnessed by the leg string).
pub(in crate::host::equivalence) fn wire_utils_is_library_copy(spec: &TraceSpec) -> Verdict {
    let target_raw = &spec.call["target"];
    // The answer is READ only when the method member EXISTS (the
    // nullish legs never reach the fn — the cell default is
    // unreachable through the guard).
    if let Some(flag) = target_raw.get("has_attribute").and_then(Value::as_bool) {
        COPY_ANSWER.with(|cell| cell.set(flag));
    }
    COPY_LOG.with(|log| log.borrow_mut().clear());
    // The TWO nullish hops: target nullish → the carrier None;
    // the method member rides the carrier's has_attribute None.
    let target = if target_raw.is_null() {
        None
    } else if target_raw["has_attribute"].is_null() {
        Some(utils::LibraryCopyTarget {
            has_attribute: None,
        })
    } else {
        Some(utils::LibraryCopyTarget {
            has_attribute: Some(recorded_has_attribute),
        })
    };
    let result = utils::is_library_copy(target);
    let observed = COPY_LOG.with(|log| log.borrow().clone());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The utils download_string wiring (Q1450 — ZenLibraryUtils.sys.mjs:209-211;
/// the FILE marker says Q1104 but the QUEUE canon says Q1450 —
/// Q1104 is unloadAllTabs (ZenFolder.mjs), discrepancy recorded):
/// the PURE pass-through `lazy.l10n.formatValueSync(id, args)` — the
/// seam closure records the id (the leg string) + the opaque args
/// handle when present; the recorded answer rides back VERBATIM.
/// The args shape {start, end} is a SEPARATE queue position (the
/// DownloadStringArgs(u64) opaque handle — the unit reads no
/// members; the :223 call-site shape is recorded, not constructed).
pub(in crate::host::equivalence) fn wire_utils_download_string(spec: &TraceSpec) -> Verdict {
    let id: String = serde_json::from_value(spec.call["id"].clone())
        .expect("the utils_download_string traces carry the id operand");
    let args: Option<u64> = serde_json::from_value(spec.call["args"].clone())
        .expect("the utils_download_string traces carry the args operand");
    let answer: String = serde_json::from_value(spec.call["format_answer"].clone())
        .expect("the utils_download_string traces carry the format_answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = utils::download_string(
        &|called_id, called_args| {
            let args_tail = match called_args {
                Some(handle) => format!("|{}", handle.0),
                None => String::new(),
            };
            legs.borrow_mut()
                .push(format!("format_value_sync:{called_id}{args_tail}"));
            answer.clone()
        },
        &id,
        args.map(utils::DownloadStringArgs),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The utils is_blocked wiring (Q1452 — ZenLibraryUtils.sys.mjs:231-233;
/// the FILE marker says Q1106 but the QUEUE canon says Q1452 —
/// Q1106 is on_click (ZenFolder.mjs), discrepancy recorded): the
/// `!!download.error?.becauseBlockedByReputationCheck` — the `?.`
/// hop folds into the Option carrier; NO seam (the carrier input is
/// the whole observable — the PURE shape).
pub(in crate::host::equivalence) fn wire_utils_is_blocked(spec: &TraceSpec) -> Verdict {
    let error = parse_error_carrier(&spec.call["error"]);
    let result = utils::is_blocked(utils::BlockedDownload { error });
    pure_verdict(spec, serde_json::json!(result))
}

/// The utils extension_of wiring (Q1444 — ZenLibraryUtils.sys.mjs:117-121):
/// the LAST path segment (BOTH separators — the split(/[/\\]/) pop)
/// lowercased; the `dot > 0` guard is STRICT — a leading-dot name
/// (.bashrc) has NO extension, a trailing dot slices to "" (probe
/// ext:dotfile / ext:trailing-dot); the directory part never leaks
/// (probe ext:dir-with-dot). PURE — no seams.
pub(in crate::host::equivalence) fn wire_utils_extension_of(spec: &TraceSpec) -> Verdict {
    let file_name: Option<String> = serde_json::from_value(spec.call["file_name"].clone())
        .expect("the utils_extension_of traces carry the file_name operand");
    let result = utils::extension_of(file_name.as_deref());
    pure_verdict(spec, serde_json::json!(result))
}

/// The utils content_type_of wiring (Q1445 — ZenLibraryUtils.sys.mjs:130-145):
/// the `!extension` guard answers "" BEFORE the mime seam runs
/// (probe ct:no-ext-calls); the caller-owned cache (the B089
/// precedent — the wiring owns it per call) absorbs the repeat
/// lookups; the seam answer rides the recorded table (the null
/// answer stands for the THROW the original catches — the catch
/// path caches "" exactly like an empty answer, probe
/// ct:throw-cached). The leg string witnesses the VERBATIM
/// extension argument.
pub(in crate::host::equivalence) fn wire_utils_content_type_of(spec: &TraceSpec) -> Verdict {
    let file_name: Option<String> = serde_json::from_value(spec.call["file_name"].clone())
        .expect("the utils_content_type_of traces carry the file_name operand");
    let mime = parse_mime_table(&spec.call["mime"]);
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let mut cache = std::collections::HashMap::new();
    let result = utils::content_type_of(
        file_name.as_deref(),
        |extension| {
            legs.borrow_mut().push(format!("mime_lookup:{extension}"));
            mime.get(extension)
                .expect("the utils traces record every consulted extension")
                .clone()
        },
        &mut cache,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The utils media_kind_of wiring (Q1446 — ZenLibraryUtils.sys.mjs:152-160):
/// the FIXED-order startsWith loop (image, video, audio — a content
/// type wins over the extension fallback even when the extension is
/// listed in EXTRA_KINDS — probe mk:image-before-video) + the
/// EXTRA_KINDS fallback re-deriving the extension through a SECOND
/// extension_of call (mirrored faithfully — both calls pure); a
/// name without a usable extension answers null (probe mk:no-ext —
/// the type is "" and EXTRA_KINDS holds no "" key). The mime seam
/// plus the caller-owned cache ride through content_type_of
/// unchanged.
pub(in crate::host::equivalence) fn wire_utils_media_kind_of(spec: &TraceSpec) -> Verdict {
    let file_name: Option<String> = serde_json::from_value(spec.call["file_name"].clone())
        .expect("the utils_media_kind_of traces carry the file_name operand");
    let mime = parse_mime_table(&spec.call["mime"]);
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let mut cache = std::collections::HashMap::new();
    let kind = utils::media_kind_of(
        file_name.as_deref(),
        |extension| {
            legs.borrow_mut().push(format!("mime_lookup:{extension}"));
            mime.get(extension)
                .expect("the utils traces record every consulted extension")
                .clone()
        },
        &mut cache,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(kind)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The utils file_group_of wiring (Q1447 — ZenLibraryUtils.sys.mjs:166-172):
/// a media kind wins over the extension group and «image» alone is
/// PLURALIZED to «images» (video/audio keep the singular kind —
/// probe fg:image-plural / fg:video-not-plural); the priority is
/// pinned adversarially (a doc extension under an image/png type
/// answers «images», probe fg:kind-beats-group); the fallback is
/// the VERBATIM GROUP_EXTENSIONS fold with last-wins Map.set
/// semantics (the reversed scan — probe fg:no-dup-extensions).
pub(in crate::host::equivalence) fn wire_utils_file_group_of(spec: &TraceSpec) -> Verdict {
    let file_name: Option<String> = serde_json::from_value(spec.call["file_name"].clone())
        .expect("the utils_file_group_of traces carry the file_name operand");
    let mime = parse_mime_table(&spec.call["mime"]);
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let mut cache = std::collections::HashMap::new();
    let group = utils::file_group_of(
        file_name.as_deref(),
        |extension| {
            legs.borrow_mut().push(format!("mime_lookup:{extension}"));
            mime.get(extension)
                .expect("the utils traces record every consulted extension")
                .clone()
        },
        &mut cache,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(group)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The utils can_draw_thumbnail wiring (Q1448 — ZenLibraryUtils.sys.mjs:178-181):
/// the conjunction requires BOTH an «image/» content type AND
/// absence from the VERBATIM NOT_DRAWN set (:99-111 — eleven
/// members); an empty type fails the startsWith leg (probe
/// dt:empty-type); the set membership is EXACT, not a prefix —
/// «image/svg+xml_extra» stays drawable while every member does
/// not (probe dt:not-drawn — the exact-set inline pin).
pub(in crate::host::equivalence) fn wire_utils_can_draw_thumbnail(spec: &TraceSpec) -> Verdict {
    let file_name: Option<String> = serde_json::from_value(spec.call["file_name"].clone())
        .expect("the utils_can_draw_thumbnail traces carry the file_name operand");
    let mime = parse_mime_table(&spec.call["mime"]);
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let mut cache = std::collections::HashMap::new();
    let drawable = utils::can_draw_thumbnail(
        file_name.as_deref(),
        |extension| {
            legs.borrow_mut().push(format!("mime_lookup:{extension}"));
            mime.get(extension)
                .expect("the utils traces record every consulted extension")
                .clone()
        },
        &mut cache,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(drawable)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The utils blocked_text wiring (Q1449 — ZenLibraryUtils.sys.mjs:189-200):
/// the switch TREE over the `?.`-folded verdict Option — a nullish
/// verdict NEVER equals a u32 constant (the default leg, probe
/// B5/B10); the three CASE legs compare against the HOST-INJECTED
/// Gecko constants (the B178 precedent — the port owns the chain
/// and its ORDER: JS switch top-to-bottom, first match wins, probe
/// B6 — never the values, probe B12); the DEFAULT leg answers the
/// malware id. The localized lookup rides the DEDICATED seam (the
/// ids are plain strings with NO DownloadStringArgs shape — the
/// B356 failure_text precedent; the Q1450 composition alternative
/// is recorded in QUESTIONS.md); the VERBATIM ids are port-owned.
pub(in crate::host::equivalence) fn wire_utils_blocked_text(spec: &TraceSpec) -> Verdict {
    // The local name avoids shadowing the imported `verdict` fn —
    // the shadow breaks the tail call (the E0618 class).
    let check_verdict: Option<u32> = serde_json::from_value(spec.call["verdict"].clone())
        .expect("the utils_blocked_text traces carry the verdict operand");
    let uncommon: u32 = serde_json::from_value(spec.call["block_verdict_uncommon"].clone())
        .expect("the utils_blocked_text traces carry the uncommon constant");
    let insecure: u32 = serde_json::from_value(spec.call["block_verdict_insecure"].clone())
        .expect("the utils_blocked_text traces carry the insecure constant");
    let unwanted: u32 =
        serde_json::from_value(spec.call["block_verdict_potentially_unwanted"].clone())
            .expect("the utils_blocked_text traces carry the unwanted constant");
    let ids: std::collections::BTreeMap<String, String> =
        serde_json::from_value(spec.call["ids"].clone())
            .expect("the utils_blocked_text traces carry the ids table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = utils::blocked_text(check_verdict, uncommon, insecure, unwanted, |id| {
        legs.borrow_mut().push(format!("download_string:{id}"));
        ids.get(id)
            .expect("the utils_blocked_text traces record every consulted id")
            .clone()
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The utils join_download_status wiring (Q1451 — ZenLibraryUtils.sys.mjs:219-225):
/// the filter(Boolean) TRUTHINESS (the empty part drops, a
/// whitespace part SURVIVES — no trim, probe J5) + the reduce with
/// NO seed (an all-empty parts array THROWS the reduce TypeError in
/// JS; the port models the leg as None — panic forbidden, probe J4)
/// and the LEFT-to-right fold (the accumulated value rides as the
/// NEXT start, probe J1/J7) + the single surviving part rides
/// AS-IS (the seam runs ZERO times, probe J2). The separator key
/// «downloads-status-separator» rides VERBATIM inside the port —
/// the leg string witnesses it; the recorded answers ride as a
/// SEQUENCE (one per fold step, call order). The seam is DEDICATED
/// (the Q1450 sibling carries the opaque handle that cannot carry
/// the {start, end} STRINGS — the composition is impossible, the
/// QUESTIONS.md record).
pub(in crate::host::equivalence) fn wire_utils_join_download_status(spec: &TraceSpec) -> Verdict {
    let parts: Vec<String> = serde_json::from_value(spec.call["parts"].clone())
        .expect("the utils_join_download_status traces carry the parts array");
    let answers: Vec<String> = serde_json::from_value(spec.call["separator_answers"].clone())
        .expect("the utils_join_download_status traces carry the separator_answers sequence");
    let part_refs: Vec<&str> = parts.iter().map(String::as_str).collect();
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let cursor = std::cell::RefCell::new(0usize);
    let result = utils::join_download_status(&part_refs, &|id, start, end| {
        legs.borrow_mut()
            .push(format!("format_download_string:{id}|{start}|{end}"));
        let index = {
            let mut position = cursor.borrow_mut();
            let current = *position;
            *position += 1;
            current
        };
        answers
            .get(index)
            .expect("the join traces record one answer per fold step")
            .clone()
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The utils can_retry wiring (Q1453 — ZenLibraryUtils.sys.mjs:239-246):
/// the four-leg conjunction (stopped AND NOT succeeded AND NOT
/// is_blocked AND (canceled OR error PRESENCE)); the third leg
/// COMPOSES the in-crate is_blocked (Q1452 sibling — the same
/// module). The `!!error` leg is a PRESENCE check — an error with
/// because=false STILL counts as "has error" (probe R5/R7); a
/// blocked download NEVER retries (probe R2); the JS && short-circuit
/// order rides verbatim. NO seam (the carrier input is the whole
/// observable — the PURE shape).
pub(in crate::host::equivalence) fn wire_utils_can_retry(spec: &TraceSpec) -> Verdict {
    let stopped: bool = serde_json::from_value(spec.call["stopped"].clone())
        .expect("the utils_can_retry traces carry the stopped operand");
    let succeeded: bool = serde_json::from_value(spec.call["succeeded"].clone())
        .expect("the utils_can_retry traces carry the succeeded operand");
    let error = parse_error_carrier(&spec.call["error"]);
    let canceled: bool = serde_json::from_value(spec.call["canceled"].clone())
        .expect("the utils_can_retry traces carry the canceled operand");
    let result = utils::can_retry(utils::CanRetryDownload {
        stopped,
        succeeded,
        error,
        canceled,
    });
    pure_verdict(spec, serde_json::json!(result))
}

/// The utils speed_text wiring (Q1458 — ZenLibraryUtils.sys.mjs:340-346):
/// the guard (stopped OR NOT (speed > 0)) answers the EMPTY string
/// BEFORE any seam runs (probe S2/S3/S4 — convert ZERO times); the
/// double negation rides NaN THROUGH the guard (NaN > 0 is false →
/// the negation flips it → "" — probe S5; a `<= 0.0` rewriting
/// would BREAK the leg on NaN — recorded; the trace format carries
/// no NaN, so the NaN leg is a documented SEAM LIMIT pinned by the
/// probe). The pair converts ONCE (probe S1b — the speed rides the
/// convert seam EXACTLY ONCE) + formats with the VERBATIM key
/// «library-downloads-speed»; the smallest positive speed passes
/// (0.5 — probe S6). The args ride the opaque SpeedTextArgs handle
/// (the unit reads no members — the DownloadStringArgs precedent).
pub(in crate::host::equivalence) fn wire_utils_speed_text(spec: &TraceSpec) -> Verdict {
    let stopped: bool = serde_json::from_value(spec.call["stopped"].clone())
        .expect("the utils_speed_text traces carry the stopped operand");
    let speed: f64 = serde_json::from_value(spec.call["speed"].clone())
        .expect("the utils_speed_text traces carry the speed operand");
    let rate: u64 = serde_json::from_value(spec.call["rate"].clone())
        .expect("the utils_speed_text traces carry the rate fact");
    let unit: u64 = serde_json::from_value(spec.call["unit"].clone())
        .expect("the utils_speed_text traces carry the unit fact");
    let answer: String = serde_json::from_value(spec.call["format_answer"].clone())
        .expect("the utils_speed_text traces carry the format_answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = utils::speed_text(
        utils::SpeedTextDownload { stopped, speed },
        |converted| {
            legs.borrow_mut()
                .push(format!("convert_byte_units:{converted}"));
            utils::SpeedTextArgs { rate, unit }
        },
        &|id, _args| {
            legs.borrow_mut().push(format!("format_value_sync:{id}"));
            answer.clone()
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The utils transfer_text wiring (Q1459 — ZenLibraryUtils.sys.mjs:355-372):
/// the convert(currentBytes) leg ALWAYS runs; the speed ternary
/// calls the rate closure ONLY when speed (probe T7); the
/// no-progress EARLY return joins the current-text part with the
/// rate (the empty rate DROPS — probe T1/T10); the progress leg
/// converts the total bytes (the SECOND convert call — probe T6)
/// and picks the unit-equality template — STRICT === on the unit
/// strings, case-sensitive (probe T11); the two VERBATIM templates
/// with their EXACT space/slash placements (probe T12); the
/// left-text closure runs ONLY in the progress leg (probe T8 —
/// the sibling timeLeftText Q1456 is NOT ported yet, it rides the
/// host seam). The SEP literal is SPACE + U+00B7 (MIDDLE DOT) +
/// SPACE (the escape form — the ASCII-source rule); the falsy
/// parts drop, whitespace SURVIVES (the B350 J5 precedent).
pub(in crate::host::equivalence) fn wire_utils_transfer_text(spec: &TraceSpec) -> Verdict {
    let current_bytes: u64 = serde_json::from_value(spec.call["current_bytes"].clone())
        .expect("the utils_transfer_text traces carry the current_bytes operand");
    let total_bytes: u64 = serde_json::from_value(spec.call["total_bytes"].clone())
        .expect("the utils_transfer_text traces carry the total_bytes operand");
    let has_progress: bool = serde_json::from_value(spec.call["has_progress"].clone())
        .expect("the utils_transfer_text traces carry the has_progress operand");
    let speed: bool = serde_json::from_value(spec.call["speed"].clone())
        .expect("the utils_transfer_text traces carry the speed operand");
    let conversions: std::collections::BTreeMap<String, Value> =
        serde_json::from_value(spec.call["conversions"].clone())
            .expect("the utils_transfer_text traces carry the conversions table");
    let speed_answer: String = serde_json::from_value(spec.call["speed_answer"].clone())
        .expect("the utils_transfer_text traces carry the speed_answer fact");
    let left_answer: String = serde_json::from_value(spec.call["left_answer"].clone())
        .expect("the utils_transfer_text traces carry the left_answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = utils::transfer_text(
        current_bytes,
        total_bytes,
        has_progress,
        speed,
        |bytes| {
            legs.borrow_mut()
                .push(format!("convert_byte_units:{bytes}"));
            let entry = conversions
                .get(&bytes.to_string())
                .expect("the transfer traces record every converted byte count");
            utils::ConvertedBytes {
                value: entry["value"]
                    .as_str()
                    .expect("the conversion entries carry the value string")
                    .to_string(),
                unit: entry["unit"]
                    .as_str()
                    .expect("the conversion entries carry the unit string")
                    .to_string(),
            }
        },
        || {
            legs.borrow_mut().push(String::from("speed_text"));
            speed_answer.clone()
        },
        || {
            legs.borrow_mut().push(String::from("time_left_text"));
            left_answer.clone()
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The MEDIA-PREVIEW slice (INTEGRATION-48) ---

/// The Q1411 is_open wiring (the module doc marker says Q1083
/// but the QUEUE canon says Q1411 — the recorded discrepancy
/// class): the optional-chain read folded through the double
/// negation — the ABSENT root (the init/reset state) rides the
/// FALSE answer; the present root carries the injected member.
/// PURE (the result alone).
pub(in crate::host::equivalence) fn wire_media_preview_is_open(spec: &TraceSpec) -> Verdict {
    let root: Option<media_preview::MediaPreviewRoot> = match &spec.call["root"] {
        Value::Null => None,
        other => Some(media_preview::MediaPreviewRoot {
            is_connected: serde_json::from_value(other["is_connected"].clone())
                .expect("the media_preview_is_open traces carry the is_connected member"),
        }),
    };
    let result = media_preview::is_open(root);
    pure_verdict(spec, serde_json::json!(result))
}

/// The Q1412 item wiring (the module doc marker says Q1084 but
/// the QUEUE canon says Q1412 — the recorded discrepancy class):
/// the injected index into the injected items list — the miss
/// coalesces to null (the original's `?? null`); the NEGATIVE
/// index rides the try_from failure (the JS domain folds it to
/// undefined — the coalescing answers null identically). The
/// carrier projects as the identity object. PURE.
pub(in crate::host::equivalence) fn wire_media_preview_item(spec: &TraceSpec) -> Verdict {
    let items_raw: Vec<Value> = serde_json::from_value(spec.call["items"].clone())
        .expect("the media_preview_item traces carry the items array");
    let items: Vec<media_preview::MediaPreviewItem> = items_raw
        .iter()
        .map(|entry| media_preview::MediaPreviewItem {
            identity: serde_json::from_value(entry["identity"].clone())
                .expect("the media_preview_item traces carry the identity members"),
        })
        .collect();
    let index: i64 = serde_json::from_value(spec.call["index"].clone())
        .expect("the media_preview_item traces carry the index operand");
    let result = media_preview::item(&items, index);
    let projected = match result {
        Some(entry) => serde_json::json!({"identity": entry.identity}),
        None => serde_json::json!(null),
    };
    pure_verdict(spec, projected)
}

/// The Q1426 fade_out wiring (the module doc marker says Q1399
/// but the QUEUE canon says Q1426 — the recorded discrepancy
/// class): the opening flag short-circuits to the pass-through
/// (the arriving array rides UNTOUCHED — no offset keys); the
/// closing path builds THREE keyframes — the LAST frame at
/// offset 0, the FIRST frame at CHROME_OUT (0.25) and the FIRST
/// frame at offset 1 (the original's spread order: the offset
/// key overrides any injected member of its name); the EMPTY
/// arriving rides the default maps (the original's undefined
/// spread coalesces to the empty object). PURE.
pub(in crate::host::equivalence) fn wire_media_preview_fade_out(spec: &TraceSpec) -> Verdict {
    let arriving: Vec<media_preview::Keyframe> =
        serde_json::from_value(spec.call["arriving"].clone())
            .expect("the media_preview_fade_out traces carry the arriving array");
    let opening: bool = serde_json::from_value(spec.call["opening"].clone())
        .expect("the media_preview_fade_out traces carry the opening operand");
    let result = media_preview::fade_out(&arriving, opening);
    pure_verdict(
        spec,
        serde_json::to_value(result).expect("the keyframe vector projects to JSON"),
    )
}

/// The Q1429 step wiring (the B364 marker MATCHES the QUEUE
/// canon): the reject skips BOTH legs (the probe S3/S4/S10
/// witnesses — the boundary next == items_len rides the REJECT:
/// the exclusive upper bound); the accept path fires the
/// thumb_for leg THEN the show leg (the original order) and the
/// WRITTEN state answers Some(next). The i32 operand domain vs
/// the JS double domain — the modeling boundary RECORDED (the
/// overflow never rides the traces).
pub(in crate::host::equivalence) fn wire_media_preview_step(spec: &TraceSpec) -> Verdict {
    let delta: i32 = serde_json::from_value(spec.call["delta"].clone())
        .expect("the media_preview_step traces carry the delta operand");
    let index: i32 = serde_json::from_value(spec.call["index"].clone())
        .expect("the media_preview_step traces carry the index operand");
    let items_len: usize = serde_json::from_value(spec.call["items_len"].clone())
        .expect("the media_preview_step traces carry the items_len operand");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = media_preview::step(
        delta,
        index,
        items_len,
        || {
            legs.borrow_mut().push(String::from("thumb_for"));
        },
        || {
            legs.borrow_mut().push(String::from("show"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::to_value(result).expect("the i32 option projects to JSON"),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1433 relative_date wiring (the B379 marker MATCHES the
/// QUEUE canon): the day count rides the js_round mirror of
/// Math.round (the ties-up quirk — 6.5 rounds to 7 and the
/// |days| >= 7 threshold pulls it into the WEEK path); the week
/// argument is the SECOND Math.round over days/7; the clock
/// rides as an INPUT (the B110 format_relative_time precedent);
/// the format seam witnesses the (value, unit) pair — the f64
/// Display lexical form (the integral values ride the bare
/// integers).
pub(in crate::host::equivalence) fn wire_media_preview_relative_date(spec: &TraceSpec) -> Verdict {
    let modified: i64 = serde_json::from_value(spec.call["modified"].clone())
        .expect("the media_preview_relative_date traces carry the modified operand");
    let now_ms: i64 = serde_json::from_value(spec.call["now_ms"].clone())
        .expect("the media_preview_relative_date traces carry the now_ms operand");
    let format_answer: String = serde_json::from_value(spec.call["format_answer"].clone())
        .expect("the media_preview_relative_date traces carry the format_answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = media_preview::relative_date(modified, now_ms, &|value, unit| {
        legs.borrow_mut()
            .push(format!("relative_day_format:{value}|{unit}"));
        format_answer.clone()
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The ZEN-LIBRARY slice A (INTEGRATION-52): the fifteen
//     ZenLibrary.mjs accessor/state ports ---

/// The wire-local section stub (the tests/zen_library_active_section_tests.rs
/// TestSection pattern — the host-side witness for the
/// carrier's trait-object map; integration code — the
/// lib-crate untouched). The trait methods carry the «// Mocked»
/// marker (the audit R3 stub signal — the little_window lib.rs
/// precedent): the methods exist only to satisfy the trait, and
/// the marker keeps the audit's stub filter in charge of the
/// section-method names (label/render/tabLabel rows stay
/// NOT_STARTED — the host-side witness is NOT a port).
struct StubSection {
    tag: String,
}

impl zen_library::ZenLibrarySection for StubSection {
    fn id(&self) -> String {
        // Mocked — the trait witness; the wire reads id alone.
        self.tag.clone()
    }
    fn label(&self) -> String {
        // Mocked — the wire never calls label.
        self.tag.clone()
    }
    fn tab_label(&self) -> Option<String> {
        // Mocked — the wire never calls tab_label.
        None
    }
    fn render(&self, _library: &zen_library::ZenLibrary) -> String {
        // Mocked — the wire never calls render.
        self.tag.clone()
    }
}

/// The Q1345 activeSection wiring (the FILE marker says Q1047
/// but the QUEUE canon says Q1345 — the recorded discrepancy
/// class: the Q1047 row is the ZenDragAndDrop.js
/// handle_spaceIconDragOver, NOT_STARTED): the plain map
/// lookup `this.zenLibrarySections[this.activeTab]` — the
/// carrier rides the stub-section witness (the hit answers
/// the section id; the miss rides the null). PURE.
pub(in crate::host::equivalence) fn wire_zen_library_active_section(spec: &TraceSpec) -> Verdict {
    let active_tab: String = serde_json::from_value(spec.call["active_tab"].clone())
        .expect("the zen_library_active_section traces carry the active_tab operand");
    let section_tags: Vec<String> = serde_json::from_value(spec.call["sections"].clone())
        .expect("the zen_library_active_section traces carry the sections list");
    let mut library = zen_library::ZenLibrary::new();
    library.active_tab = active_tab;
    for tag in &section_tags {
        library.zen_library_sections.insert(
            (*tag).to_string(),
            Box::new(StubSection {
                tag: (*tag).to_string(),
            }),
        );
    }
    let result = zen_library::active_section(&library).map(|section| section.id());
    pure_verdict(spec, serde_json::json!(result))
}

/// The Q1344 activeTab wiring (the port doc cites FUNCTIONS.md —
/// no FILE marker; the QUEUE canon Q1344): the plain field
/// read (the setter js:215 — the QUEUE Q1343 row — is
/// NOT_STARTED; the slice covers the getter row only). PURE.
pub(in crate::host::equivalence) fn wire_zen_library_active_tab(spec: &TraceSpec) -> Verdict {
    let active_tab: String = serde_json::from_value(spec.call["active_tab"].clone())
        .expect("the zen_library_active_tab traces carry the active_tab operand");
    let mut library = zen_library::ZenLibrary::new();
    library.active_tab = active_tab;
    pure_verdict(spec, serde_json::json!(zen_library::active_tab(&library)))
}

/// The Q1338 libraryProgress wiring (the FILE marker says Q1040
/// but the QUEUE canon says Q1338 — the recorded discrepancy
/// class: the Q1040 row is the ZenDragAndDrop.js handle_dragover,
/// NOT_STARTED): the static-getter template — the instance
/// Option + the field-reader seam (`this.getInstance()?.openProgress`
/// — the `?.` PROPAGATES the absence: the null instance yields
/// UNDEFINED = None, NOT Some(0)); the seam reads the carrier
/// progress field (the real port member).
pub(in crate::host::equivalence) fn wire_zen_library_library_progress(spec: &TraceSpec) -> Verdict {
    let instance_present: bool = serde_json::from_value(spec.call["instance_present"].clone())
        .expect("the zen_library_library_progress traces carry the instance fact");
    let open_progress_answer: f64 =
        serde_json::from_value(spec.call["open_progress_answer"].clone())
            .expect("the zen_library_library_progress traces carry the progress answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let mut library = zen_library::ZenLibrary::new();
    library.progress = open_progress_answer;
    let instance = if instance_present {
        Some(&library)
    } else {
        None
    };
    let result = zen_library::library_progress(instance, |library| {
        legs.borrow_mut().push(String::from("open_progress"));
        library.progress
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1339 libraryOnRight wiring (the FILE marker says Q1041
/// but the QUEUE canon says Q1339 — the recorded discrepancy
/// class: the Q1041 row is the ZenDragAndDrop.js shouldSwitchSpace,
/// NOT_STARTED): the static-getter template — the ambient
/// `#libraryOnRight` read (the gZenVerticalTabsManager
/// preference — a host-extracted bool, the carrier carries no
/// such field) through the field-reader seam; the `?.`
/// PROPAGATES the absence. The INSTANCE-side twin (js:304 —
/// the QUEUE Q1349 row) rides the spaces/add_swipe.rs port —
/// NOT in this slice.
pub(in crate::host::equivalence) fn wire_zen_library_library_on_right(spec: &TraceSpec) -> Verdict {
    let instance_present: bool = serde_json::from_value(spec.call["instance_present"].clone())
        .expect("the zen_library_library_on_right traces carry the instance fact");
    let on_right_answer: bool = serde_json::from_value(spec.call["on_right_answer"].clone())
        .expect("the zen_library_library_on_right traces carry the answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let library = zen_library::ZenLibrary::new();
    let instance = if instance_present {
        Some(&library)
    } else {
        None
    };
    let result = zen_library::library_on_right(instance, |_library| {
        legs.borrow_mut().push(String::from("on_right"));
        on_right_answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1346 openProgress wiring (the FILE marker says Q1048 but
/// the QUEUE canon says Q1346 — the recorded discrepancy class:
/// the Q1048 row is the ZenDragAndDrop.js _targetForDrop,
/// NOT_STARTED): the plain private-field read. PURE. (The
/// setter body :237-298 — the QUEUE Q1347 row — is
/// NOT_STARTED; the getter row only.)
pub(in crate::host::equivalence) fn wire_zen_library_open_progress(spec: &TraceSpec) -> Verdict {
    let progress: f64 = serde_json::from_value(spec.call["progress"].clone())
        .expect("the zen_library_open_progress traces carry the progress operand");
    let mut library = zen_library::ZenLibrary::new();
    library.progress = progress;
    pure_verdict(
        spec,
        serde_json::json!(zen_library::open_progress(&library)),
    )
}

/// The Q1348 hasAdoptedButtons wiring (the FILE marker says
/// Q1050 but the QUEUE canon says Q1348 — the recorded
/// discrepancy class: the Q1050 row is the ZenDragAndDrop.js
/// _placeDropIndicator, NOT_STARTED): the presence test
/// `this.#originalButtonsNextSibling !== null` — the carrier
/// rides the AdoptedButtons witness (the members are identity
/// stand-ins — NO member is read by the port). PURE.
pub(in crate::host::equivalence) fn wire_zen_library_has_adopted_buttons(
    spec: &TraceSpec,
) -> Verdict {
    let adopted_present: bool = serde_json::from_value(spec.call["adopted_present"].clone())
        .expect("the zen_library_has_adopted_buttons traces carry the presence fact");
    let mut library = zen_library::ZenLibrary::new();
    library.original_buttons_next_sibling = if adopted_present {
        Some(zen_library::AdoptedButtons {
            is_next: Some(11),
            sibling: Some(12),
            clone: 13,
        })
    } else {
        None
    };
    pure_verdict(
        spec,
        serde_json::json!(zen_library::has_adopted_buttons(&library)),
    )
}

/// The Q1377 createRenderRoot wiring (the FILE marker says Q1067
/// but the QUEUE canon says Q1377 — the recorded discrepancy
/// class: the Q1067 row is the ZenDragAndDrop.js animateElement,
/// NOT_STARTED): the IDENTITY `return this;` — the observable
/// is the carrier id (the witness of the self-return). PURE.
pub(in crate::host::equivalence) fn wire_zen_library_create_render_root(
    spec: &TraceSpec,
) -> Verdict {
    let library_id: String = serde_json::from_value(spec.call["library_id"].clone())
        .expect("the zen_library_create_render_root traces carry the id operand");
    let mut library = zen_library::ZenLibrary::new();
    library.id = library_id;
    let root = zen_library::create_render_root(&library);
    pure_verdict(spec, serde_json::json!(root.id))
}

/// The Q1336 isLibraryOpen wiring (the B188 marker MATCHES):
/// the open-state reader — the instance Option + the
/// field-reader seam (`lib?.#isOpen` — the `?.` chain
/// PROPAGATES the absence: a null instance yields UNDEFINED =
/// None, NOT Some(false)); the #isOpen field rides the trace
/// answer (the carrier carries no such field — the early-batch
/// struct KEPT UNTOUCHED). Probe b188 IO1-IO3/AS1.
pub(in crate::host::equivalence) fn wire_zen_library_is_library_open(spec: &TraceSpec) -> Verdict {
    let instance_present: bool = serde_json::from_value(spec.call["instance_present"].clone())
        .expect("the zen_library_is_library_open traces carry the instance fact");
    let is_open_answer: bool = serde_json::from_value(spec.call["is_open_answer"].clone())
        .expect("the zen_library_is_library_open traces carry the answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let library = zen_library::ZenLibrary::new();
    let instance = if instance_present {
        Some(&library)
    } else {
        None
    };
    let result = zen_library::is_library_open(instance, |_library| {
        legs.borrow_mut().push(String::from("is_open"));
        is_open_answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1337 isLibrarySlightlyOpen wiring (the B188 marker
/// MATCHES): the HOMOGENEOUS pair member — the SAME template
/// but the answer is the COMPARISON RESULT (`lib?.openProgress >
/// 0.001`): a null instance yields UNDEFINED which the `>`
/// comparison COERCES to false (THE asymmetry with
/// is_library_open — absent → false here, None there); the
/// threshold 0.001 is STRICT (exactly 0.001 → FALSE —
/// probe P-T2). Probe b188 SO1-SO4/AS1.
pub(in crate::host::equivalence) fn wire_zen_library_is_library_slightly_open(
    spec: &TraceSpec,
) -> Verdict {
    let instance_present: bool = serde_json::from_value(spec.call["instance_present"].clone())
        .expect("the zen_library_is_library_slightly_open traces carry the instance fact");
    let open_progress_answer: f64 =
        serde_json::from_value(spec.call["open_progress_answer"].clone())
            .expect("the zen_library_is_library_slightly_open traces carry the progress answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let mut library = zen_library::ZenLibrary::new();
    library.progress = open_progress_answer;
    let instance = if instance_present {
        Some(&library)
    } else {
        None
    };
    let result = zen_library::is_library_slightly_open(instance, |library| {
        legs.borrow_mut().push(String::from("open_progress"));
        library.progress
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1332 hiddenTabs wiring (the B171 private #member — the
/// marker matches): the prefs pipeline — the VERBATIM pref-name
/// literal «zen.library.hidden-tabs» + the «» default (both
/// ride the leg witness) → comma-split → per-part trim →
/// falsy-filter → the Set dedup (insertion order — the first
/// occurrence wins; probe P1). Probe P1.
pub(in crate::host::equivalence) fn wire_zen_library_hidden_tabs(spec: &TraceSpec) -> Verdict {
    let pref_answer: String = serde_json::from_value(spec.call["pref_answer"].clone())
        .expect("the zen_library_hidden_tabs traces carry the pref answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = zen_library::hidden_tabs(|pref, default| {
        legs.borrow_mut()
            .push(format!("get_string_pref:{pref}|{default}"));
        pref_answer.clone()
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1333 railSections wiring (the B171 private #member —
/// the marker matches): the hidden set rides the Q1332 result
/// (the host-wired hidden_contains seam); the filter predicate
/// `customizing || !hidden.has(id)` SHORT-CIRCUITS in order —
/// customizing true means the hidden leg NEVER runs (probe P2
/// witness: the hidden_has leg stays absent); the per-section
/// id leg witnesses the slice order. Probe P2.
pub(in crate::host::equivalence) fn wire_zen_library_rail_sections(spec: &TraceSpec) -> Verdict {
    let customizing: bool = serde_json::from_value(spec.call["customizing"].clone())
        .expect("the zen_library_rail_sections traces carry the customizing fact");
    let sections: Vec<String> = serde_json::from_value(spec.call["sections"].clone())
        .expect("the zen_library_rail_sections traces carry the sections list");
    let hidden: Vec<String> = serde_json::from_value(spec.call["hidden"].clone())
        .expect("the zen_library_rail_sections traces carry the hidden list");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = zen_library::rail_sections(
        &sections,
        customizing,
        |section| {
            legs.borrow_mut().push(format!("section_id:{section}"));
            section.as_str()
        },
        |id| {
            legs.borrow_mut().push(format!("hidden_has:{id}"));
            hidden.iter().any(|hidden_id| hidden_id.as_str() == id)
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1334 toggleCustomizing wiring (the B171 private #member
/// — the marker matches): the FLIP happens FIRST (probe P3
/// order witness), then the element toggleAttribute with the
/// VERBATIM «customizing» literal, then the OPTIONAL button leg
/// (None = null — the seam NEVER runs) with the VERBATIM
/// «checked» literal; both toggles see the NEW value. The
/// result projects the post-call customizing state. Probe P3.
pub(in crate::host::equivalence) fn wire_zen_library_toggle_customizing(
    spec: &TraceSpec,
) -> Verdict {
    let customizing: bool = serde_json::from_value(spec.call["customizing"].clone())
        .expect("the zen_library_toggle_customizing traces carry the customizing member");
    let customize_button: Option<u64> = match &spec.call["customize_button"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the zen_library_toggle_customizing traces carry the button member"),
        ),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let mut customizing = customizing;
    zen_library::toggle_customizing(
        &mut customizing,
        |attribute, showing| {
            legs.borrow_mut()
                .push(format!("toggle_attribute:{attribute}|{showing}"));
        },
        customize_button,
        |button, attribute, showing| {
            legs.borrow_mut()
                .push(format!("button_toggle:{button}|{attribute}|{showing}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(customizing)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1342 isHidden wiring (the marker matches): the SETTER-
/// ONLY property — the `requestUpdate()` seam runs FIRST (probe
/// P4 order witness), then the `hidden` field takes the value.
/// The result projects the post-call hidden state. Probe P4.
pub(in crate::host::equivalence) fn wire_zen_library_is_hidden(spec: &TraceSpec) -> Verdict {
    let hidden: bool = serde_json::from_value(spec.call["hidden"].clone())
        .expect("the zen_library_is_hidden traces carry the hidden member");
    let value: bool = serde_json::from_value(spec.call["value"].clone())
        .expect("the zen_library_is_hidden traces carry the value operand");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let mut hidden = hidden;
    zen_library::is_hidden(
        &mut hidden,
        || {
            legs.borrow_mut().push(String::from("request_update"));
        },
        value,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(hidden)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1350 isCompactMode wiring (the B171 private #member —
/// the marker matches): the ambient manager read + the TWO
/// VERBATIM pref-name literals («zen.view.compact.hide-tabbar»
/// / «zen.view.use-single-toolbar»); the && SHORT-CIRCUITS
/// (preference false → the prefs NEVER read) and the ||
/// SHORT-CIRCUITS (hide-tabbar true → single-toolbar NEVER
/// read — probe P5 witnesses). Probe P5.
pub(in crate::host::equivalence) fn wire_zen_library_is_compact_mode(spec: &TraceSpec) -> Verdict {
    let manager_preference: bool = serde_json::from_value(spec.call["manager_preference"].clone())
        .expect("the zen_library_is_compact_mode traces carry the preference fact");
    let hide_tabbar_answer: bool = serde_json::from_value(spec.call["hide_tabbar_answer"].clone())
        .expect("the zen_library_is_compact_mode traces carry the hide-tabbar answer");
    let single_toolbar_answer: bool =
        serde_json::from_value(spec.call["single_toolbar_answer"].clone())
            .expect("the zen_library_is_compact_mode traces carry the single-toolbar answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = zen_library::is_compact_mode(manager_preference, |pref| {
        legs.borrow_mut().push(format!("get_bool_pref:{pref}"));
        if pref == "zen.view.compact.hide-tabbar" {
            hide_tabbar_answer
        } else {
            single_toolbar_answer
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1351 coversWindowButtons wiring (the B171 private
/// #member — the marker matches): the BRANCH on the ambient
/// `isWindowsStyledButtons` read — the first branch returns
/// the negated library-on-right (the seam NEVER runs); the
/// second leg's && SHORT-CIRCUITS (library_on_right false →
/// the compact seam NEVER runs — probe P6 witness). Probe P6.
pub(in crate::host::equivalence) fn wire_zen_library_covers_window_buttons(
    spec: &TraceSpec,
) -> Verdict {
    let is_windows_styled_buttons: bool =
        serde_json::from_value(spec.call["is_windows_styled_buttons"].clone())
            .expect("the zen_library_covers_window_buttons traces carry the styled fact");
    let library_on_right: bool = serde_json::from_value(spec.call["library_on_right"].clone())
        .expect("the zen_library_covers_window_buttons traces carry the on-right fact");
    let is_compact_answer: bool = serde_json::from_value(spec.call["is_compact_answer"].clone())
        .expect("the zen_library_covers_window_buttons traces carry the compact answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result =
        zen_library::covers_window_buttons(is_windows_styled_buttons, library_on_right, || {
            legs.borrow_mut().push(String::from("is_compact_mode"));
            is_compact_answer
        });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The ZEN-LIBRARY slice B (INTEGRATION-53): the fifteen
//     ZenLibrary.mjs motion/lifecycle ports ---

/// The wire for Q1364 animate — the motion.animate boundary:
/// the config literal (type "spring", stiffness 720, damping
/// 47, mass 1.2 — the js:606-609 call-site data) rides the
/// wire-side SpringConfig (the VERBATIM-constant precedent);
/// the run seam IS the external call (the handle 31 is the
/// wire-side identity stand-in — the trace records it).
pub(in crate::host::equivalence) fn wire_zen_library_animate(spec: &TraceSpec) -> Verdict {
    let from: f64 = serde_json::from_value(spec.call["from"].clone())
        .expect("the zen_library_animate traces carry the from member");
    let to: f64 = serde_json::from_value(spec.call["to"].clone())
        .expect("the zen_library_animate traces carry the to member");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let controls = zen_library::animate(
        from,
        to,
        zen_library::SpringConfig {
            kind: "spring",
            stiffness: 720.0,
            damping: 47.0,
            mass: 1.2,
        },
        |from, to, config| {
            legs.borrow_mut().push(format!(
                "run:{}|{}|{}|{}|{}|{}",
                from, to, config.kind, config.stiffness, config.damping, config.mass
            ));
            zen_library::SpringControls { handle: 31 }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(controls.handle)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The wire for Q1365 close — the falsy-guard: the instance
/// handle rides Option (null = absent); the 0 handle is the
/// FALSY silent leg (CL3a); the fired value is EXACTLY +0
/// (the animateProgress target — the progress domain).
/// Result null (the JS void — the B177 D2 discipline).
pub(in crate::host::equivalence) fn wire_zen_library_close(spec: &TraceSpec) -> Verdict {
    let instance: Option<u64> = match &spec.call["instance"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the zen_library_close traces carry the instance member"),
        ),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    zen_library::close(instance, |value| {
        legs.borrow_mut().push(format!("animate_progress:{value}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The wire for Q1366 readySwipeOpenLibrary — PURE (the five
/// reads are host-extracted call members; the core is the
/// indexOf sentinel comparison — the RIGHT-side target rides
/// the SIGNED domain: an empty array with the right side makes
/// the target -1 which the absent-handle -1 EQUALS — the
/// RS4a quirk). The result alone.
pub(in crate::host::equivalence) fn wire_zen_library_ready_swipe(spec: &TraceSpec) -> Verdict {
    let spaces: Vec<u64> = serde_json::from_value(spec.call["spaces"].clone())
        .expect("the zen_library_ready_swipe traces carry the spaces member");
    let current: u64 = serde_json::from_value(spec.call["current"].clone())
        .expect("the zen_library_ready_swipe traces carry the current member");
    let library_on_right: bool = serde_json::from_value(spec.call["library_on_right"].clone())
        .expect("the zen_library_ready_swipe traces carry the on-right fact");
    let library_enabled: bool = serde_json::from_value(spec.call["library_enabled"].clone())
        .expect("the zen_library_ready_swipe traces carry the enabled fact");
    let should_swipe_edge_actions: bool =
        serde_json::from_value(spec.call["should_swipe_edge_actions"].clone())
            .expect("the zen_library_ready_swipe traces carry the edge-actions fact");
    let result = zen_library::ready_swipe_open_library(
        spaces,
        current,
        library_on_right,
        library_enabled,
        should_swipe_edge_actions,
    );
    pure_verdict(spec, serde_json::json!(result))
}

/// The wire for Q1372 swipeAnimationEnd — the UNCONDITIONAL
/// delegation (NO guard — handle 0 ALSO fires, the SE2a
/// falsy-handle mirror); the handle rides verbatim into the
/// leg. Result null (the JS void).
pub(in crate::host::equivalence) fn wire_zen_library_swipe_animation_end(
    spec: &TraceSpec,
) -> Verdict {
    let instance: u64 = serde_json::from_value(spec.call["instance"].clone())
        .expect("the zen_library_swipe_animation_end traces carry the instance member");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    zen_library::swipe_animation_end(instance, |handle| {
        legs.borrow_mut().push(format!("end_swipe_action:{handle}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The wire for Q1381 focusActiveSection — update-then-tell
/// (the await is host-resolved — the leg fires synchronously
/// in the port); the hook literal "onLibraryOpened" is
/// VERBATIM (the port passes it through ITS seam — FS2a).
/// Both legs EVERY call (FS3a). Result null (the JS void).
pub(in crate::host::equivalence) fn wire_zen_library_focus_active_section(
    spec: &TraceSpec,
) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    zen_library::focus_active_section(
        || {
            legs.borrow_mut().push(String::from("update_complete"));
        },
        |hook| {
            legs.borrow_mut().push(format!("tell_section:{hook}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The wire for Q1385 onTabOpen — the double-bool guard
/// (isOpen && !keepingOpen) gates the STATIC animateProgress(0)
/// call (the value EXACTLY +0). The Q1126 (ZenFolders) /
/// Q2143 (ZenWindowSync) name-only counterparts are recorded
/// (the B138 lesson). Result null (the JS void).
pub(in crate::host::equivalence) fn wire_zen_library_on_tab_open(spec: &TraceSpec) -> Verdict {
    let is_open: bool = serde_json::from_value(spec.call["is_open"].clone())
        .expect("the zen_library_on_tab_open traces carry the open fact");
    let keeping_open: bool = serde_json::from_value(spec.call["keeping_open"].clone())
        .expect("the zen_library_on_tab_open traces carry the keeping-open fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    zen_library::on_tab_open(is_open, keeping_open, |value| {
        legs.borrow_mut().push(format!("animate_progress:{value}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The wire for Q1386 keepOpenWhile — the try/FINALLY wrapper:
/// the write-TRUE happens FIRST (KW3a), the openTab leg
/// returns Result (the mode fact: "ok" answers Ok, anything
/// else rides the thrown message — the welcome_ops throw-seam
/// shape), the finally RESET runs UNCONDITIONALLY (KW2b — the
/// throw resets too) and the leg result PROPAGATES (KW2a).
/// The during-leg TRUE observation stays OUT of the wire (the
/// lesson-80 E0502 constraint keeps it port-test-side —
/// KW1b); the final state rides the keeping_final leg.
pub(in crate::host::equivalence) fn wire_zen_library_keep_open_while(spec: &TraceSpec) -> Verdict {
    let mode: String = serde_json::from_value(spec.call["open_tab"].clone())
        .expect("the zen_library_keep_open_while traces carry the open_tab member");
    let mut keeping_open = false;
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = zen_library::keep_open_while(&mut keeping_open, || {
        legs.borrow_mut().push(String::from("open_tab"));
        if mode == "ok" {
            Ok(())
        } else {
            Err(mode)
        }
    });
    legs.borrow_mut()
        .push(format!("keeping_final:{keeping_open}"));
    let observed = legs.borrow().clone();
    let projected = match &result {
        Ok(()) => serde_json::json!(null),
        Err(message) => serde_json::json!(message),
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, projected),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The wire for Q1388 firstUpdated — the optional-super gate
/// (the super presence rides the call fact; None = absent —
/// the lesson-48 mirror) THEN the buildFooterButtons leg
/// (FU1a the order; an ABSENT super still builds — FU2a).
/// Result null (the JS void).
pub(in crate::host::equivalence) fn wire_zen_library_first_updated(spec: &TraceSpec) -> Verdict {
    let super_present: bool = serde_json::from_value(spec.call["super_present"].clone())
        .expect("the zen_library_first_updated traces carry the super fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    if super_present {
        zen_library::first_updated(
            Some(|| {
                legs.borrow_mut().push(String::from("super_first_updated"));
            }),
            || {
                legs.borrow_mut().push(String::from("build_footer_buttons"));
            },
        );
    } else {
        zen_library::first_updated(None::<fn()>, || {
            legs.borrow_mut().push(String::from("build_footer_buttons"));
        });
    }
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The wire for Q1356 restoreWindowButtons — the adopted-
/// buttons guard (the field presence IS the observable — the
/// Q1050/Q1348 expression inlined, the B320 precedent); the
/// FFI manager read rides host-side as the plain parameter
/// (the covers_window_buttons precedent); the adopted shape
/// rides the call (null = the absent guard leg — R1). The
/// final field state rides the adopted_reset leg (the :450
/// write — the reset is the observable). Result null (the JS
/// void).
pub(in crate::host::equivalence) fn wire_library_ops_restore_window_buttons(
    spec: &TraceSpec,
) -> Verdict {
    let actual_window_buttons: u64 =
        serde_json::from_value(spec.call["actual_window_buttons"].clone())
            .expect("the library_ops_restore_window_buttons traces carry the buttons member");
    let adopted: Option<zen_library::AdoptedButtons> = match &spec.call["adopted"] {
        Value::Null => None,
        other => Some(zen_library::AdoptedButtons {
            is_next: match &other["is_next"] {
                Value::Null => None,
                node => Some(serde_json::from_value(node.clone()).expect(
                    "the library_ops_restore_window_buttons traces carry the is_next member",
                )),
            },
            sibling: match &other["sibling"] {
                Value::Null => None,
                node => Some(serde_json::from_value(node.clone()).expect(
                    "the library_ops_restore_window_buttons traces carry the sibling member",
                )),
            },
            clone: serde_json::from_value(other["clone"].clone())
                .expect("the library_ops_restore_window_buttons traces carry the clone member"),
        }),
    };
    let mut library = zen_library::ZenLibrary {
        id: String::new(),
        active_tab: String::new(),
        hidden_tabs: std::collections::HashSet::new(),
        customizing: false,
        mounted_sections: Vec::new(),
        zen_library_sections: std::collections::HashMap::new(),
        progress: 0.0,
        original_buttons_next_sibling: adopted,
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    library_ops::restore_window_buttons(
        &mut library,
        actual_window_buttons,
        |clone| {
            legs.borrow_mut().push(format!("remove_clone:{clone}"));
        },
        |sibling, buttons| {
            legs.borrow_mut()
                .push(format!("insert_before:{sibling}|{buttons}"));
        },
        |sibling, buttons| {
            legs.borrow_mut()
                .push(format!("insert_after:{sibling}|{buttons}"));
        },
    );
    legs.borrow_mut().push(format!(
        "adopted_reset:{}",
        library.original_buttons_next_sibling.is_none()
    ));
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The wire for Q1371 stopSwipe — the sign flip under the
/// right-side, the clamp Math.max(-direction, 0) (the NaN/-0
/// divergence recorded, NOT mirrored — the host domain is the
/// realistic ±1 swipe numbers), the animate→end→set→get ORDER
/// (W8 — the endSwipeAction leg could mutate isOpen, the
/// unknown NS body; the get_is_open seam reads LAST via the
/// call fact). The unfreeze write FALSE rides the
/// should_unfreeze_final leg. Result: the isOpen read (W7).
pub(in crate::host::equivalence) fn wire_library_ops_stop_swipe(spec: &TraceSpec) -> Verdict {
    let instance: u64 = serde_json::from_value(spec.call["instance"].clone())
        .expect("the library_ops_stop_swipe traces carry the instance member");
    let library_on_right: bool = serde_json::from_value(spec.call["library_on_right"].clone())
        .expect("the library_ops_stop_swipe traces carry the on-right fact");
    let direction: f64 = serde_json::from_value(spec.call["direction"].clone())
        .expect("the library_ops_stop_swipe traces carry the direction member");
    let is_open: bool = serde_json::from_value(spec.call["is_open"].clone())
        .expect("the library_ops_stop_swipe traces carry the is_open fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let mut should_unfreeze_swipe = true;
    let result = library_ops::stop_swipe(
        instance,
        library_on_right,
        direction,
        |value| {
            legs.borrow_mut().push(format!("animate_progress:{value}"));
        },
        |handle| {
            legs.borrow_mut().push(format!("end_swipe_action:{handle}"));
        },
        &mut should_unfreeze_swipe,
        || is_open,
    );
    legs.borrow_mut()
        .push(format!("should_unfreeze_final:{should_unfreeze_swipe}"));
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The wire for Q1391 tellSection — the children list rides
/// host-side (the struct carries no _content field — the B188
/// convention); the section_of seam answers Option (None =
/// the absent dataset — the undefined NEVER matches, the T4
/// quirk; the empty activeTab DOES match Some("") — the ===
/// truthiness, the T8 asymmetry); the hook string rides as a
/// parameter (the JSDoc literals ride the CALLER side).
/// Result null (the JS void).
pub(in crate::host::equivalence) fn wire_library_ops_tell_section(spec: &TraceSpec) -> Verdict {
    let active_tab: String = serde_json::from_value(spec.call["active_tab"].clone())
        .expect("the library_ops_tell_section traces carry the active_tab member");
    let hook: String = serde_json::from_value(spec.call["hook"].clone())
        .expect("the library_ops_tell_section traces carry the hook member");
    let children: Vec<u64> = serde_json::from_value(spec.call["children"].clone())
        .expect("the library_ops_tell_section traces carry the children member");
    let sections: std::collections::HashMap<u64, Option<String>> =
        serde_json::from_value(spec.call["sections"].clone())
            .expect("the library_ops_tell_section traces carry the sections table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    library_ops::tell_section(
        &active_tab,
        &hook,
        &children,
        |section| sections.get(&section).and_then(|id| id.clone()),
        |section, hook| {
            legs.borrow_mut()
                .push(format!("call_hook:{section}|{hook}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The wire for Q1392 updateMountedSections — the SAME
/// host-side children list + section_of seam; the truthiness
/// skip (None AND "" BOTH skip — the M7 quirk); showing ===
/// activeTab; the «showing» literal rides IN the port (the
/// seam carries it — the legs witness it); the change leg
/// picks onShown/onHidden (the method selection is IN the
/// port; the optional call rides the seams). Result null
/// (the JS void).
pub(in crate::host::equivalence) fn wire_library_ops_update_mounted_sections(
    spec: &TraceSpec,
) -> Verdict {
    let active_tab: String = serde_json::from_value(spec.call["active_tab"].clone())
        .expect("the library_ops_update_mounted_sections traces carry the active_tab member");
    let children: Vec<u64> = serde_json::from_value(spec.call["children"].clone())
        .expect("the library_ops_update_mounted_sections traces carry the children member");
    let sections: std::collections::HashMap<u64, Option<String>> =
        serde_json::from_value(spec.call["sections"].clone())
            .expect("the library_ops_update_mounted_sections traces carry the sections table");
    let showing_table: std::collections::HashMap<u64, bool> =
        serde_json::from_value(spec.call["showing"].clone())
            .expect("the library_ops_update_mounted_sections traces carry the showing table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    library_ops::update_mounted_sections(
        &active_tab,
        &children,
        |section| sections.get(&section).and_then(|id| id.clone()),
        |section, _attribute| showing_table.get(&section).copied().unwrap_or(false),
        |section, hidden| {
            legs.borrow_mut()
                .push(format!("set_hidden:{section}|{hidden}"));
        },
        |section, attribute, showing| {
            legs.borrow_mut()
                .push(format!("toggle_showing:{section}|{attribute}|{showing}"));
        },
        |section| {
            legs.borrow_mut().push(format!("call_shown:{section}"));
        },
        |section| {
            legs.borrow_mut().push(format!("call_hidden:{section}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The wire for Q1335 toggleTabHidden — the PURE data in/out
/// (the input struct carries the set order + the sections
/// order + the active tab; the update struct carries the
/// observable: the rail guard, the pref join, the fix-up).
/// The projection rides the update fields (the struct is not
/// Serialize — the wire builds the JSON shape).
pub(in crate::host::equivalence) fn wire_toggle_tab_hidden(spec: &TraceSpec) -> Verdict {
    let input_value = &spec.call["input"];
    let input = toggle_tab_hidden::ToggleTabHiddenInput {
        section_id: serde_json::from_value(input_value["section_id"].clone())
            .expect("the toggle_tab_hidden traces carry the section_id member"),
        hidden_ids: serde_json::from_value(input_value["hidden_ids"].clone())
            .expect("the toggle_tab_hidden traces carry the hidden_ids member"),
        section_ids: serde_json::from_value(input_value["section_ids"].clone())
            .expect("the toggle_tab_hidden traces carry the section_ids member"),
        active_tab: serde_json::from_value(input_value["active_tab"].clone())
            .expect("the toggle_tab_hidden traces carry the active_tab member"),
    };
    let update = toggle_tab_hidden::toggle_tab_hidden(&input);
    let projected = serde_json::json!({
        "early_returned": update.early_returned,
        "hidden_after": update.hidden_after,
        "pref_written": update.pref_written,
        "pref_value": update.pref_value,
        "active_tab_after": update.active_tab_after,
        "active_tab_moved": update.active_tab_moved,
        "next_section_found": update.next_section_found,
        "request_update_called": update.request_update_called,
    });
    pure_verdict(spec, projected)
}

/// The wire for Q1329 defineLazyGetter "appContentWrapper" —
/// the getter body (the ID literal "zen-appcontent-wrapper"
/// rides VERBATIM in the port; the leg witnesses it); the
/// answer projects Option (null = the absent element — the
/// documented MISS leg).
pub(in crate::host::equivalence) fn wire_lazy_getter_app_content(spec: &TraceSpec) -> Verdict {
    let element: Option<u64> = match &spec.call["element"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the lazy_getter_app_content traces carry the element member"),
        ),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = lazy_app_content::define_lazy_getter(|id| {
        legs.borrow_mut().push(format!("get_element_by_id:{id}"));
        element
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The wire for Q1330 defineLazyGetter "toastContainer" — the
/// sibling getter body (the ID literal "zen-toast-container"
/// rides VERBATIM in the port; the leg witnesses it). The
/// answer projects Option (null = the absent element).
pub(in crate::host::equivalence) fn wire_lazy_getter_toast_container(spec: &TraceSpec) -> Verdict {
    let element: Option<u64> = match &spec.call["element"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the lazy_getter_toast_container traces carry the element member"),
        ),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = lazy_toast_container::define_lazy_getter(|id| {
        legs.borrow_mut().push(format!("get_element_by_id:{id}"));
        element
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The LIBRARY family — DRAG-AND-DROP slice (INTEGRATION-57):
// --- the ZenLibraryDragAndDrop.mjs family tail — the TWO DONE
// --- ports (Q1394 _targetForDrop + Q1405 landingSupported; the
// --- rest of the queue rows stay NOT_STARTED — layer 5). The
// --- scaffold's MOCKED target_for_drop method (drag_and_drop.rs —
// --- the queue row stays NOT_STARTED, the «stub-body» R3
// --- annotation; the mock LEFT UNTOUCHED — the urlbar_close.rs
// --- precedent) is NOT the trace target — the free function in
// --- target_for_drop.rs is. ---

/// The Q1394 _targetForDrop wiring — the NULLISH coalescing
/// `??`: the seam's answer WINS when present (Some(x) → x —
/// probe T1); the ABSENT answer (null → None) falls back to the
/// ELEMENT itself (probe T2) and the fallback NEVER retries (the
/// seam fires EXACTLY ONCE — probe T4); the falsy-but-present
/// answer (Some(0)) PASSES THROUGH (the ?? vs || pin — probe T6);
/// the element forwards VERBATIM to the seam (probe T3).
pub(in crate::host::equivalence) fn wire_drag_and_drop_target_for_drop(
    spec: &TraceSpec,
) -> Verdict {
    let element: u64 = serde_json::from_value(spec.call["element"].clone())
        .expect("the drag_and_drop_target_for_drop traces carry the element handle");
    let answer: Option<u64> = serde_json::from_value(spec.call["seam_answer"].clone())
        .expect("the drag_and_drop_target_for_drop traces carry the seam answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = crate::zen::library::target_for_drop::target_for_drop(element, |handle| {
        legs.borrow_mut().push(format!("real_element_for:{handle}"));
        answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1405 landingSupported wiring — the PURE getter: the
/// STRICT platform equality «macosx» (VERBATIM — the case
/// matters; the near-case «MacOSX» does NOT match) && the NOT
/// reduceMotion (the ambient AppConstants.platform /
/// gReduceMotion reads are host-injected — the pure shape).
/// PURE.
pub(in crate::host::equivalence) fn wire_drag_and_drop_landing_supported(
    spec: &TraceSpec,
) -> Verdict {
    let platform: String = serde_json::from_value(spec.call["platform"].clone())
        .expect("the drag_and_drop_landing_supported traces carry the platform fact");
    let reduce_motion: bool = serde_json::from_value(spec.call["reduce_motion"].clone())
        .expect("the drag_and_drop_landing_supported traces carry the reduce-motion fact");
    pure_verdict(
        spec,
        serde_json::json!(drag_and_drop::landing_supported(&platform, reduce_motion)),
    )
}

#[cfg(test)]
mod tests {
    use crate::host::equivalence::{run_spec, TraceSpec, Verdict};

    #[test]
    fn engine_utils_can_draw_thumbnail_exact_set_verdict() {
        // The EXACT-set witness (probe dt:not-drawn): the NOT_DRAWN
        // membership is NOT a prefix — «image/svg+xml_extra» is NOT
        // a member (only «image/svg+xml» is) -> the type still
        // starts with «image/» -> DRAWABLE true.
        let raw = serde_json::json!({
            "scenario": "inline_utils_can_draw_thumbnail_exact_set",
            "port": "utils_can_draw_thumbnail",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"file_name": "weird.png", "mime": {"png": "image/svg+xml_extra"}},
            "expected": {"result": true, "legs": ["mime_lookup:png"]}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_utils_extension_of_backslash_verdict() {
        // The BOTH-separators witness (the split(/[/\\]/) pop): the
        // Windows-style path rides the backslash leg — the LAST
        // segment wins, the directory part never leaks.
        let raw = serde_json::json!({
            "scenario": "inline_utils_extension_of_backslash",
            "port": "utils_extension_of",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"file_name": "C:\\Users\\sharky\\Photo.PNG"},
            "expected": {"result": "png"}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }
}
