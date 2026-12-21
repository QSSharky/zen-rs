// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The LIBRARY/SECTIONS family wirings — THREE slices (the family
//! ships ONE wire file).
//!
//! The DISPATCH slice (INTEGRATION-39): the section-handler ports
//! whose observable is the state transition plus the SectionRecorder
//! action COUNT (the layer-2 adapter src/host/library_sections.rs
//! serves the seams — the FACT-RESOLVER pattern, the accent-slice
//! precedent). Five sections: boosts (Q1513 on_search_changed),
//! space-routing (Q1685 on_search_changed), media (Q1633
//! on_filters_changed), the downloads quintet (Q1540
//! on_download_changed + Q1534 on_search_changed + Q1535
//! on_filters_changed + Q1538 on_download_batch_ended + Q1542
//! schedule_update) and the history pair (Q1602 on_search_changed +
//! Q1605 reset_and_fetch).
//!
//! The DATA slice (INTEGRATION-40): the history data/format
//! helpers — the B244 cluster (Q1611 countVisits + Q1617
//! withoutClosedId + Q1618 withoutUrl + Q1619 formatDay), the
//! B380 grouping (Q1607 tabsByDay), the getter trio (Q1600
//! activeDaysOld + Q1601 activeSort + Q1596 showingClosed), the
//! l10n literal pair (Q1598 filterTitleL10nId + Q1597
//! searchPlaceholderL10nId), the string helpers (Q1620 formatUrl +
//! Q1584 visitKey) and the scrolled-to-end witness (Q1604). The
//! PURE ports answer the result alone (the folders-family shape);
//! the seam-carrying ports (formatDay/tabsByDay/activeSort/
//! showingClosed) serve their recorded facts through the closure
//! seams (the FACT-RESOLVER pattern — an unrecorded key converges
//! to the adapter MISS domain: false / 0); the tabsByDay leg ALSO
//! counts the per-tab seam firings (probe P7 — the seam_calls
//! observable).
//!
//! The CROSS-SLICE (INTEGRATION-41): the l10n literal set + the
//! pure cross-section helpers — boosts (Q1512
//! searchPlaceholderL10nId + Q1508 boostKey + Q1516 onRowClick),
//! space-routing (Q1684 searchPlaceholderL10nId + Q1690 space +
//! Q1691 spaceName), media (Q1630 searchPlaceholderL10nId + Q1631
//! filterTitleL10nId), downloads (Q1531 searchPlaceholderL10nId +
//! Q1532 filterTitleL10nId + Q1546 hasFile + Q1556 isMissing +
//! Q1557 isPending + Q1537 onDownloadBatchStarting). The l10n
//! legs witness the pairwise-DISTINCT literal set (probe L2/L3 —
//! the FOURTH-placeholder family + the odd «places-search-downloads»
//! literal); the guard leg rides the reads observable (onRowClick —
//! the edit leg carries the row handle, the toggle leg carries
//! NONE — probe R7); the batch-starting leg pins the TOTAL flip
//! WITHOUT a dispatch (probe AS — the Q1538 contrast sibling).
//!
//! FIXTURE route (all three slices): the handlers ride the
//! Lit-element internals (requestUpdate / the private #members)
//! and the data helpers the private #members — the browser probe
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

use super::{compare_reads, compare_result, merge_details, verdict, TraceSpec, Verdict};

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

