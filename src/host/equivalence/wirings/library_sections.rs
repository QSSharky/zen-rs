// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The LIBRARY/SECTIONS family wirings — the DISPATCH slice
//! (INTEGRATION-39): the section-handler ports whose observable is
//! the state transition plus the SectionRecorder action COUNT (the
//! layer-2 adapter src/host/library_sections.rs serves the seams —
//! the FACT-RESOLVER pattern, the accent-slice precedent). Five
//! sections: boosts (Q1513 on_search_changed), space-routing (Q1685
//! on_search_changed), media (Q1633 on_filters_changed), the
//! downloads quintet (Q1540 on_download_changed + Q1534
//! on_search_changed + Q1535 on_filters_changed + Q1538
//! on_download_batch_ended + Q1542 schedule_update) and the history
//! pair (Q1602 on_search_changed + Q1605 reset_and_fetch).
//! FIXTURE route: the handlers ride the Lit-element internals
//! (requestUpdate / the private #members) — the browser probe
//! cannot reach them; the expected side is verified against the
//! originals (read-only oracle role: the ZenLibrary*Section.mjs
//! bodies) and the port mirrors. The dispatch-only legs answer the
//! JSON null (the JS expression evaluates to undefined — the B177
//! D2 precedent); the seam_calls observable counts the recorder
//! actions (the accent-slice shape); the state legs pin the TOTAL
//! transitions (the B177 D1 pure-transition precedent — the
//! incoming slot is never mutated).

use crate::host::library_sections::SectionRecorder;
use crate::zen::library::sections::boosts;
use crate::zen::library::sections::downloads;
use crate::zen::library::sections::history;
use crate::zen::library::sections::media;
use crate::zen::library::sections::space_routing;

use super::{compare_result, merge_details, verdict, TraceSpec, Verdict};

use serde_json::Value;

/// The seam-call-count comparison — None on equality (or when the
/// scenario does not carry the count observable), the delta string
/// otherwise (the accent-slice seam_calls shape — the dispatch
/// family counts the SectionRecorder actions).
fn seam_count_delta(expected: Option<u32>, actual: u32) -> Option<String> {
    match expected {
        None => None,
        Some(exp) if exp == actual => None,
        Some(exp) => Some(format!("seam_calls: expected {exp} got {actual}")),
    }
}

/// The dispatch-only observable tail — the result is the JSON null
/// (the JS expression evaluates to undefined) plus the recorder
/// action count (the ONE-dispatch witnesses; the B177/B189 pin
/// shape).
fn dispatch_verdict(spec: &TraceSpec, recorder: &SectionRecorder) -> Verdict {
    let calls = recorder.actions().len() as u32;
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        seam_count_delta(spec.expected.seam_calls, calls),
    ]))
}

/// The state-transition observable tail — the rendered state JSON
/// plus the recorder action count (the two-observable shape of the
/// family).
fn state_verdict(spec: &TraceSpec, actual: Value, recorder: &SectionRecorder) -> Verdict {
    let calls = recorder.actions().len() as u32;
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        seam_count_delta(spec.expected.seam_calls, calls),
    ]))
}

/// The boosts-section search-changed wiring (Q1513 —
/// ZenLibraryBoostsSection.mjs:61-63): ONE requestUpdate dispatch,
/// NO return value (probe P1 — the JS expression evaluates to
/// undefined). The IDENTICAL-SHAPE twins get their own wires (the
/// probe P1 twin-distinctness witness — the B169 audit lesson).
pub(in crate::host::equivalence) fn wire_boosts_on_search_changed(spec: &TraceSpec) -> Verdict {
    let recorder = SectionRecorder::new();
    let seam = recorder.request_update_seam();
    boosts::on_search_changed(&seam);
    dispatch_verdict(spec, &recorder)
}

/// The space-routing-section search-changed wiring (Q1685 —
/// ZenLibrarySpaceRoutingSection.mjs:76-78): the IDENTICAL-SHAPE
/// twin of the boosts handler (Q1513 — its own binary; probe P1
/// twin distinctness), ONE requestUpdate dispatch, NO return value.
pub(in crate::host::equivalence) fn wire_space_routing_on_search_changed(
    spec: &TraceSpec,
) -> Verdict {
    let recorder = SectionRecorder::new();
    let seam = recorder.request_update_seam();
    space_routing::on_search_changed(&seam);
    dispatch_verdict(spec, &recorder)
}