/// The pure-result observable tail (the DATA slice — the ZERO-SEAM
/// ports: the container counters/filters, the getter defaults, the
/// l10n literals, the string helpers; the folders-family shape —
/// the result alone, no seam observable).
fn pure_verdict(spec: &TraceSpec, actual: Value) -> Verdict {
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

// --- The DATA-slice carrier projections (the B244 shapes) ---

/// Parse a visit-parts JSON object into the B244 carrier — the
/// carriers lack Deserialize (the batch-39 manual-construction
/// precedent). `url` is REQUIRED; `closed_id` rides an integer or
/// the null/absent form (None = the JS undefined domain — the
/// SessionStore closed-tab id vs the absent member; the reachable
/// flow produces neither the JS null third value — the recorded
/// seam limit).
fn parse_visit_parts(raw: &Value) -> history::VisitParts {
    history::VisitParts {
        url: raw["url"]
            .as_str()
            .expect("the history container visits carry the url member")
            .to_string(),
        closed_id: raw["closed_id"].as_i64(),
    }
}

/// Parse a VisitsKey JSON — the two producer shapes: {"day": ts}
/// (tabsByDay — integer epoch ms) or {"site": name} (tabsBySite —
/// string, possibly empty).
fn parse_visits_key(raw: &Value) -> history::VisitsKey {
    match raw["day"].as_i64() {
        Some(day) => history::VisitsKey::Day(day),
        None => history::VisitsKey::Site(
            raw["site"]
                .as_str()
                .expect("the history container keys carry the site member")
                .to_string(),
        ),
    }
}

/// Parse one group list (the (key, group) pair's second element).
fn parse_flat_group(raw: &Value) -> Vec<history::VisitParts> {
    raw.as_array()
        .expect("the history groups ride JSON arrays")
        .iter()
        .map(parse_visit_parts)
        .collect()
}

/// Parse the raw (key, group) pairs JSON — the withoutClosedId
/// input domain (the Map-only shape the caller extracts from the
/// grouped container — the recorded quirk).
fn parse_visits_pairs(raw: &Value) -> Vec<(history::VisitsKey, Vec<history::VisitParts>)> {
    raw.as_array()
        .expect("the history pairs ride JSON arrays")
        .iter()
        .map(|pair| (parse_visits_key(&pair[0]), parse_flat_group(&pair[1])))
        .collect()
}

/// Parse the VisitsContainer JSON — a JSON array of visit objects
/// is the FLAT shape (the Array producers); an array of [key,
/// visits] pairs is the GROUPED shape (the Map producers — the
/// insertion order rides the array order).
fn parse_visits_container(raw: &Value) -> history::VisitsContainer {
    let items = raw
        .as_array()
        .expect("the history containers ride JSON arrays");
    if items.first().is_some_and(|v| v.is_array()) {
        history::VisitsContainer::Grouped(parse_visits_pairs(raw))
    } else {
        history::VisitsContainer::Flat(items.iter().map(parse_visit_parts).collect())
    }
}

/// Render a visit-parts carrier back to the trace projection —
/// {url, closed_id} (null = the undefined domain). The RESULT
/// shape is the carrier projection: the trace expected side carries
/// the same projection (the minimal-carrier convention — the
/// uncarried members are not part of the observable).
fn visit_parts_json(visit: &history::VisitParts) -> Value {
    serde_json::json!({"url": visit.url, "closed_id": visit.closed_id})
}

/// Render a VisitsKey back to the trace projection.
fn visits_key_json(key: &history::VisitsKey) -> Value {
    match key {
        history::VisitsKey::Day(day) => serde_json::json!({"day": day}),
        history::VisitsKey::Site(site) => serde_json::json!({"site": site}),
    }
}

/// Render the (key, group) pairs back to the trace projection.
fn visits_pairs_json(pairs: &[(history::VisitsKey, Vec<history::VisitParts>)]) -> Value {
    Value::Array(
        pairs
            .iter()
            .map(|(key, group)| {
                serde_json::json!([
                    visits_key_json(key),
                    Value::Array(group.iter().map(visit_parts_json).collect::<Vec<_>>()),
                ])
            })
            .collect(),
    )
}

/// Render a VisitsContainer back to the trace projection (the
/// input shape the result keeps — probes U5/U6).
fn visits_container_json(container: &history::VisitsContainer) -> Value {
    match container {
        history::VisitsContainer::Flat(list) => {
            Value::Array(list.iter().map(visit_parts_json).collect())
        }
        history::VisitsContainer::Grouped(groups) => visits_pairs_json(groups),
    }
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

// =====================================================================
// The DATA slice (INTEGRATION-40) — the history data/format helpers.
// Port keys carry the history_ prefix (the section-qualified
// convention — the on_search_changed/on_filters_changed collision
// lesson; the same-named l10n ports of the sibling sections stay
// distinct binaries — probe L3).
// =====================================================================

/// The history-section visits-counter wiring (Q1611 —
/// ZenLibraryHistorySection.mjs:500-510): the FLAT list length or
/// the SUMMED group lengths (insertion order is irrelevant to a
/// sum). PURE — the result alone.
pub(in crate::host::equivalence) fn wire_history_count_visits(spec: &TraceSpec) -> Verdict {
    let container = parse_visits_container(&spec.call["container"]);
    let actual = serde_json::json!(history::count_visits(&container));
    pure_verdict(spec, actual)
}

/// The history-section closed-id remover wiring (Q1617 —
/// ZenLibraryHistorySection.mjs:601-611): STRICT !== drop per tab
/// plus the EMPTIED-GROUP drop (the JS truthiness: 0 → FALSY →
/// skip). The input domain is the RAW PAIRS (the Map-only quirk —
/// no Array.isArray branch in the original, probe W5; the caller
/// extracts the pairs). PURE.
pub(in crate::host::equivalence) fn wire_history_without_closed_id(spec: &TraceSpec) -> Verdict {
    let groups = parse_visits_pairs(&spec.call["groups"]);
    let closed_id: Option<i64> = serde_json::from_value(spec.call["closed_id"].clone())
        .expect("the history_without_closed_id trace carries the closed_id operand");
    let next = history::without_closed_id(&groups, closed_id);
    let actual = visits_pairs_json(&next);
    pure_verdict(spec, actual)
}

/// The history-section url remover wiring (Q1618 —
/// ZenLibraryHistorySection.mjs:612-625): STRICT !== drop in BOTH
/// shapes + the EMPTIED groups dropped (grouped); the result KEEPS
/// the input shape (flat→flat — probe U5; grouped→grouped — probe
/// U6). PURE.
pub(in crate::host::equivalence) fn wire_history_without_url(spec: &TraceSpec) -> Verdict {
    let container = parse_visits_container(&spec.call["container"]);
    let url: String = serde_json::from_value(spec.call["url"].clone())
        .expect("the history_without_url trace carries the url operand");
    let next = history::without_url(&container, &url);
    let actual = visits_container_json(&next);
    pure_verdict(spec, actual)
}

/// The history-section active-days getter wiring (Q1600 —
/// ZenLibraryHistorySection.mjs:320-322): `this.activeWhenDays ??
/// HISTORY_DAYS_OLD` — the ?? fallback to the ported constant 120.
/// PURE.
pub(in crate::host::equivalence) fn wire_history_active_days_old(spec: &TraceSpec) -> Verdict {
    let days: Option<i64> = serde_json::from_value(spec.call["active_when_days"].clone())
        .expect("the history_active_days_old trace carries the active_when_days operand");
    let actual = serde_json::json!(history::active_days_old(days));
    pure_verdict(spec, actual)
}

/// The history-section active-sort getter wiring (Q1601 —
/// ZenLibraryHistorySection.mjs:324-326): `SORT_OPTIONS.find(id =>
/// isFilterActive("sort", id)) ?? "date"` — the FIRST matching id
/// in the ported constant order, the ?? fallback "date". The
/// isFilterActive seam serves the recorded filter_answers table
/// (the FACT-RESOLVER pattern — an UNRECORDED id answers false,
/// the adapter MISS convention).
pub(in crate::host::equivalence) fn wire_history_active_sort(spec: &TraceSpec) -> Verdict {
    let answers = &spec.call["filter_answers"];
    let is_filter_active = |id: &str| answers[id].as_bool().unwrap_or(false);
    let actual = serde_json::json!(history::active_sort(is_filter_active));
    pure_verdict(spec, actual)
}

/// The history-section showing-closed getter wiring (Q1596 —
/// ZenLibraryHistorySection.mjs:276-278):
/// `this.isFilterActive("source", "closed")` — the VERBATIM
/// argument pair rides the recorded table (the "source|closed"
/// key — the pair witness); unrecorded → false (MISS). PURE.
pub(in crate::host::equivalence) fn wire_history_showing_closed(spec: &TraceSpec) -> Verdict {
    let answers = &spec.call["filter_answers"];
    let is_filter_active = |a: &str, b: &str| {
        answers[format!("{a}|{b}").as_str()]
            .as_bool()
            .unwrap_or(false)
    };
    let actual = serde_json::json!(history::showing_closed(is_filter_active));
    pure_verdict(spec, actual)
}

/// The history-section filter-title l10n wiring (Q1598 —
/// ZenLibraryHistorySection.mjs:284-286): the ZERO-SEAM literal
/// getter — the body IS the literal «library-history-filter-title»
/// (port-owned VERBATIM; DISTINCT from the downloads same-named
/// port — probe L3 family). PURE.
pub(in crate::host::equivalence) fn wire_history_filter_title_l10n_id(spec: &TraceSpec) -> Verdict {
    pure_verdict(spec, serde_json::json!(history::filter_title_l10n_id()))
}

/// The history-section search-placeholder l10n wiring (Q1597 —
/// ZenLibraryHistorySection.mjs:280-282): the literal
/// «library-history-search-placeholder» (the six-placeholder set
/// member — pairwise-distinct literals, probe L3). PURE.
pub(in crate::host::equivalence) fn wire_history_search_placeholder_l10n_id(
    spec: &TraceSpec,
) -> Verdict {
    pure_verdict(
        spec,
        serde_json::json!(history::search_placeholder_l10n_id()),
    )
}

/// The history-section format-url wiring (Q1620 —
/// ZenLibraryHistorySection.mjs:637-639): the VERBATIM regex pair —
/// the scheme-prefix strip (`^https?://(www\.)?`) + the
/// trailing-slash strip (`/\/$/`). PURE.
pub(in crate::host::equivalence) fn wire_history_format_url(spec: &TraceSpec) -> Verdict {
    let url: String = serde_json::from_value(spec.call["url"].clone())
        .expect("the history_format_url trace carries the url operand");
    pure_verdict(spec, serde_json::json!(history::format_url(&url)))
}

/// The history-section visit-key wiring (Q1584 —
/// ZenLibraryHistorySection.mjs:51): the template literal
/// `${visit.guid}-${visit.date.getTime()}` — the string key
/// contract (the epoch-ms reading rides signed i64). PURE.
pub(in crate::host::equivalence) fn wire_history_visit_key(spec: &TraceSpec) -> Verdict {
    let visit = history::VisitKeyParts {
        guid: spec.call["visit"]["guid"]
            .as_str()
            .expect("the history_visit_key trace carries the visit guid")
            .to_string(),
        date_ms: spec.call["visit"]["date_ms"]
            .as_i64()
            .expect("the history_visit_key trace carries the visit date_ms"),
    };
    pure_verdict(spec, serde_json::json!(history::visit_key(&visit)))
}

/// The history-section scrolled-to-end wiring (Q1604 —
/// ZenLibraryHistorySection.mjs:351-357): the guard pair
/// (exhausted OR no-places-query → early return, limit UNCHANGED)
/// else the PAGE_SIZE increment + the fetch dispatch — the
/// pure-witness shape: the port answers the (limit, fetched) tuple
/// (the fetch side is the caller's; the page_size operand rides
/// VERBATIM — the ported PAGE_SIZE = 100). PURE witness — no seam.
pub(in crate::host::equivalence) fn wire_history_on_list_scrolled_to_end(
    spec: &TraceSpec,
) -> Verdict {
    let exhausted: bool = serde_json::from_value(spec.call["exhausted"].clone())
        .expect("the history_on_list_scrolled_to_end trace carries the exhausted operand");
    let has_places_query: bool = serde_json::from_value(spec.call["has_places_query"].clone())
        .expect("the history_on_list_scrolled_to_end trace carries the has_places_query operand");
    let limit: usize = serde_json::from_value(spec.call["limit"].clone())
        .expect("the history_on_list_scrolled_to_end trace carries the limit operand");
    let page_size: usize = serde_json::from_value(spec.call["page_size"].clone())
        .expect("the history_on_list_scrolled_to_end trace carries the page_size operand");
    let (next_limit, fetched) =
        history::history_on_list_scrolled_to_end(exhausted, has_places_query, limit, page_size);
    let actual = serde_json::json!({"limit": next_limit, "fetched": fetched});
    pure_verdict(spec, actual)
}

/// The history-section day-label formatter wiring (Q1619 —
/// ZenLibraryHistorySection.mjs:626-636): the THREE ordered seams
/// (probe F12 — the timestamp seam FIRST, then EXACTLY ONE format
/// leg) served by the recorded facts (the FACT-RESOLVER pattern):
/// start_of_day answers the recorded epoch-ms; the two format legs
/// answer their recorded outputs (the RELATIVE leg ALSO pins the
/// VERBATIM unit — a wrong unit rides the «<unit:...>» sentinel,
/// the expected diverges). The port computes days_ago (js_round —
/// the B110 precedent), picks the leg (≤ 6 relative / else
/// absolute — probe F3/F4) and capitalizes (the astral/BMP split —
/// probe F9). The trace records the FINAL capitalized label.
pub(in crate::host::equivalence) fn wire_history_format_day(spec: &TraceSpec) -> Verdict {
    let day: i64 = serde_json::from_value(spec.call["day"].clone())
        .expect("the history_format_day trace carries the day operand");
    let now_ms: i64 = serde_json::from_value(spec.call["now_ms"].clone())
        .expect("the history_format_day trace carries the now_ms operand");
    let start_of_day_ms: i64 = serde_json::from_value(spec.call["start_of_day_ms"].clone())
        .expect("the history_format_day trace carries the start_of_day_ms fact");
    let relative_output = spec.call["relative_output"]
        .as_str()
        .unwrap_or("")
        .to_string();
    let date_output = spec.call["date_output"].as_str().unwrap_or("").to_string();
    let actual = history::format_day(
        day,
        now_ms,
        &|_| start_of_day_ms,
        &|_, unit| {
            if unit == "day" {
                relative_output.clone()
            } else {
                format!("<unit:{unit}>")
            }
        },
        &|_| date_output.clone(),
    );
    pure_verdict(spec, serde_json::json!(actual))
}

/// The history-section day-grouping wiring (Q1607 —
/// ZenLibraryHistorySection.mjs:412-424): the INSERTION-ORDER
/// grouping (first-encounter key order — probe P5/P6; the Vec +
/// linear find mirrors the Map get) + the EXISTING-KEY append. The
/// start_of_day seam fires ONCE PER TAB (no memoization — probe
/// P7) — the seam_calls observable counts the firings. CARRIER:
/// (identity, date_ms) pairs.
pub(in crate::host::equivalence) fn wire_history_tabs_by_day(spec: &TraceSpec) -> Verdict {
    let tabs: Vec<(u64, i64)> = serde_json::from_value(spec.call["tabs"].clone())
        .expect("the history_tabs_by_day trace carries the tabs pairs");
    let answers = &spec.call["start_of_day_answers"];
    let calls = std::cell::Cell::new(0u32);
    let start_of_day = |date_ms: i64| {
        calls.set(calls.get() + 1);
        answers[format!("{date_ms}").as_str()].as_i64().unwrap_or(0)
    };
    let groups = history::tabs_by_day(&tabs, &start_of_day);
    let actual = Value::Array(
        groups
            .iter()
            .map(|(day, ids)| serde_json::json!([day, ids]))
            .collect(),
    );
    let detail = merge_details(vec![
        compare_result(&spec.expected.result, actual),
        seam_count_delta(spec.expected.seam_calls, calls.get()),
    ]);
    verdict(detail)
}

// =====================================================================
// The CROSS-SLICE (INTEGRATION-41) — the l10n literal set + the
// pure cross-section helpers (boosts/space-routing/media/downloads).
// Port keys carry the SECTION prefix (the collision convention —
// the four search_placeholder_l10n_id ports + the two
// filter_title_l10n_id ports are pairwise-DISTINCT binaries, probe
// L2/L3 — the B168 lesson).
// =====================================================================

/// The boosts-section search-placeholder l10n wiring (Q1512 —
/// ZenLibraryBoostsSection.mjs:57-59): the ZERO-SEAM literal getter
/// — «library-boosts-search-placeholder» (port-owned VERBATIM; the
/// FIRST of the FOUR same-name placeholders — probe L2). PURE.
pub(in crate::host::equivalence) fn wire_boosts_search_placeholder_l10n_id(
    spec: &TraceSpec,
) -> Verdict {
    pure_verdict(
        spec,
        serde_json::json!(boosts::search_placeholder_l10n_id()),
    )
}

/// The boosts-section boost-key wiring (Q1508 —
/// ZenLibraryBoostsSection.mjs:16): the template literal
/// `${boost.domain}/${boost.id}` — the string key contract (whatever
/// `id` holds, its string form rides — recorded). PURE.
pub(in crate::host::equivalence) fn wire_boosts_boost_key(spec: &TraceSpec) -> Verdict {
    let boost = boosts::BoostKeyParts {
        domain: spec.call["boost"]["domain"]
            .as_str()
            .expect("the boosts_boost_key trace carries the boost domain")
            .to_string(),
        id: spec.call["boost"]["id"]
            .as_str()
            .expect("the boosts_boost_key trace carries the boost id")
            .to_string(),
    };
    pure_verdict(spec, serde_json::json!(boosts::boost_key(&boost)))
}

/// The boosts-section row-click wiring (Q1516 —
/// ZenLibraryBoostsSection.mjs:100-106): the truthy-enabled guard —
/// the EDIT leg carries the row handle (the reads observable
/// records it), the TOGGLE leg carries NONE (probe R7 — the
/// `#toggle(boost)` reads no row); EXACTLY ONE branch per call
/// (probe R4). The row rides GENERIC (u64 — the DOM handle stays
/// host-side); the result is the JSON null (the JS method returns
/// undefined — the B177 D2 precedent).
pub(in crate::host::equivalence) fn wire_boosts_on_row_click(spec: &TraceSpec) -> Verdict {
    let enabled: bool = serde_json::from_value(spec.call["enabled"].clone())
        .expect("the boosts_on_row_click trace carries the enabled operand");
    let row: u64 = serde_json::from_value(spec.call["row"].clone())
        .expect("the boosts_on_row_click trace carries the row handle");
    let reads = std::cell::RefCell::new(Vec::<u64>::new());
    let edit = |handle: u64| reads.borrow_mut().push(handle);
    let toggle = || {};
    boosts::on_row_click(enabled, row, edit, toggle);
    let observed = reads.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_reads(spec.expected.reads.as_ref(), &observed),
    ]))
}

/// The space-routing-section search-placeholder l10n wiring (Q1684
/// — ZenLibrarySpaceRoutingSection.mjs:72-74): the ZERO-SEAM
/// literal getter — «library-space-routing-search-placeholder»
/// (the FOURTH of the FOUR same-name placeholders — probe L2; the
/// canonical name stays shadow-bound to the boosts module — the
/// full module path is the reached one). PURE.
pub(in crate::host::equivalence) fn wire_space_routing_search_placeholder_l10n_id(
    spec: &TraceSpec,
) -> Verdict {
    pure_verdict(
        spec,
        serde_json::json!(space_routing::search_placeholder_l10n_id()),
    )
}

/// Parse a RoutingSpaceParts carrier — {uuid, name} (name rides
/// null/absent as None — the nullish chain domain, :115).
fn parse_routing_space(raw: &Value) -> space_routing::RoutingSpaceParts {
    space_routing::RoutingSpaceParts {
        uuid: raw["uuid"]
            .as_str()
            .expect("the space_routing traces carry the space uuid")
            .to_string(),
        name: raw["name"].as_str().map(str::to_string),
    }
}

/// Parse the spaces table — the array of RoutingSpaceParts
/// projections (the section's #spaces member domain).
fn parse_routing_spaces(raw: &Value) -> Vec<space_routing::RoutingSpaceParts> {
    raw.as_array()
        .expect("the space_routing traces ride JSON arrays")
        .iter()
        .map(parse_routing_space)
        .collect()
}