/// The media-section filters-changed wiring (Q1633 —
/// ZenLibraryMediaSection.mjs:128-130): the dispatch-only variant
/// of the collision set (the base empty hook Q1662, the downloads
/// limit-reset Q1535, this media variant, the history complex
/// override Q1603 — recorded, not modelled), ONE requestUpdate
/// dispatch, NO return value.
pub(in crate::host::equivalence) fn wire_media_on_filters_changed(spec: &TraceSpec) -> Verdict {
    let recorder = SectionRecorder::new();
    let seam = recorder.request_update_seam();
    media::on_filters_changed(&seam);
    dispatch_verdict(spec, &recorder)
}

/// The downloads-section change-handler wiring (Q1540 —
/// ZenLibraryDownloadsSection.mjs:166-168): ONE #scheduleUpdate
/// dispatch per change event, NO return value (probe D2). The
/// scheduleUpdate member belongs to other units (recorded); the
/// position injects it as the host seam — the witness is the
/// ONE-dispatch count (the guard internals are the Q1542 wire).
pub(in crate::host::equivalence) fn wire_downloads_on_download_changed(
    spec: &TraceSpec,
) -> Verdict {
    let recorder = SectionRecorder::new();
    let seam = recorder.request_update_seam();
    downloads::on_download_changed(&seam);
    dispatch_verdict(spec, &recorder)
}

/// The downloads-section search-changed wiring (Q1534 —
/// ZenLibraryDownloadsSection.mjs:126-129): the TOTAL limit reset
/// to the ported PAGE_SIZE constant (100 — probe P2: from ANY
/// limit, including an incremented one), THEN ONE requestUpdate
/// dispatch, NO return value. The B177 D1 pure transition — the
/// incoming slot is NOT mutated, the answer is a NEW state.
pub(in crate::host::equivalence) fn wire_downloads_on_search_changed(spec: &TraceSpec) -> Verdict {
    let limit: usize = serde_json::from_value(spec.call["state"]["limit"].clone())
        .expect("the downloads_on_search_changed trace carries the state.limit operand");
    let recorder = SectionRecorder::new();
    let seam = recorder.request_update_seam();
    let next = downloads::on_search_changed(downloads::DownloadsLimitState { limit }, &seam);
    let actual = serde_json::json!({"limit": next.limit});
    state_verdict(spec, actual, &recorder)
}

/// The downloads-section filters-changed wiring (Q1535 —
/// ZenLibraryDownloadsSection.mjs:131-134): the EXACT BODY-TWIN of
/// the search-changed handler (Q1534 — probe L1-twin: identical
/// behavior, two hooks; the same DownloadsLimitState carrier — the
/// same #limit member). TOTAL reset + ONE dispatch.
pub(in crate::host::equivalence) fn wire_downloads_on_filters_changed(spec: &TraceSpec) -> Verdict {
    let limit: usize = serde_json::from_value(spec.call["state"]["limit"].clone())
        .expect("the downloads_on_filters_changed trace carries the state.limit operand");
    let recorder = SectionRecorder::new();
    let seam = recorder.request_update_seam();
    let next = downloads::on_filters_changed(downloads::DownloadsLimitState { limit }, &seam);
    let actual = serde_json::json!({"limit": next.limit});
    state_verdict(spec, actual, &recorder)
}

/// The downloads-section batch-end wiring (Q1538 —
/// ZenLibraryDownloadsSection.mjs:150-154): BOTH TOTAL flips
/// (#inBatch false + #loaded true — probe P1: from EVERY initial
/// combo; the incoming slot UNTOUCHED — D1), THEN ONE requestUpdate
/// dispatch, NO return value. The AS-contrast sibling: the
/// batch-starting handler (Q1537 — in_batch true, NO loaded write,
/// NO dispatch — probe AS; its own binary).
pub(in crate::host::equivalence) fn wire_downloads_on_download_batch_ended(
    spec: &TraceSpec,
) -> Verdict {
    let in_batch: bool = serde_json::from_value(spec.call["state"]["in_batch"].clone())
        .expect("the downloads_on_download_batch_ended trace carries the state.in_batch operand");
    let loaded: bool = serde_json::from_value(spec.call["state"]["loaded"].clone())
        .expect("the downloads_on_download_batch_ended trace carries the state.loaded operand");
    let recorder = SectionRecorder::new();
    let seam = recorder.request_update_seam();
    let next = downloads::on_download_batch_ended(
        downloads::DownloadsBatchEndState { in_batch, loaded },
        &seam,
    );
    let actual = serde_json::json!({"in_batch": next.in_batch, "loaded": next.loaded});
    state_verdict(spec, actual, &recorder)
}