/// Render a RoutingSpaceParts carrier back to the trace projection.
fn routing_space_json(space: &space_routing::RoutingSpaceParts) -> Value {
    serde_json::json!({"uuid": space.uuid, "name": space.name})
}

/// The space-routing-section space lookup wiring (Q1690 —
/// ZenLibrarySpaceRoutingSection.mjs:105-107):
/// `this.#spaces.find(candidate => candidate.uuid === openIn) ??
/// null` — the STRICT uuid match, the null fallback (the answer is
/// the FOUND carrier's projection — the minimal-carrier convention).
/// PURE.
pub(in crate::host::equivalence) fn wire_space_routing_space(spec: &TraceSpec) -> Verdict {
    let open_in: String = serde_json::from_value(spec.call["open_in"].clone())
        .expect("the space_routing_space trace carries the open_in operand");
    let spaces = parse_routing_spaces(&spec.call["spaces"]);
    let found = space_routing::space(&open_in, &spaces);
    let actual = match found {
        Some(space) => routing_space_json(space),
        None => Value::Null,
    };
    pure_verdict(spec, actual)
}

/// The space-routing-section space-name wiring (Q1691 —
/// ZenLibrarySpaceRoutingSection.mjs:114-116):
/// `this.#space(openIn)?.name ?? ""` — the lookup + the nullish
/// chain (the ABSENT space OR the null name BOTH answer the EMPTY
/// string — the ?? fallback). PURE.
pub(in crate::host::equivalence) fn wire_space_routing_space_name(spec: &TraceSpec) -> Verdict {
    let open_in: String = serde_json::from_value(spec.call["open_in"].clone())
        .expect("the space_routing_space_name trace carries the open_in operand");
    let spaces = parse_routing_spaces(&spec.call["spaces"]);
    let actual = serde_json::json!(space_routing::space_name(&open_in, &spaces));
    pure_verdict(spec, actual)
}

/// The media-section search-placeholder l10n wiring (Q1630 —
/// ZenLibraryMediaSection.mjs:104-106): the ZERO-SEAM literal
/// getter — «library-media-search-placeholder» (the THIRD of the
/// THREE pairwise-DISTINCT placeholders — probe L3; the B168
/// lesson). PURE.
pub(in crate::host::equivalence) fn wire_media_search_placeholder_l10n_id(
    spec: &TraceSpec,
) -> Verdict {
    pure_verdict(spec, serde_json::json!(media::search_placeholder_l10n_id()))
}

/// The media-section filter-title l10n wiring (Q1631 —
/// ZenLibraryMediaSection.mjs:108-110): the ZERO-SEAM literal
/// getter — «library-media-filter-title» (DISTINCT from the
/// downloads same-named port — probe L3 family). PURE.
pub(in crate::host::equivalence) fn wire_media_filter_title_l10n_id(spec: &TraceSpec) -> Verdict {
    pure_verdict(spec, serde_json::json!(media::filter_title_l10n_id()))
}

/// The downloads-section search-placeholder l10n wiring (Q1531 —
/// ZenLibraryDownloadsSection.mjs:104-106): the ZERO-SEAM literal
/// getter — «places-search-downloads» — the ODD literal out of the
/// set (the B168 six-placeholder lesson). PURE.
pub(in crate::host::equivalence) fn wire_downloads_search_placeholder_l10n_id(
    spec: &TraceSpec,
) -> Verdict {
    pure_verdict(
        spec,
        serde_json::json!(downloads::search_placeholder_l10n_id()),
    )
}