/// The downloads-section schedule-update guard wiring (Q1542 —
/// ZenLibraryDownloadsSection.mjs:181-185): the guard SUPPRESSES
/// the dispatch while a batch is in flight (probe P2: in_batch
/// true -> ZERO dispatches; false -> ONE), NO return value (the
/// B177 D2 precedent). CALLED BY: the download-change handler
/// (Q1540 — same file — injects this position as ITS seam).
pub(in crate::host::equivalence) fn wire_downloads_schedule_update(spec: &TraceSpec) -> Verdict {
    let in_batch: bool = serde_json::from_value(spec.call["state"]["in_batch"].clone())
        .expect("the downloads_schedule_update trace carries the state.in_batch operand");
    let recorder = SectionRecorder::new();
    let seam = recorder.request_update_seam();
    downloads::schedule_update(downloads::DownloadsBatchState { in_batch }, &seam);
    dispatch_verdict(spec, &recorder)
}

/// The history-section search-changed wiring (Q1602 —
/// ZenLibraryHistorySection.mjs:328-330): ONE #resetAndFetch
/// delegation dispatch, NO return value (probe P3). The delegation
/// target is host-injected (the port itself fires the seam ONCE —
/// the witness is the ONE-dispatch count; the reset internals are
/// the Q1605 wire).
pub(in crate::host::equivalence) fn wire_history_on_search_changed(spec: &TraceSpec) -> Verdict {
    let recorder = SectionRecorder::new();
    let seam = recorder.request_update_seam();
    history::on_search_changed(&seam);
    dispatch_verdict(spec, &recorder)
}

/// The history-section reset-and-fetch wiring (Q1605 —
/// ZenLibraryHistorySection.mjs:359-363): the TOTAL limit reset to
/// the ported PAGE_SIZE (100 — probe P4: from ANY limit), the
/// TOTAL exhausted reset (P4: true->false AND false->false —
/// idempotent), then ONE #fetch dispatch (probe P4 — the FETCH
/// seam; the #fetch member Q1610 is injected). The B177 D1 pure
/// transition — the incoming slot is NOT mutated.
pub(in crate::host::equivalence) fn wire_history_reset_and_fetch(spec: &TraceSpec) -> Verdict {
    let limit: usize = serde_json::from_value(spec.call["state"]["limit"].clone())
        .expect("the history_reset_and_fetch trace carries the state.limit operand");
    let exhausted: bool = serde_json::from_value(spec.call["state"]["exhausted"].clone())
        .expect("the history_reset_and_fetch trace carries the state.exhausted operand");
    let recorder = SectionRecorder::new();
    let seam = recorder.fetch_seam();
    let next = history::reset_and_fetch(history::HistoryResetState { limit, exhausted }, &seam);
    let actual = serde_json::json!({"limit": next.limit, "exhausted": next.exhausted});
    state_verdict(spec, actual, &recorder)
}

#[cfg(test)]
mod tests {
    use crate::host::equivalence::{run_spec, TraceSpec, Verdict};

    #[test]
    fn engine_sections_guard_suppressed_verdict() {
        // The Q1542 guard leg (probe P2): in_batch TRUE -> the
        // dispatch is SUPPRESSED — ZERO recorder actions (the
        // batch-in-flight suppression).
        let raw = serde_json::json!({
            "scenario": "inline_sections_schedule_suppressed",
            "port": "downloads_schedule_update",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"state": {"in_batch": true}},
            "expected": {"result": null, "seam_calls": 0}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_sections_history_reset_fetch_verdict() {
        // The Q1605 leg (probe P4): the limit resets to the
        // ported PAGE_SIZE 100, the exhausted flag flips to false,
        // the FETCH seam fires ONCE (the recorder counts the
        // action — the fetch variant of the family).
        let raw = serde_json::json!({
            "scenario": "inline_sections_history_reset_fetch",
            "port": "history_reset_and_fetch",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"state": {"limit": 7, "exhausted": true}},
            "expected": {"result": {"limit": 100, "exhausted": false}, "seam_calls": 1}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }
}