/// The downloads-section filter-title l10n wiring (Q1532 —
/// ZenLibraryDownloadsSection.mjs:108-110): the ZERO-SEAM literal
/// getter — «library-downloads-filter-title». PURE.
pub(in crate::host::equivalence) fn wire_downloads_filter_title_l10n_id(
    spec: &TraceSpec,
) -> Verdict {
    pure_verdict(spec, serde_json::json!(downloads::filter_title_l10n_id()))
}

/// Parse a DownloadFileState carrier — {succeeded, deleted,
/// target: {exists}} (the #hasFile/#isMissing member-selection
/// surface — the B035 DownloadOpenState precedent; the carriers
/// lack Deserialize — the manual-construction precedent).
fn parse_download_file_state(raw: &Value) -> downloads::DownloadFileState {
    downloads::DownloadFileState {
        succeeded: raw["succeeded"]
            .as_bool()
            .expect("the downloads file traces carry the succeeded operand"),
        deleted: raw["deleted"]
            .as_bool()
            .expect("the downloads file traces carry the deleted operand"),
        target: downloads::DownloadTargetState {
            exists: raw["target"]["exists"]
                .as_bool()
                .expect("the downloads file traces carry the target.exists operand"),
        },
    }
}

/// The downloads-section has-file wiring (Q1546 —
/// ZenLibraryDownloadsSection.mjs:213-215):
/// `download.succeeded && !download.deleted &&
/// download.target.exists` — the THREE-conjunct chain (the
/// short-circuit operand order preserved — neither operand carries
/// an observed side effect). PURE.
pub(in crate::host::equivalence) fn wire_downloads_has_file(spec: &TraceSpec) -> Verdict {
    let download = parse_download_file_state(&spec.call["download"]);
    let actual = serde_json::json!(downloads::has_file(download));
    pure_verdict(spec, actual)
}

/// The downloads-section is-missing wiring (Q1556 —
/// ZenLibraryDownloadsSection.mjs:308-310):
/// `download.deleted || (download.succeeded &&
/// !download.target.exists)` — the DISJUNCTION of the deleted flag
/// and the succeeded-but-absent conjunction (the has-file
/// negation, split across the two member domains). PURE.
pub(in crate::host::equivalence) fn wire_downloads_is_missing(spec: &TraceSpec) -> Verdict {
    let download = parse_download_file_state(&spec.call["download"]);
    let actual = serde_json::json!(downloads::is_missing(download));
    pure_verdict(spec, actual)
}

/// The downloads-section is-pending wiring (Q1557 —
/// ZenLibraryDownloadsSection.mjs:312-314):
/// `!download.stopped || (download.canceled &&
/// download.hasPartialData)` — the NOT-stopped disjunct OR the
/// canceled-with-partial-data conjunction. PURE.
pub(in crate::host::equivalence) fn wire_downloads_is_pending(spec: &TraceSpec) -> Verdict {
    let download = downloads::DownloadProgressState {
        stopped: spec.call["download"]["stopped"]
            .as_bool()
            .expect("the downloads_is_pending trace carries the stopped operand"),
        canceled: spec.call["download"]["canceled"]
            .as_bool()
            .expect("the downloads_is_pending trace carries the canceled operand"),
        has_partial_data: spec.call["download"]["has_partial_data"]
            .as_bool()
            .expect("the downloads_is_pending trace carries the has_partial_data operand"),
    };
    let actual = serde_json::json!(downloads::is_pending(download));
    pure_verdict(spec, actual)
}

/// The downloads-section batch-starting wiring (Q1537 —
/// ZenLibraryDownloadsSection.mjs:146-148): `this.#inBatch =
/// true;` — the TOTAL flip (probe D1: false→true AND true→true —
/// idempotent), NO loaded write, NO dispatch (probe AS — the
/// Q1538 batch-ended contrast sibling: the ending handler
/// dispatches, the starting one does NOT). The B177 D1 pure
/// transition — the incoming slot is NOT mutated. PURE.
pub(in crate::host::equivalence) fn wire_downloads_on_download_batch_starting(
    spec: &TraceSpec,
) -> Verdict {
    let in_batch: bool = serde_json::from_value(spec.call["state"]["in_batch"].clone()).expect(
        "the downloads_on_download_batch_starting trace carries the state.in_batch operand",
    );
    let recorder = SectionRecorder::new();
    let next = downloads::on_download_batch_starting(downloads::DownloadsBatchState { in_batch });
    let actual = serde_json::json!({"in_batch": next.in_batch});
    // The recorder witnesses the ABSENCE of a dispatch (probe AS —
    // the ZERO-action count rides the observable).
    let detail = merge_details(vec![
        compare_result(&spec.expected.result, actual),
        seam_count_delta(spec.expected.seam_calls, recorder.actions().len() as u32),
    ]);
    verdict(detail)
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

    #[test]
    fn engine_sections_format_day_capitalize_verdict() {
        // The Q1619 capitalize leg (probe F9 family — the BMP
        // special casing): the relative seam answers «sharp-s +
        // eta» — the port upper-cases U+00DF to «SS»
        // (char::to_uppercase) and the remainder rides verbatim.
        // The days_ago math: (1700000000000 - 1699827200000) /
        // 86400000 = 2 -> the RELATIVE leg (2 <= 6, probe F3
        // boundary).
        let raw = serde_json::json!({
            "scenario": "inline_sections_format_day_capitalize",
            "port": "history_format_day",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {
                "day": 1699827200000_i64,
                "now_ms": 1700000000000_i64,
                "start_of_day_ms": 1700000000000_i64,
                "relative_output": "\u{00DF}eta"
            },
            "expected": {"result": "SSeta"}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_sections_without_closed_id_undefined_verdict() {
        // The Q1617 undefined-argument domain leg: the carrier None
        // models the JS undefined — undefined !== undefined is
        // FALSE, so the tabs WITHOUT closedId are DROPPED against
        // the null argument (the strict-equality domain — probe W6
        // family; the reachable caller guards undefined first, the
        // port mirrors the operator regardless).
        let raw = serde_json::json!({
            "scenario": "inline_sections_without_closed_id_undefined",
            "port": "history_without_closed_id",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {
                "groups": [[{"day": 1700000000000_i64}, [
                    {"url": "https://a.example/", "closed_id": null},
                    {"url": "https://b.example/", "closed_id": 5}
                ]]],
                "closed_id": null
            },
            "expected": {"result": [[{"day": 1700000000000_i64}, [
                {"url": "https://b.example/", "closed_id": 5}
            ]]]}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_sections_row_click_enabled_verdict() {
        // The Q1516 enabled leg (probe R4/R7): the EDIT seam
        // carries the row handle (the reads observable records
        // it — 7); the toggle leg stays silent (it reads NO row).
        let raw = serde_json::json!({
            "scenario": "inline_sections_row_click_enabled",
            "port": "boosts_on_row_click",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"enabled": true, "row": 7},
            "expected": {"result": null, "reads": [7]}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_sections_is_pending_running_verdict() {
        // The Q1557 first-disjunct leg: NOT stopped -> TRUE with
        // every other member false (the !stopped disjunct
        // short-circuits the conjunction — the operand isolation).
        let raw = serde_json::json!({
            "scenario": "inline_sections_is_pending_running",
            "port": "downloads_is_pending",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"download": {
                "stopped": false,
                "canceled": false,
                "has_partial_data": false
            }},
            "expected": {"result": true}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }
}
