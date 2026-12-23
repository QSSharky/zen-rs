// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The LIBRARY/SECTIONS family wirings — NINE slices (the family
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
//! The ROUTE-FORM slice (INTEGRATION-42): the nine space_routing
//! route-form ports (:133-:386) — the form openers (Q1696
//! start_new_route + Q1697 edit_route), the timer canceller
//! (Q1698 cancel_draft_timer), the escape/close pair (Q1700
//! on_escape + Q1701 close_form), the route remover (Q1704
//! remove_route), the default-external setter (Q1705
//! set_default_external), the validator (Q1702 draft_is_valid)
//! and the saver (Q1703 save_draft). The observable: the LEG
//! sequence — the fired seams WITH their recorded values, in
//! order (the `legs` Expected field — this slice's ONE shape;
//! the «leg_name:value» leg-string convention rides the wiring
//! docs); the void ports answer the JSON null (the B177 D2
//! precedent), the bool ports carry the JS return.
//!
//! The MEDIA slice (INTEGRATION-43): the seven media-section ports
//! outside the l10n pair — the grid-kind classifier (Q1627
//! kind_for — the DONE-util composition + the mime seam + the
//! caller-owned cache), the section template (Q1629 render — the
//! RenderNode descriptor tree + the `.library` binding identity),
//! the filter-groups getter (Q1632 filter_groups — the guard chain
//! plus the filename seam), the enabled pref pair (Q1635/Q1636 — the
//! SHARED key literal), the shown-items getter (Q1651 shown — the
//! folder filter + the query legs) and the items template (Q1652
//! render_items — the FOUR-branch template + the opt-in seam). The
//! observable: the result projection (+ the `legs` sequence where a
//! seam fires — the route-form field, reused); the PURE-shape ports
//! carry the result alone.
//!
//! The RENDER-DESCRIPTOR slice (INTEGRATION-44): the decision-6
//! template family across TWO sections — the history chain (Q1623
//! render_visits — the B040 String-pair shape + the render_visit
//! seam; Q1624 render_group_header — the Day/Site key dispatch plus
//! the format_day seam; Q1625 render_empty — the PURE l10n pair;
//! Q1626 render_items — the Flat/Grouped guards plus the THREE
//! in-family seams) and the downloads quartet (Q1577 render_subtitle
//! — the opens/status/url leg chain; Q1578 render_progress_ring —
//! the DASH arithmetic with the round() divergence QUIRK; Q1579
//! render_cancel_button + Q1580 render_show_button — the ButtonRender
//! node plus the recorded click binding). The observable: the
//! descriptor-tree projections (render_node_json reused; NEW
//! button_render_json + render_items_content_json) + the `legs`
//! call-tree sequence where the seams fire.
//!
//! The DOWNLOADS-TAIL slice (INTEGRATION-46, slice A — the PURE
//! half of the tail): the tab-menu descriptor (Q1529 tab_menu),
//! the scrolled-to-end limiter (Q1536 — the attribution oddity
//! RECORDED: the QUEUE points the base hook search.rs, the b40
//! Q1604 precedent wires the section-specific port), the file
//! constructor (Q1547 file — the VERBATIM path leg, probe D3),
//! the file-type projection (Q1550 file_type — the TWO fn-pointer
//! seams ride the thread-scoped cells), the active-types filter
//! (Q1551 active_types — the «type» first argument VERBATIM),
//! the when-cutoff arithmetic (Q1552 when_cutoff — the JS
//! truthiness on the day count, probe P4), the status joiner
//! (Q1558 join_status — the fn-pointer delegate seam, the
//! variadic parts VERBATIM, probe P1) and the open-when-done
//! predicate (Q1562 opens_when_done — the probe P2 truth table).
//! The observable: the result projection + the `legs` sequence
//! where the seams fire; the PURE-shape ports carry the result
//! alone.
//!
//! The DOWNLOADS-TAIL slice B (INTEGRATION-47 — the ACTION half
//! of the tail, slice A's companion): the nine action ports —
//! the folder reveal (Q1561 show_in_folder — the hasFile guard
//! leg + the file-then-show order), the open-when-done toggle
//! (Q1563 — the negation + the readback of the just-written
//! value + the dispatch last), the cancel chain (Q1565 — the
//! empty catch + the console catch + the finally refresh, the
//! B239 chain modeling), the tab open (Q1566 — the «tab»
//! literal VERBATIM inside the port), the clipboard copy
//! (Q1567 — the VERBATIM contract id + the FILE_MIME constant
//! twice + the file leg BEFORE the set leg), the hide discard
//! (Q1568 — the Result discard rides `let _ =`; the FILE marker
//! says Q1505 but the QUEUE canon says Q1568 — the recorded
//! discrepancy class, the js line :469 matches), the file
//! deletion (Q1569 — the plain flag read), the enabled gate
//! (Q1571 — the eight-case switch + the open/copy/show
//! fall-through group + the || short-circuit chain) and the
//! action dispatch (Q1572 — the nine exclusive cases + the
//! NO-default fall-through: the unknown action rides ZERO
//! legs). The carrier forms split: the seven generic-seam ports
//! ride the LOCAL RefCell leg log (the b46 wire_downloads_file
//! precedent); the two struct-carrier ports (Q1567/Q1572) ride
//! the THREAD-SCOPED cells — their `Box<dyn FnOnce>` fields
//! carry the 'static bound and forbid reference capture (the
//! b45 fn-pointer precedent extended to the boxed form). The
//! observable: the legs sequence (the unit ports) or the result
//! plus the legs (the gate); the recorded answers ride the
//! facts.
//!
//! The SPACES-SECTION slice (INTEGRATION-54 — slice A of the
//! ZenLibrarySpacesSection family): the SIXTEEN light ports —
//! the four early hooks (onShown Q1720 + realElementFor Q1743 +
//! refreshStripsNow Q1744 + onPlusButtonClick Q1767), the five
//! helper ports (onHidden Q1721 + onLibraryOpening Q1723 +
//! activeCards Q1724 + cards Q1732 + refreshStrips Q1735), the
//! five attribute/opener ports (spaceOf Q1714 + renameIds
//! Q1740 + openThemePicker Q1749 + openActions Q1750 + list
//! Q1756) and the TWO element-lifecycle ports
//! (connectedCallback Q1717 + disconnectedCallback Q1718 — the
//! own-module placement: the full path
//! zen::library::sections::spaces_lifecycle is the reached one,
//! the B215/B167/B179 precedent). The FILE doc-markers of the
//! four early hooks say Q1691/Q1714/Q1715/Q1736 — the QUEUE
//! canon is Q1720/Q1743/Q1744/Q1767 (the recorded b45-class
//! discrepancy; the lib-crate files stay untouched). The
//! observable: the legs sequence (the unit ports answer the
//! JSON null — the B177 D2 precedent) or the result plus the
//! legs; the TWO PURE ports (realElementFor / activeCards)
//! carry the result alone.
//!
//! The SPACES-SECTION slice B (INTEGRATION-55 — the SECOND slice
//! of the ZenLibrarySpacesSection family): the FIFTEEN heavy
//! ports of the B213-B216 clusters — the tab-landing pair + the
//! library-closing hook + the rename-key handler (beginTabLanding
//! Q1745 + copyForTab Q1746 + onLibraryClosing Q1722 +
//! onRenameKeyDown Q1753), the rename/drag/metrics family
//! (commitRename Q1752 + onPointerMove Q1757 + plusButtonWidth
//! Q1766 + cardsWidth Q1731 + updateScrollBorders Q1733), the
//! lifecycle/drag pair (updated Q1719 + updateDrag Q1758) and
//! the drag-pointer family (onPointerDown Q1754 + autoScroll
//! Q1759 + shiftCards Q1760 + onPointerUp Q1762). The remaining
//! eight ports (the width/sizing family + the fill pipeline —
//! B217/B218) ride the NEXT slice. The observable: the legs
//! sequence — EVERY seam logs its arguments «:»-joined (the
//! VERBATIM literals ride the leg text; lists join with «|»;
//! None rides «null»; the f64 legs take the Rust Display form —
//! the integral values never carry the .0 tail, the JS toString
//! corner) — plus the result (the f64 answers ride the json_f64
//! normalization — plusButtonWidth / cardsWidth; the Option
//! answers project to null — beginTabLanding / copyForTab).
//!
//! FIXTURE route (all nine slices): the handlers ride the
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
use crate::zen::library::sections::downloads_lifecycle;
use crate::zen::library::sections::history;
use crate::zen::library::sections::media;
use crate::zen::library::sections::search;
use crate::zen::library::sections::space_routing;
use crate::zen::library::sections::spaces;
use crate::zen::library::sections::spaces_lifecycle;

use super::{
    compare_legs, compare_reads, compare_result, json_f64, merge_details, verdict, TraceSpec,
    Verdict,
};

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

// =====================================================================
// The ROUTE-FORM slice (INTEGRATION-42) — the nine space_routing
// route-form ports (:133-:386): the form openers, the timer
// canceller, the escape/close pair, the route remover, the
// default-external setter, the validator and the saver. The
// observable: the LEG sequence (the fired seams WITH their
// recorded values, in order — the `legs` Expected field, this
// slice's ONE shape) plus the port RETURN (the JS bool for
// on_escape/draft_is_valid; the JSON null for the void ports —
// the B177 D2 precedent).
// =====================================================================

/// The route-form observable tail — the result comparison plus the
/// leg-sequence comparison (the ONE observable shape of the slice).
fn route_form_verdict(spec: &TraceSpec, actual: Value, observed: &[String]) -> Verdict {
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), observed),
    ]))
}

/// Render a Draft carrier to its trace JSON projection (the sorted
/// keys — the serde BTreeMap convention): the DATA contract witness
/// legs carry it (Q1696/Q1702/Q1703).
fn draft_json(draft: &space_routing::Draft) -> Value {
    serde_json::json!({
        "id": draft.id,
        "reference": draft.reference,
        "match_type": draft.match_type,
        "open_in": draft.open_in,
    })
}

/// Parse a Draft carrier — {id, reference, match_type, open_in}
/// (id rides an integer or the null/absent form — None = the JS
/// null domain; the carriers lack Deserialize — the batch-39
/// manual-construction precedent).
fn parse_draft(raw: &Value) -> space_routing::Draft {
    space_routing::Draft {
        id: raw["id"].as_u64(),
        reference: raw["reference"]
            .as_str()
            .expect("the space_routing route-form traces carry the draft reference")
            .to_string(),
        match_type: raw["match_type"]
            .as_str()
            .expect("the space_routing route-form traces carry the draft match_type")
            .to_string(),
        open_in: raw["open_in"]
            .as_str()
            .expect("the space_routing route-form traces carry the draft open_in")
            .to_string(),
    }
}

/// The space-routing start-new-route wiring (Q1696 —
/// ZenLibrarySpaceRoutingSection.mjs:229-237): THREE legs — the
/// in-family cancel leg, the draft write (the PORT-OWNED DATA
/// contract `{id: null, reference: "", matchType: "contains",
/// openIn: MOST_RECENT_SPACE}` — the leg string carries the JSON
/// projection), the filtersOpen=true write (probe b243 P2).
pub(in crate::host::equivalence) fn wire_space_routing_start_new_route(
    spec: &TraceSpec,
) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    space_routing::start_new_route(
        || legs.borrow_mut().push(String::from("cancel_draft_timer")),
        |draft| {
            legs.borrow_mut()
                .push(format!("write_draft:{}", draft_json(draft)))
        },
        |open| legs.borrow_mut().push(format!("write_filters_open:{open}")),
    );
    let observed = legs.borrow().clone();
    route_form_verdict(spec, Value::Null, &observed)
}

/// The space-routing edit-route wiring (Q1697 —
/// ZenLibrarySpaceRoutingSection.mjs:245-249): THREE legs — the
/// in-family cancel leg, the draft write as the SPREAD COPY (the
/// route rides the leg as an OPAQUE u64 handle — the B238
/// precedent; the spread itself is host-side), the
/// filtersOpen=true write (probe b243 P3).
pub(in crate::host::equivalence) fn wire_space_routing_edit_route(spec: &TraceSpec) -> Verdict {
    let route: u64 = serde_json::from_value(spec.call["route"].clone())
        .expect("the space_routing_edit_route trace carries the route handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    space_routing::edit_route(
        route,
        || legs.borrow_mut().push(String::from("cancel_draft_timer")),
        |handle| {
            legs.borrow_mut()
                .push(format!("write_draft_spread:{handle}"))
        },
        |open| legs.borrow_mut().push(format!("write_filters_open:{open}")),
    );
    let observed = legs.borrow().clone();
    route_form_verdict(spec, Value::Null, &observed)
}

/// The space-routing cancel-draft-timer wiring (Q1698 —
/// ZenLibrarySpaceRoutingSection.mjs:251-256): the truthiness
/// guard — None (the JS null — falsy) answers ZERO legs; a Some
/// handle answers the clear leg (the handle RIDES VERBATIM) + the
/// nullify leg (probe b243 P1). The Some(0) edge is recorded in
/// the port docs (JS ids start at 1 — unreachable host-side).
pub(in crate::host::equivalence) fn wire_space_routing_cancel_draft_timer(
    spec: &TraceSpec,
) -> Verdict {
    let draft_timer: Option<u64> = serde_json::from_value(spec.call["draft_timer"].clone())
        .expect("the space_routing_cancel_draft_timer trace carries the draft_timer operand");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    space_routing::cancel_draft_timer(
        draft_timer,
        |handle| legs.borrow_mut().push(format!("clear_timer:{handle}")),
        || legs.borrow_mut().push(String::from("nullify_timer")),
    );
    let observed = legs.borrow().clone();
    route_form_verdict(spec, Value::Null, &observed)
}

/// The space-routing on-escape wiring (Q1700 —
/// ZenLibrarySpaceRoutingSection.mjs:265-271): the `!filtersOpen`
/// guard answers FALSE with ZERO legs; the open form answers the
/// in-family close leg + TRUE (probe b243 P4). The RETURN carries
/// the JS bool.
pub(in crate::host::equivalence) fn wire_space_routing_on_escape(spec: &TraceSpec) -> Verdict {
    let filters_open: bool = serde_json::from_value(spec.call["filters_open"].clone())
        .expect("the space_routing_on_escape trace carries the filters_open operand");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let closed = space_routing::on_escape(filters_open, || {
        legs.borrow_mut().push(String::from("close_form"))
    });
    let observed = legs.borrow().clone();
    let actual = serde_json::json!(closed);
    route_form_verdict(spec, actual, &observed)
}

/// The space-routing close-form wiring (Q1701 —
/// ZenLibrarySpaceRoutingSection.mjs:273-281): TWO legs — the
/// filtersOpen=false write + the timer leg (the port-owned
/// VERBATIM PANEL_FADE_MS = 300 delay RIDES the leg string; the
/// callback body — `#draftTimer = null` + the conditional
/// `draft = null` — is host-side async timing, the B239
/// convention; probe b243 P5).
pub(in crate::host::equivalence) fn wire_space_routing_close_form(spec: &TraceSpec) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    space_routing::close_form(
        |open| legs.borrow_mut().push(format!("write_filters_open:{open}")),
        |delay| legs.borrow_mut().push(format!("set_timer:{delay}")),
    );
    let observed = legs.borrow().clone();
    route_form_verdict(spec, Value::Null, &observed)
}

/// The space-routing remove-route wiring (Q1704 —
/// ZenLibrarySpaceRoutingSection.mjs:319-326): FOUR legs in order —
/// the manager remove (the route_id RIDES VERBATIM), the saveRoutes
/// leg (EXACTLY ONCE — probe R5), the GUARDED close leg (the
/// `this.draft?.id === route.id` STRICT comparison — None = the
/// undefined domain, which never equals the string id — probe R3)
/// and the load leg (ALWAYS last, EXACTLY ONCE in both branches —
/// probe b316 R1-R8).
pub(in crate::host::equivalence) fn wire_space_routing_remove_route(spec: &TraceSpec) -> Verdict {
    let route_id: String = serde_json::from_value(spec.call["route_id"].clone())
        .expect("the space_routing_remove_route trace carries the route_id operand");
    let draft_id: Option<String> = serde_json::from_value(spec.call["draft_id"].clone())
        .expect("the space_routing_remove_route trace carries the draft_id operand");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    space_routing::remove_route(
        &route_id,
        draft_id.as_deref(),
        |id| legs.borrow_mut().push(format!("manager_remove_route:{id}")),
        || legs.borrow_mut().push(String::from("save_routes")),
        || legs.borrow_mut().push(String::from("close_form")),
        || legs.borrow_mut().push(String::from("load_routes")),
    );
    let observed = legs.borrow().clone();
    route_form_verdict(spec, Value::Null, &observed)
}

/// The space-routing set-default-external wiring (Q1705 —
/// ZenLibrarySpaceRoutingSection.mjs:331-335): THREE legs in order,
/// NO guards — the manager default-external leg (the route_type
/// RIDES VERBATIM, probe S2/S6), the saveRoutes leg (EXACTLY ONCE —
/// probe S4; the SHARED flow with the Q1704 pair) and the
/// requestUpdate leg (always last — probe b316 S1-S6).
pub(in crate::host::equivalence) fn wire_space_routing_set_default_external(
    spec: &TraceSpec,
) -> Verdict {
    let route_type: String = serde_json::from_value(spec.call["route_type"].clone())
        .expect("the space_routing_set_default_external trace carries the route_type operand");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    space_routing::set_default_external(
        &route_type,
        |rt| {
            legs.borrow_mut()
                .push(format!("set_default_external_route:{rt}"))
        },
        || legs.borrow_mut().push(String::from("save_routes")),
        || legs.borrow_mut().push(String::from("request_update")),
    );
    let observed = legs.borrow().clone();
    route_form_verdict(spec, Value::Null, &observed)
}

/// The space-routing draft-is-valid wiring (Q1702 —
/// ZenLibrarySpaceRoutingSection.mjs:287-301): the THREE-step
/// validity chain — the `?.` chain (None = the draft absent ->
/// FALSE without ANY further read — probe V1), the trim-guard
/// (empty/whitespace reference falsy -> FALSE — V2/V3), the
/// matchType branch (anything but the VERBATIM "regex" literal
/// short-circuits TRUE — V4); only "regex" reaches the try/catch —
/// the construction rides the Result seam (the recorded host
/// answer — the `regex_ok` fact), the TRIMMED pattern RIDES the
/// leg string (V7 — the construction fires EXACTLY ONCE, V5). The
/// RETURN carries the JS bool.
pub(in crate::host::equivalence) fn wire_space_routing_draft_is_valid(spec: &TraceSpec) -> Verdict {
    let draft = match spec.call["draft"].as_null() {
        Some(()) => None,
        None => Some(parse_draft(&spec.call["draft"])),
    };
    let regex_ok: bool = serde_json::from_value(spec.call["regex_ok"].clone())
        .expect("the space_routing_draft_is_valid trace carries the regex_ok fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let valid = space_routing::draft_is_valid(draft.as_ref(), |pattern| {
        legs.borrow_mut().push(format!("regex_construct:{pattern}"));
        if regex_ok {
            Ok(())
        } else {
            Err(String::from("the recorded host RegExp construction failed"))
        }
    });
    let observed = legs.borrow().clone();
    let actual = serde_json::json!(valid);
    route_form_verdict(spec, actual, &observed)
}

/// The space-routing save-draft wiring (Q1703 —
/// ZenLibrarySpaceRoutingSection.mjs:303-314): the `!#draftIsValid`
/// guard (the in-family getter RIDES the recorded `draft_valid`
/// fact — invalid -> ZERO legs, probe S1); the `??` COALESCENCE on
/// the id (None fires the create leg EXACTLY ONCE — S3; a present
/// id SKIPS it — S2; Some(0) would ride VERBATIM — `??` fires ONLY
/// on null/undefined); the spread route build (the trimmed
/// reference REPLACES the raw one — S4); then the update/save/
/// close/load order (S6). The update_route leg string carries the
/// JSON tuple [id, match_type, trimmed_reference, open_in].
pub(in crate::host::equivalence) fn wire_space_routing_save_draft(spec: &TraceSpec) -> Verdict {
    let draft = parse_draft(&spec.call["draft"]);
    let draft_valid: bool = serde_json::from_value(spec.call["draft_valid"].clone())
        .expect("the space_routing_save_draft trace carries the draft_valid fact");
    let created_id: u64 = spec.call["created_route_id"]
        .as_u64()
        .expect("the space_routing_save_draft traces carry the created_route_id fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    space_routing::save_draft(
        &draft,
        || draft_valid,
        || {
            legs.borrow_mut().push(String::from("create_new_route"));
            created_id
        },
        |id, match_type, reference, open_in| {
            legs.borrow_mut().push(format!(
                "update_route:{}",
                serde_json::json!([id, match_type, reference, open_in])
            ));
        },
        || legs.borrow_mut().push(String::from("save_routes")),
        || legs.borrow_mut().push(String::from("close_form")),
        || legs.borrow_mut().push(String::from("load_routes")),
    );
    let observed = legs.borrow().clone();
    route_form_verdict(spec, Value::Null, &observed)
}

// =====================================================================
// The MEDIA slice (INTEGRATION-43) — the seven media-section ports
// outside the l10n pair: the grid-kind classifier (Q1627
// kind_for — the DONE-util composition + the mime seam + the
// caller-owned cache), the section template (Q1629 render — the
// RenderNode descriptor tree + the `.library` binding identity),
// the filter-groups getter (Q1632 filter_groups — the guard chain
// + the folder group + the filename seam), the enabled pref pair
// (Q1635 getter + Q1636 setter — the SHARED key literal), the
// shown-items getter (Q1651 shown — the folder filter + the
// query legs) and the items template (Q1652 render_items — the
// FOUR-branch template + the opt-in seam). The observable: the
// result projection (+ the `legs` sequence where a seam fires —
// the route-form field, reused) — the PURE-shape ports carry the
// result alone.
// =====================================================================

/// Render a RenderNode descriptor tree to its trace JSON projection
/// (the Element/Text variant shapes — the attrs ride as
/// [name, value] pairs in template order; the decision-6 descriptor
/// convention — the HOST wires lit-html, the trace records the
/// tree as data).
fn render_node_json(node: &downloads::RenderNode) -> Value {
    match node {
        downloads::RenderNode::Element {
            tag,
            attrs,
            children,
        } => serde_json::json!({
            "Element": {
                "tag": tag,
                "attrs": attrs
                    .iter()
                    .map(|(name, value)| serde_json::json!([name, value]))
                    .collect::<Vec<Value>>(),
                "children": children
                    .iter()
                    .map(render_node_json)
                    .collect::<Vec<Value>>(),
            }
        }),
        downloads::RenderNode::Text(text) => serde_json::json!({"Text": text}),
    }
}

/// The media kind-for wiring (Q1627 — ZenLibraryMediaSection.mjs:44-53):
/// the THREE-leg classifier — video passes through VERBATIM (probe
/// KF1); the image leg splits on the canDrawThumbnail conjunction
/// (drawable -> «image», NOT drawable -> «file» — probe KF2/KF3;
/// the «audio» DROPPED quirk answers null — KF4); the mime seam
/// answers the recorded table (the port calls it with the EXTENSION
/// — the leg string witnesses the VERBATIM argument); the cache is
/// caller-owned (the wiring owns it per call — the B040-era
/// convention; the image-leg re-lookup rides the cache, so the seam
/// fires EXACTLY ONCE per classified file). The no-extension name
/// never reaches the seam (the !extension guard — probe
/// ct:no-ext-calls; the leg sequence stays EMPTY).
pub(in crate::host::equivalence) fn wire_media_kind_for(spec: &TraceSpec) -> Verdict {
    let file_name: Option<String> = serde_json::from_value(spec.call["file_name"].clone())
        .expect("the media_kind_for trace carries the file_name operand");
    let mime: Option<String> = serde_json::from_value(spec.call["mime"].clone())
        .expect("the media_kind_for trace carries the mime fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let mut cache = std::collections::HashMap::new();
    let kind = media::kind_for(
        file_name.as_deref(),
        |arg| {
            legs.borrow_mut().push(format!("mime_lookup:{arg}"));
            mime.clone()
        },
        &mut cache,
    );
    let observed = legs.borrow().clone();
    let actual = serde_json::json!(kind);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The media render wiring (Q1629 — ZenLibraryMediaSection.mjs:94-102):
/// the ONE element «zen-library-media-section» with the TWO STATIC
/// attrs in TEMPLATE order (class FIRST — «zen-library-section»,
/// data-section SECOND — «media»; both literals VERBATIM — probe
/// R1/R2/R6) + the void children (probe R3); the `.library`
/// PROPERTY binding (:99) rides as the recorded `library_id` (the
/// B238 opaque-identity precedent — probe R4/R5; the binding NEVER
/// rides as an attr). The ZenLibrary carrier is constructed
/// host-side (the port reads ONLY the id — the remaining fields
/// stay at their empty domain; the render port is PURE over the
/// input).
pub(in crate::host::equivalence) fn wire_media_render(spec: &TraceSpec) -> Verdict {
    let library_id: String = serde_json::from_value(spec.call["library_id"].clone())
        .expect("the media_render trace carries the library_id operand");
    let library = crate::zen::library::ZenLibrary {
        id: library_id.clone(),
        active_tab: String::new(),
        hidden_tabs: std::collections::HashSet::new(),
        customizing: false,
        mounted_sections: Vec::new(),
        zen_library_sections: std::collections::HashMap::new(),
        progress: 0.0,
        original_buttons_next_sibling: None,
    };
    let rendered = media::render(&library);
    let actual = serde_json::json!({
        "node": render_node_json(&rendered.node),
        "library_id": rendered.library_id,
    });
    pure_verdict(spec, actual)
}

/// The media filter-groups wiring (Q1632 — ZenLibraryMediaSection.mjs:112-126):
/// the guard chain (`!enabled || scanned.length < 2` — the QUIRK: a
/// scan of ONE folder answers NO groups — probe FG2/FG3) then the
/// ONE folder group (id «folder» + titleL10nId «library-media-
/// filter-folders» VERBATIM — probe FG4; the options map each
/// scanned path to {id: path VERBATIM, label: the filename seam} —
/// probe FG5; the JS object carries NO `exclusive` key — undefined
/// rides as null — probe FG6). The filename seam answers the
/// recorded table (one call per path — the leg sequence witnesses
/// the map shape).
pub(in crate::host::equivalence) fn wire_media_filter_groups(spec: &TraceSpec) -> Verdict {
    let enabled: bool = serde_json::from_value(spec.call["enabled"].clone())
        .expect("the media_filter_groups trace carries the enabled operand");
    let scanned: Vec<String> = serde_json::from_value(spec.call["scanned"].clone())
        .expect("the media_filter_groups trace carries the scanned array");
    let filenames: std::collections::BTreeMap<String, String> =
        serde_json::from_value(spec.call["filenames"].clone())
            .expect("the media_filter_groups trace carries the filenames table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let groups = media::filter_groups(enabled, &scanned, |path| {
        legs.borrow_mut().push(format!("filename_of:{path}"));
        filenames
            .get(path)
            .expect("the media_filter_groups traces record every scanned path")
            .clone()
    });
    let observed = legs.borrow().clone();
    let actual = serde_json::json!(groups.iter().map(filter_group_json).collect::<Vec<Value>>());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// Render a FilterGroup carrier to its trace JSON projection (the
/// B344 carrier-reuse convention — the field names ride the port
/// shape; the optionals ride null when undefined).
fn filter_group_json(group: &search::FilterGroup) -> Value {
    serde_json::json!({
        "id": group.id,
        "title_l10n_id": group.title_l10n_id,
        "exclusive": group.exclusive,
        "options": group.options.iter().map(|option| serde_json::json!({
            "id": option.id,
            "l10n_id": option.l10n_id,
            "label": option.label,
            "icon": option.icon,
            "disabled": option.disabled,
        })).collect::<Vec<Value>>(),
    })
}

/// The media enabled-getter wiring (Q1635 — ZenLibraryMediaSection.mjs:147-149):
/// ONE hop — `Services.prefs.getBoolPref(ENABLED_PREF, false)`; the
/// dotted key + the default `false` are PORT-OWNED literals (probe
/// E1/E5 — the B173 PREF_NAME-sharing precedent with the Q1636
/// setter direction); the host answer passes back VERBATIM (probe
/// E2 — no coercion, no clamping — the recorded `pref_answer` fact
/// IS the result). The leg string witnesses the key + default pair.
pub(in crate::host::equivalence) fn wire_media_enabled(spec: &TraceSpec) -> Verdict {
    let pref_answer: bool = serde_json::from_value(spec.call["pref_answer"].clone())
        .expect("the media_enabled trace carries the pref_answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = media::enabled(|key, default| {
        legs.borrow_mut()
            .push(format!("get_bool_pref:{key}|{default}"));
        pref_answer
    });
    let observed = legs.borrow().clone();
    let actual = serde_json::json!(answer);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The media enable-setter wiring (Q1636 — ZenLibraryMediaSection.mjs:151-153):
/// ONE hop — `Services.prefs.setBoolPref(ENABLED_PREF, true)`; the
/// SAME shared key literal (the module-private const — one source,
/// structural sharing) with the value `true` VERBATIM (probe E3 —
/// no arguments, NO return: the JS expression evaluates to
/// undefined; the round-trip enable->enabled answers true — probe
/// E4). The result is the JSON null (the B177 D2 precedent).
pub(in crate::host::equivalence) fn wire_media_enable(spec: &TraceSpec) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    media::enable(|key, value| {
        legs.borrow_mut()
            .push(format!("set_bool_pref:{key}|{value}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// Parse a MediaItem carrier — {name, folder} (the minimal items
/// carrier — the B021/B040 precedent; the producers stay
/// host-side).
fn parse_media_item(raw: &Value) -> media::MediaItem {
    media::MediaItem {
        name: raw["name"]
            .as_str()
            .expect("the media_shown traces carry the item name")
            .to_string(),
        folder: raw["folder"]
            .as_str()
            .expect("the media_shown traces carry the item folder")
            .to_string(),
    }
}

/// Render a MediaItem carrier back to its trace projection.
fn media_item_json(item: &media::MediaItem) -> Value {
    serde_json::json!({"name": item.name, "folder": item.folder})
}

/// The media shown-items wiring (Q1651 — ZenLibraryMediaSection.mjs:424-434):
/// leg (1) — the folders list: the scanned paths WITH an active
/// folder filter (the DONE base port isFilterActive composed
/// DIRECTLY in-crate — NOT a seam; the active-filter keys ride the
/// «group:option» compound form); leg (2) — the query (trim +
/// lowercase — host-extracted); leg (3) — the BOTH pass-through
/// filter legs: `!folders.length` passes the folder leg (the QUIRK:
/// an active filter for a NON-scanned folder leaves folders EMPTY ->
/// the leg is INERT — probe SH4) and `!query` passes the name leg
/// (whitespace-only query trims to "" -> inert — probe SH5); the
/// name match is the case-insensitive SUBSTRING (probe SH3).
pub(in crate::host::equivalence) fn wire_media_shown(spec: &TraceSpec) -> Verdict {
    let scanned: Vec<String> = serde_json::from_value(spec.call["scanned"].clone())
        .expect("the media_shown trace carries the scanned array");
    let items: Vec<media::MediaItem> = spec.call["items"]
        .as_array()
        .expect("the media_shown traces ride the items array")
        .iter()
        .map(parse_media_item)
        .collect();
    let search_query: String = serde_json::from_value(spec.call["search_query"].clone())
        .expect("the media_shown trace carries the search_query operand");
    let active_filters: std::collections::HashSet<String> =
        serde_json::from_value(spec.call["active_filters"].clone())
            .expect("the media_shown trace carries the active_filters array");
    let shown = media::shown(&scanned, &items, &search_query, &active_filters);
    let actual = serde_json::json!(shown.iter().map(media_item_json).collect::<Vec<Value>>());
    pure_verdict(spec, actual)
}

/// The media render-items wiring (Q1652 — ZenLibraryMediaSection.mjs:436-455):
/// the FOUR-branch items template — branch (1) the opt-in leg (the
/// `#renderOptIn()` sibling rides as the seam — Q1654 NOT ported,
/// the B346 render_empty leg precedent; the branch fires FIRST —
/// probe IT1/IT6; the seam answer is the recorded marker node);
/// branch (2) the loading div (BOTH attrs in template order — probe
/// IT2/IT5); branch (3) the empty div (the SAME class — probe IT3);
/// branch (4) the grid div (class ONLY, void — the `#fillGrid`
/// fill is host-side; probe IT4). The RETURN is ONE RenderNode
/// ALWAYS (CONTRAST the history Q1626 render_items whose JS yields
/// null|html|repeat-array — here NO Option is needed).
pub(in crate::host::equivalence) fn wire_media_render_items(spec: &TraceSpec) -> Verdict {
    let enabled: bool = serde_json::from_value(spec.call["enabled"].clone())
        .expect("the media_render_items trace carries the enabled operand");
    let loading: bool = serde_json::from_value(spec.call["loading"].clone())
        .expect("the media_render_items trace carries the loading operand");
    let shown_len: usize = serde_json::from_value(spec.call["shown_len"].clone())
        .expect("the media_render_items trace carries the shown_len operand");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let node = media::render_items(enabled, loading, shown_len, || {
        legs.borrow_mut().push(String::from("render_opt_in"));
        downloads::RenderNode::Element {
            tag: "div",
            attrs: vec![("data-render-opt-in", String::from("recorded"))],
            children: Vec::new(),
        }
    });
    let observed = legs.borrow().clone();
    let actual = render_node_json(&node);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// =====================================================================
// The RENDER-DESCRIPTOR slice (INTEGRATION-44) — the decision-6
// template family across TWO sections: the history render chain
// (Q1623 render_visits + Q1624 render_group_header + Q1625
// render_empty + Q1626 render_items) and the downloads quartet
// (Q1577 render_subtitle + Q1578 render_progress_ring + Q1579
// render_cancel_button + Q1580 render_show_button). The observable:
// the descriptor-tree projections (the batch-43 render_node_json
// REUSED; the button/click + content shapes NEW) + the `legs`
// call-tree sequence where the seams fire.
// =====================================================================

/// Project a ButtonRender carrier — the node tree plus the recorded
/// click binding (the leg order pinned: stopPropagation FIRST, the
/// hook target SECOND — the B238 opaque handle rides verbatim).
fn button_render_json(button: &downloads::ButtonRender) -> Value {
    serde_json::json!({
        "node": render_node_json(&button.node),
        "click": {
            "stop_propagation": button.click.stop_propagation,
            "hook_target": button.click.hook_target,
        },
    })
}

/// Project the render_items content — the THREE JS shapes as data:
/// null (the falsy-state guard), One (a single template result) or
/// Many (the repeat array — insertion order preserved).
fn render_items_content_json(content: &Option<history::RenderItemsContent>) -> Value {
    match content {
        None => Value::Null,
        Some(history::RenderItemsContent::One(node)) => {
            serde_json::json!({"One": render_node_json(node)})
        }
        Some(history::RenderItemsContent::Many(nodes)) => serde_json::json!({
            "Many": nodes.iter().map(render_node_json).collect::<Vec<Value>>(),
        }),
    }
}

/// Parse a VisitKeyParts carrier — {guid, date_ms} (the minimal
/// B040-era visit shape: the two members the render legs read; the
/// signed epoch-ms — pre-epoch dates ride negative).
fn parse_visit_key_parts(raw: &Value) -> history::VisitKeyParts {
    history::VisitKeyParts {
        guid: raw["guid"]
            .as_str()
            .expect("the render traces carry the visit guid")
            .to_string(),
        date_ms: raw["date_ms"]
            .as_i64()
            .expect("the render traces carry the epoch-ms date"),
    }
}

/// The leg-string form of a group key — «day:value» / «site:value»
/// (the «leg_name:value» convention; the nested colon keeps the key
/// shape readable inside the leg sequence).
fn visits_key_repr(key: &history::VisitsKey) -> String {
    match key {
        history::VisitsKey::Day(day) => format!("day:{day}"),
        history::VisitsKey::Site(site) => format!("site:{site}"),
    }
}

/// Parse the RenderVisits container — null (the falsy-state guard)
/// or the Flat/Grouped producer shapes (the grouped pairs ride
/// [key, visits] in INSERTION order — the JS Map semantics).
fn parse_render_visits(raw: &Value) -> Option<history::RenderVisits> {
    if raw.is_null() {
        return None;
    }
    if let Some(flat) = raw.get("Flat") {
        return Some(history::RenderVisits::Flat(
            flat.as_array()
                .expect("the Flat shape rides an array")
                .iter()
                .map(parse_visit_key_parts)
                .collect(),
        ));
    }
    let grouped = raw
        .get("Grouped")
        .expect("the visits container rides null, Flat or Grouped");
    Some(history::RenderVisits::Grouped(
        grouped
            .as_array()
            .expect("the Grouped shape rides an array")
            .iter()
            .map(|pair| {
                (
                    parse_visits_key(&pair[0]),
                    pair[1]
                        .as_array()
                        .expect("each group rides a visits array")
                        .iter()
                        .map(parse_visit_key_parts)
                        .collect(),
                )
            })
            .collect(),
    ))
}

/// The history render_visits wiring (Q1623 — ZenLibraryHistorySection.mjs:732-734;
/// the FILE marker says Q1594 but the QUEUE canon says Q1623 — the
/// recorded discrepancy class, the queue is canon): the B040-era
/// String-pair shape — each visit maps to (visit_key(visit),
/// render_visit(visit)); the key composes in-module (the DONE
/// visit_key port — NOT a seam), the render_visit seam answers the
/// recorded table (one firing per visit, IN ORDER — the repeat
/// shape of the original). The result rides as [key, rendered]
/// pairs; the pre-epoch negative date stringifies with the DOUBLE
/// DASH (the inline pin).
pub(in crate::host::equivalence) fn wire_history_render_visits(spec: &TraceSpec) -> Verdict {
    let visits: Vec<history::VisitKeyParts> = spec.call["visits"]
        .as_array()
        .expect("the history_render_visits traces ride the visits array")
        .iter()
        .map(parse_visit_key_parts)
        .collect();
    let renders: std::collections::BTreeMap<String, String> =
        serde_json::from_value(spec.call["renders"].clone())
            .expect("the history_render_visits traces carry the renders table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let pairs = history::render_visits(&visits, |visit| {
        legs.borrow_mut()
            .push(format!("render_visit:{}", visit.guid));
        renders
            .get(&visit.guid)
            .expect("the history_render_visits traces record every visit guid")
            .clone()
    });
    let observed = legs.borrow().clone();
    let actual = serde_json::json!(pairs
        .iter()
        .map(|(key, rendered)| serde_json::json!([key, rendered]))
        .collect::<Vec<Value>>());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The history render_group_header wiring (Q1624 — ZenLibraryHistorySection.mjs:736-743):
/// the THREE-leg key dispatch — the typeof-number TYPE dispatch fires
/// FIRST (0 and NaN are typeof number → the format_day leg, NOT the
/// falsy leg — probe GH4/GH7; the Day(0) trace pins it); the TRUTHY
/// string rides verbatim as Text (GH2); the FALSY "" → the l10n
/// «other» header (B236 — GH3). ONE seam: format_day (FnOnce — at
/// most ONE firing, the Day leg ONLY; the recorded label answer).
pub(in crate::host::equivalence) fn wire_history_render_group_header(spec: &TraceSpec) -> Verdict {
    let key = parse_visits_key(&spec.call["key"]);
    let day_label: String = serde_json::from_value(spec.call["day_label"].clone())
        .expect("the history_render_group_header traces carry the day_label fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let node = history::render_group_header(&key, |day| {
        legs.borrow_mut().push(format!("format_day:{day}"));
        day_label.clone()
    });
    let observed = legs.borrow().clone();
    let actual = render_node_json(&node);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The history render_empty wiring (Q1625 — ZenLibraryHistorySection.mjs:745-756):
/// the PURE l10n pair — «library-history-closed-empty» (closed
/// mode) vs «library-history-empty» (plain), both VERBATIM
/// (the B227/B308 precedent); the attrs ride in TEMPLATE order
/// (class FIRST, data-l10n-id SECOND — probe EM4); the div is VOID
/// (EM5). The showing_closed bool is host-extracted (the getter
/// Q1596 composes host-side — the B344 has_groups precedent).
pub(in crate::host::equivalence) fn wire_history_render_empty(spec: &TraceSpec) -> Verdict {
    let showing_closed: bool = serde_json::from_value(spec.call["showing_closed"].clone())
        .expect("the history_render_empty traces carry the showing_closed operand");
    let node = history::render_empty(showing_closed);
    pure_verdict(spec, render_node_json(&node))
}

/// The history render_items wiring (Q1626 — ZenLibraryHistorySection.mjs:758-782):
/// the guard chain — null state → None (IT1/IT2); the Flat shape:
/// empty → the render_empty leg, else ONE div.zen-library-group
/// carrying the flattened visits; the Grouped shape: the .size QUIRK
/// counts ENTRIES — a one-entry Map with an EMPTY group is NOT empty
/// (IT8 — the repeat runs, the group div carries the header + ZERO
/// visits); else the repeat — ONE div per group in INSERTION order
/// (IT6/IT7), children = [header, ...visits] (IT10/IT11). THREE
/// in-family seams (the B243/B343 recorded-call precedent):
/// render_empty (FnOnce — at most ONE firing), render_group_header
/// plus render_visits (PER GROUP — the leg tree records the call
/// order; the visit children are Text nodes of the recorded answers
/// — the decision-6 call-shape contract; the repeat keys ride
/// host-side — the lit diffing never in the DOM).
pub(in crate::host::equivalence) fn wire_history_render_items(spec: &TraceSpec) -> Verdict {
    let visits = parse_render_visits(&spec.call["visits"]);
    let showing_closed: bool = serde_json::from_value(spec.call["showing_closed"].clone())
        .expect("the history_render_items traces carry the showing_closed operand");
    let renders: std::collections::BTreeMap<String, String> =
        serde_json::from_value(spec.call["renders"].clone())
            .expect("the history_render_items traces carry the renders table");
    let day_label: String = serde_json::from_value(spec.call["day_label"].clone())
        .expect("the history_render_items traces carry the day_label fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let content = history::render_items(
        visits.as_ref(),
        || {
            legs.borrow_mut().push(String::from("render_empty"));
            history::render_empty(showing_closed)
        },
        |key| {
            legs.borrow_mut()
                .push(format!("render_group_header:{}", visits_key_repr(key)));
            history::render_group_header(key, |day| {
                legs.borrow_mut().push(format!("format_day:{day}"));
                day_label.clone()
            })
        },
        |list| {
            legs.borrow_mut()
                .push(format!("render_visits:{}", list.len()));
            list.iter()
                .map(|visit| {
                    legs.borrow_mut()
                        .push(format!("render_visit:{}", visit.guid));
                    downloads::RenderNode::Text(
                        renders
                            .get(&visit.guid)
                            .expect("the history_render_items traces record every visit guid")
                            .clone(),
                    )
                })
                .collect()
        },
    );
    let observed = legs.borrow().clone();
    let actual = render_items_content_json(&content);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The downloads render_subtitle wiring (Q1577 — ZenLibraryDownloadsSection.mjs:634-654):
/// the leg chain IN ORDER — opens_when_done (ALWAYS — the in-family
/// Q1562 port rides as the recorded-call seam, the B243 precedent);
/// status_text (the FALSE branch ONLY — the NS Q1560 leg);
/// format_url (ALWAYS — the NS Q1548 leg, the seam takes the
/// host-extracted source_url argument). The TRUE branch carries the
/// l10n span WITHOUT a text child; the FALSE branch the text span
/// (probe RS1-RS6). The three answers are recorded facts (the
/// FACT-RESOLVER pattern — the ports behind the hooks are unwired /
/// unported, the host serves the oracle answers).
pub(in crate::host::equivalence) fn wire_downloads_render_subtitle(spec: &TraceSpec) -> Verdict {
    let download: u64 = serde_json::from_value(spec.call["download"].clone())
        .expect("the downloads_render_subtitle traces carry the download handle");
    let source_url: String = serde_json::from_value(spec.call["source_url"].clone())
        .expect("the downloads_render_subtitle traces carry the source_url operand");
    let opens_answer: bool = serde_json::from_value(spec.call["opens_when_done"].clone())
        .expect("the downloads_render_subtitle traces carry the opens_when_done fact");
    let status_answer: String = serde_json::from_value(spec.call["status_text"].clone())
        .expect("the downloads_render_subtitle traces carry the status_text fact");
    let format_answer: String = serde_json::from_value(spec.call["format_url"].clone())
        .expect("the downloads_render_subtitle traces carry the format_url fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let node = downloads::render_subtitle(
        download,
        &source_url,
        |_| {
            legs.borrow_mut()
                .push(format!("opens_when_done:{download}"));
            opens_answer
        },
        |_| {
            legs.borrow_mut().push(format!("status_text:{download}"));
            status_answer.clone()
        },
        |_| {
            legs.borrow_mut().push(format!("format_url:{source_url}"));
            format_answer.clone()
        },
    );
    let observed = legs.borrow().clone();
    let actual = render_node_json(&node);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The downloads render_progress_ring wiring (Q1578 — ZenLibraryDownloadsSection.mjs:662-676):
/// the DASH arithmetic — hasProgress ? round(progress) : 25 (the
/// host-extracted pair); the DASH QUIRK: JS Math.round breaks halves
/// toward +Infinity, the Rust .round() breaks away-from-zero — the
/// divergence at NEGATIVE halves only (the inline pin records the
/// RUST value; progress is non-negative in practice — probe
/// RP3/RP4 pin both sides). The interpolation formats the f64 via
/// the Rust Display (50 not «50.0» — mirrors the JS Number→String).
/// PURE — no seams (probe RP1-RP8).
pub(in crate::host::equivalence) fn wire_downloads_render_progress_ring(
    spec: &TraceSpec,
) -> Verdict {
    let has_progress: bool = serde_json::from_value(spec.call["has_progress"].clone())
        .expect("the downloads_render_progress_ring traces carry the has_progress operand");
    let progress: f64 = serde_json::from_value(spec.call["progress"].clone())
        .expect("the downloads_render_progress_ring traces carry the progress operand");
    let node = downloads::render_progress_ring(has_progress, progress);
    pure_verdict(spec, render_node_json(&node))
}

/// The downloads render_cancel_button wiring (Q1579 — ZenLibraryDownloadsSection.mjs:679-696):
/// the toolbarbutton (class + data-l10n-id VERBATIM) + the img child
/// (class/src close.svg/alt-empty VERBATIM) + the RECORDED click
/// binding — the legs IN ORDER [event.stopPropagation(),
/// cancelDownload(download)] (the Q1565 port — the host wires it;
/// the target rides the opaque u64 handle — the B238 precedent).
/// PURE — the binding is DATA, not a fired seam (probe RC1-RC4).
pub(in crate::host::equivalence) fn wire_downloads_render_cancel_button(
    spec: &TraceSpec,
) -> Verdict {
    let download: u64 = serde_json::from_value(spec.call["download"].clone())
        .expect("the downloads_render_cancel_button traces carry the download handle");
    let button = downloads::render_cancel_button(download);
    pure_verdict(spec, button_render_json(&button))
}

/// The downloads render_show_button wiring (Q1580 — ZenLibraryDownloadsSection.mjs:698-711
/// with the SHOW_IN_FOLDER_ICON conditional :46-49): the platform
/// branch — macOS → search-glass.svg, other → folder.svg (BOTH
/// literals VERBATIM — the B227/B308 precedent; the AppConstants
/// FFI rides as the host-extracted is_macos bool) + the recorded
/// click binding (the Q1561 port — the host wires it). PURE (probe
/// RB1-RB6).
pub(in crate::host::equivalence) fn wire_downloads_render_show_button(spec: &TraceSpec) -> Verdict {
    let download: u64 = serde_json::from_value(spec.call["download"].clone())
        .expect("the downloads_render_show_button traces carry the download handle");
    let is_macos: bool = serde_json::from_value(spec.call["is_macos"].clone())
        .expect("the downloads_render_show_button traces carry the is_macos operand");
    let button = downloads::render_show_button(download, is_macos);
    pure_verdict(spec, button_render_json(&button))
}

// --- The DOWNLOADS-TAIL slice (INTEGRATION-46, slice A) ---

thread_local! {
    /// The recorded #fileName answer (the fn-pointer carrier
    /// shape forbids capture — the thread-scoped cell rides it;
    /// the b45 library.rs precedent, cargo-test threads isolate).
    static DL_FT_NAME: std::cell::RefCell<String> =
        const { std::cell::RefCell::new(String::new()) };
    /// The recorded fileGroupOf answer — None rides the null leg.
    static DL_FT_GROUP: std::cell::RefCell<Option<String>> =
        const { std::cell::RefCell::new(None) };
    /// The recorded joinDownloadStatus delegate answer.
    static DL_JOIN_ANSWER: std::cell::RefCell<String> =
        const { std::cell::RefCell::new(String::new()) };
    /// The ambient leg log (the RefCell precedent — thread-scoped).
    static DL_LOG: std::cell::RefCell<Vec<String>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// The recorded #fileName seam — the row is OPAQUE at this
/// position (the unit carrier — the member surface belongs to
/// the seam side; the value-injection precedent B005-B012); the
/// leg witnesses the firing, the recorded answer rides back.
fn recorded_file_name(_row: &downloads::DownloadRow) -> String {
    DL_LOG.with(|log| log.borrow_mut().push(String::from("file_name")));
    DL_FT_NAME.with(|cell| cell.borrow().clone())
}

/// The recorded fileGroupOf seam — the leg witnesses the
/// VERBATIM name argument; the null answer rides the null leg
/// (the original's `?? undefined` — the Q1550 fold).
fn recorded_file_group_of(name: &str) -> Option<String> {
    DL_LOG.with(|log| log.borrow_mut().push(format!("file_group_of:{name}")));
    DL_FT_GROUP.with(|cell| cell.borrow().clone())
}

/// The recorded joinDownloadStatus delegate seam — the leg
/// witnesses the variadic parts VERBATIM (the pipe join; probe
/// P1 — the delegate receives the parts EXACTLY); the recorded
/// answer rides back. SEAM LIMIT (recorded): the fn-pointer
/// signature carries NO throw leg — the all-empty-parts reduce
/// TypeError of the delegate (the Q1451 sibling) is not
/// representable at this position; the probe witness stays on
/// the port side.
fn recorded_join_download_status(parts: &[&str]) -> String {
    DL_LOG.with(|log| {
        log.borrow_mut()
            .push(format!("join_download_status:{}", parts.join("|")))
    });
    DL_JOIN_ANSWER.with(|cell| cell.borrow().clone())
}

/// The tab-menu projection — the entry fields ride as the object
/// literal; the opaque command handle projects as the EMPTY
/// object (its member surface belongs to the FFI side — the
/// B172 opaque precedent; the PRESENCE rides).
fn tab_menu_json(entries: &[downloads::TabMenuEntry]) -> Value {
    Value::Array(
        entries
            .iter()
            .map(|entry| {
                serde_json::json!({
                    "l10n_id": entry.l10n_id,
                    "command": {},
                })
            })
            .collect(),
    )
}

/// The Q1529 tab_menu wiring (the FILE marker says Q1466 but the
/// QUEUE canon says Q1529 — Q1466 in the queue is
/// downloadsListWrapper (widget.rs); the recorded discrepancy
/// class): the STATIC descriptor — the single entry with the
/// VERBATIM l10n id «library-downloads-clear-all» + the opaque
/// command handle (the module-local clearDownloads target — the
/// handle carries no observable members). PURE (probe
/// witnesses: B036 archive).
pub(in crate::host::equivalence) fn wire_downloads_tab_menu(spec: &TraceSpec) -> Verdict {
    pure_verdict(spec, tab_menu_json(&downloads::tab_menu()))
}

/// The Q1536 downloads_on_list_scrolled_to_end wiring (the
/// attribution oddity RECORDED: the QUEUE points the base hook
/// search.rs:73 — the b40 Q1604 precedent wires the
/// section-specific port, downloads.rs:27): the limiter —
/// visible < limit keeps the limit (the original returns early,
/// NO growth + NO dispatch); visible >= limit grows by the page
/// size (the saturating add — the usize MAX edge pins the
/// saturation; the original's requestUpdate() dispatch rides as
/// the growth bool — the B177 D1 pure-transition precedent).
/// PURE.
pub(in crate::host::equivalence) fn wire_downloads_on_list_scrolled_to_end(
    spec: &TraceSpec,
) -> Verdict {
    let visible_count: usize = serde_json::from_value(spec.call["visible_count"].clone())
        .expect("the downloads_on_list_scrolled_to_end traces carry the visible_count operand");
    let limit: usize = serde_json::from_value(spec.call["limit"].clone())
        .expect("the downloads_on_list_scrolled_to_end traces carry the limit operand");
    let page_size: usize = serde_json::from_value(spec.call["page_size"].clone())
        .expect("the downloads_on_list_scrolled_to_end traces carry the page_size operand");
    let (new_limit, grew) =
        downloads::downloads_on_list_scrolled_to_end(visible_count, limit, page_size);
    pure_verdict(spec, serde_json::json!([new_limit, grew]))
}

/// The Q1547 file wiring (the FILE marker matches the QUEUE
/// canon): the constructor seam receives the target path
/// VERBATIM (probe D3 — no normalization, no trimming, no case
/// change; the empty path included); EXACTLY ONE construction
/// per call; the constructed handle rides back (the generic H
/// instantiates as the recorded u64 handle — the B172 opaque
/// precedent). The leg string witnesses the VERBATIM path.
pub(in crate::host::equivalence) fn wire_downloads_file(spec: &TraceSpec) -> Verdict {
    let path: String = serde_json::from_value(spec.call["path"].clone())
        .expect("the downloads_file traces carry the path operand");
    let handle: u64 = serde_json::from_value(spec.call["handle"].clone())
        .expect("the downloads_file traces carry the handle fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = downloads::file(
        |called| {
            legs.borrow_mut().push(format!("new_file:{called}"));
            handle
        },
        downloads::DownloadPathRow {
            target: downloads::DownloadTargetPath { path },
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1550 file_type wiring (the FILE marker says Q1487 but
/// the QUEUE canon says Q1550 — the recorded discrepancy class):
/// the projection chains the TWO fn-pointer seams — the #fileName
/// leg (the recorded answer; the row is OPAQUE at this position)
/// then the fileGroupOf leg (the VERBATIM name argument in the
/// leg; the null answer rides the `?? undefined` fold — the
/// original's undefined rides as the JSON null). The thread-scoped
/// cells carry the recorded answers (the b45 precedent).
pub(in crate::host::equivalence) fn wire_downloads_file_type(spec: &TraceSpec) -> Verdict {
    let name_answer: String = serde_json::from_value(spec.call["name_answer"].clone())
        .expect("the downloads_file_type traces carry the name_answer fact");
    let group_answer: Option<String> = serde_json::from_value(spec.call["group_answer"].clone())
        .expect("the downloads_file_type traces carry the group_answer fact");
    DL_FT_NAME.with(|cell| *cell.borrow_mut() = name_answer);
    DL_FT_GROUP.with(|cell| *cell.borrow_mut() = group_answer);
    DL_LOG.with(|log| log.borrow_mut().clear());
    let deps = downloads::LazyDownloadsFileType {
        file_name: recorded_file_name,
        file_group_of: recorded_file_group_of,
    };
    let result = downloads::file_type(deps, &downloads::DownloadRow);
    let observed = DL_LOG.with(|log| log.borrow().clone());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1551 active_types wiring (the FILE marker says Q1488 but
/// the QUEUE canon says Q1551 — Q1488 in the queue is
/// onDownloadBatchEnded (widget.rs); the recorded discrepancy
/// class): the filter over the injected FILE_GROUPS list (the
/// value injection — the original reads the module-level import)
/// with the isFilterActive seam — the FIRST argument «type»
/// rides VERBATIM inside the port (probe L-class witness); the
/// leg string witnesses the pair per group, in order.
pub(in crate::host::equivalence) fn wire_downloads_active_types(spec: &TraceSpec) -> Verdict {
    let groups: Vec<String> = serde_json::from_value(spec.call["file_groups"].clone())
        .expect("the downloads_active_types traces carry the file_groups array");
    let answers: std::collections::BTreeMap<String, bool> =
        serde_json::from_value(spec.call["answers"].clone())
            .expect("the downloads_active_types traces carry the answers table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = downloads::active_types(&groups, |kind, id| {
        legs.borrow_mut()
            .push(format!("is_filter_active:{kind}:{id}"));
        *answers
            .get(id)
            .expect("the downloads_active_types traces record every consulted group")
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1552 when_cutoff wiring (the FILE marker matches the
/// QUEUE canon): the JS truthiness on the day count —
/// null/0/-0/NaN are FALSY (the 0 answer), ANY other value
/// TRUTHY (the cutoff arithmetic; probe P4); the clock rides as
/// an INPUT (the B110 format_relative_time precedent — the
/// original reads Date.now() at call time); MS_PER_DAY is the
/// ported search::MS_PER_DAY constant (the original imports it).
/// The f64 result rides the json_f64 normalization (the integral
/// lexical form — the JS Number-to-String mirror); the
/// ±Infinity legs stay unrepresentable (the trace format carries
/// no Infinity — the format_time precedent; probe P4 documents
/// them port-side).
pub(in crate::host::equivalence) fn wire_downloads_when_cutoff(spec: &TraceSpec) -> Verdict {
    let days: Option<f64> = serde_json::from_value(spec.call["active_when_days"].clone())
        .expect("the downloads_when_cutoff traces carry the active_when_days operand");
    let now_ms: f64 = serde_json::from_value(spec.call["now_ms"].clone())
        .expect("the downloads_when_cutoff traces carry the now_ms operand");
    let result = downloads::when_cutoff(days, now_ms);
    pure_verdict(spec, json_f64(result))
}

/// The Q1558 join_status wiring (the FILE marker matches the
/// QUEUE canon; the widget-side byte-identical twin Q1437 is a
/// separate position — the Q1437 precedent): the variadic parts
/// pass to the delegate VERBATIM (probe P1 — EXACTLY ONE delegate
/// call per invocation; the answer passes back); the fn-pointer
/// seam rides the thread-scoped cell (the b45 precedent); the
/// all-empty-parts throw leg is the recorded SEAM LIMIT (the
/// fn-pointer signature carries no throw leg).
pub(in crate::host::equivalence) fn wire_downloads_join_status(spec: &TraceSpec) -> Verdict {
    let parts: Vec<String> = serde_json::from_value(spec.call["parts"].clone())
        .expect("the downloads_join_status traces carry the parts array");
    let answer: String = serde_json::from_value(spec.call["answer"].clone())
        .expect("the downloads_join_status traces carry the answer fact");
    DL_JOIN_ANSWER.with(|cell| *cell.borrow_mut() = answer);
    DL_LOG.with(|log| log.borrow_mut().clear());
    let join = downloads::LazyDownloadsJoinStatus {
        join_download_status: recorded_join_download_status,
    };
    let part_refs: Vec<&str> = parts.iter().map(String::as_str).collect();
    let result = downloads::join_status(join, &part_refs);
    let observed = DL_LOG.with(|log| log.borrow().clone());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1562 opens_when_done wiring (the FILE marker matches the
/// QUEUE canon; the widget-side byte-identical twin Q1417 is a
/// separate position): the conjunction of the negated stopped
/// and the double-negated launchWhenSucceeded (the `!!`
/// projection on the observed bool member is the identity — the
/// B014 precedent); the probe P2 truth table (t/t -> true;
/// t/f -> false; f/t -> false; f/f -> false). PURE. The
/// widget-side carrier is DISTINCT (separate file — recorded).
pub(in crate::host::equivalence) fn wire_downloads_opens_when_done(spec: &TraceSpec) -> Verdict {
    let stopped: bool = serde_json::from_value(spec.call["stopped"].clone())
        .expect("the downloads_opens_when_done traces carry the stopped operand");
    let launch_when_succeeded: bool =
        serde_json::from_value(spec.call["launch_when_succeeded"].clone())
            .expect("the downloads_opens_when_done traces carry the launch_when_succeeded operand");
    let result = downloads::opens_when_done(downloads::DownloadsOpenState {
        stopped,
        launch_when_succeeded,
    });
    pure_verdict(spec, serde_json::json!(result))
}

// --- The DOWNLOADS-TAIL slice B (INTEGRATION-47) ---

thread_local! {
    /// The do_action leg log — the struct carrier's boxed seams
    /// forbid reference capture (the 'static bound); the
    /// thread-scoped cell rides it (the b45/b46 precedent).
    static DL_ACT_LOG: std::cell::RefCell<Vec<String>> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// The copy_file leg log — the same boxed-seam shape.
    static DL_COPY_LOG: std::cell::RefCell<Vec<String>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// The Q1561 show_in_folder wiring (the FILE marker matches the
/// QUEUE canon): the hasFile guard leg FIRST (the false answer
/// rides the EARLY RETURN — zero further legs); the file leg
/// BEFORE the show leg (the argument order — the returned handle
/// flows into the show seam). UNIT (the result rides null — the
/// JS void expression; the B177 D2 precedent).
pub(in crate::host::equivalence) fn wire_downloads_show_in_folder(spec: &TraceSpec) -> Verdict {
    let download: u64 = serde_json::from_value(spec.call["download"].clone())
        .expect("the downloads_show_in_folder traces carry the download handle");
    let has_file_answer: bool = serde_json::from_value(spec.call["has_file_answer"].clone())
        .expect("the downloads_show_in_folder traces carry the has_file_answer fact");
    let file_answer: u64 = serde_json::from_value(spec.call["file_answer"].clone())
        .expect("the downloads_show_in_folder traces carry the file_answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    downloads::show_in_folder(
        download,
        |called| {
            legs.borrow_mut().push(format!("has_file:{called}"));
            has_file_answer
        },
        |called| {
            legs.borrow_mut().push(format!("file:{called}"));
            file_answer
        },
        |handle| {
            legs.borrow_mut()
                .push(format!("show_downloaded_file:{handle}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1563 toggle_open_when_done wiring (the FILE marker
/// matches the QUEUE canon): the negation of the read value; the
/// panel write receives the JUST-WRITTEN bool (the readback —
/// the SAME value rides both write legs); requestUpdate LAST.
/// UNIT.
pub(in crate::host::equivalence) fn wire_downloads_toggle_open_when_done(
    spec: &TraceSpec,
) -> Verdict {
    let read_answer: bool = serde_json::from_value(spec.call["read_answer"].clone())
        .expect("the downloads_toggle_open_when_done traces carry the read_answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    downloads::toggle_open_when_done(
        || {
            legs.borrow_mut()
                .push(String::from("read_launch_when_succeeded"));
            read_answer
        },
        |value| {
            legs.borrow_mut()
                .push(format!("write_launch_when_succeeded:{value}"));
        },
        |value| {
            legs.borrow_mut()
                .push(format!("write_launched_from_panel:{value}"));
        },
        || {
            legs.borrow_mut().push(String::from("request_update"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1565 cancel_download wiring (the FILE marker matches the
/// QUEUE canon): the two-catch chain — the EMPTY catch after
/// cancel (the result discards), the console catch after
/// removePartialData, the finally refresh LAST (the B239 chain
/// modeling — each leg witnesses the handle the previous seam
/// returned). UNIT.
pub(in crate::host::equivalence) fn wire_downloads_cancel_download(spec: &TraceSpec) -> Verdict {
    let download: u64 = serde_json::from_value(spec.call["download"].clone())
        .expect("the downloads_cancel_download traces carry the download handle");
    let cancel_answer: u64 = serde_json::from_value(spec.call["cancel_answer"].clone())
        .expect("the downloads_cancel_download traces carry the cancel_answer fact");
    let remove_answer: u64 = serde_json::from_value(spec.call["remove_answer"].clone())
        .expect("the downloads_cancel_download traces carry the remove_answer fact");
    let catch_answer: u64 = serde_json::from_value(spec.call["catch_answer"].clone())
        .expect("the downloads_cancel_download traces carry the catch_answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    downloads::cancel_download(
        download,
        |called| {
            legs.borrow_mut().push(format!("cancel:{called}"));
            cancel_answer
        },
        |cancelled| {
            legs.borrow_mut().push(format!("catch_noop:{cancelled}"));
        },
        |called| {
            legs.borrow_mut().push(format!("remove_partial:{called}"));
            remove_answer
        },
        |removed| {
            legs.borrow_mut().push(format!("catch_console:{removed}"));
            catch_answer
        },
        |chained| {
            legs.borrow_mut()
                .push(format!("finally_target_refresh:{chained}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1566 open_download wiring (the FILE marker matches the
/// QUEUE canon): the hasFile guard leg; the open seam receives
/// the «tab» literal VERBATIM (the port carries it — the leg
/// witnesses the pair). UNIT.
pub(in crate::host::equivalence) fn wire_downloads_open_download(spec: &TraceSpec) -> Verdict {
    let download: u64 = serde_json::from_value(spec.call["download"].clone())
        .expect("the downloads_open_download traces carry the download handle");
    let has_file_answer: bool = serde_json::from_value(spec.call["has_file_answer"].clone())
        .expect("the downloads_open_download traces carry the has_file_answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    downloads::open_download(
        download,
        |called| {
            legs.borrow_mut().push(format!("has_file:{called}"));
            has_file_answer
        },
        |called, where_arg| {
            legs.borrow_mut()
                .push(format!("open_download:{called}|{where_arg}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1569 delete_download_file wiring (the FILE marker
/// matches the QUEUE canon): the deleteFiles leg receives the
/// flag as a PLAIN read (the value injection — the original
/// reads the lazy import at call time); the console catch rides
/// the pending handle. UNIT.
pub(in crate::host::equivalence) fn wire_downloads_delete_download_file(
    spec: &TraceSpec,
) -> Verdict {
    let download: u64 = serde_json::from_value(spec.call["download"].clone())
        .expect("the downloads_delete_download_file traces carry the download handle");
    let clear_history_on_delete: bool =
        serde_json::from_value(spec.call["clear_history_on_delete"].clone())
            .expect("the downloads_delete_download_file traces carry the flag operand");
    let pending_answer: u64 = serde_json::from_value(spec.call["pending_answer"].clone())
        .expect("the downloads_delete_download_file traces carry the pending_answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    downloads::delete_download_file(
        download,
        clear_history_on_delete,
        |called, flag| {
            legs.borrow_mut()
                .push(format!("delete_download_files:{called}|{flag}"));
            pending_answer
        },
        |pending| {
            legs.borrow_mut().push(format!("catch_console:{pending}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1568 hide_download wiring (the FILE marker says Q1505
/// but the QUEUE canon says Q1568 — the js line :469 matches;
/// the recorded discrepancy class): the generic delete seam; the
/// Result DISCARDS (the port's `let _ =` — the ok and the err
/// variants ride the SAME observable: ONE leg, the null result).
/// E instantiates as String (the wire-side choice — the discard
/// erases the error domain). UNIT.
pub(in crate::host::equivalence) fn wire_downloads_hide_download(spec: &TraceSpec) -> Verdict {
    let discard_err: bool = serde_json::from_value(spec.call["discard_err"].clone())
        .expect("the downloads_hide_download traces carry the discard_err operand");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    downloads::hide_download(&downloads::DownloadRow, |_| {
        legs.borrow_mut().push(String::from("delete_download"));
        if discard_err {
            Err(String::from("recorded"))
        } else {
            Ok(())
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1571 is_action_enabled wiring (the FILE marker matches
/// the QUEUE canon): the eight-case gate — the pause/resume/
/// copy-link/default cases ride the STATE alone (ZERO legs); the
/// open/copy/show fall-through group and the unblock case ride
/// the SEAMS (the leg per firing); the delete case rides the ||
/// short-circuit chain (the has_file leg fires; the chain stops
/// at the first TRUE). The result is the bool projection.
pub(in crate::host::equivalence) fn wire_downloads_is_action_enabled(spec: &TraceSpec) -> Verdict {
    let download: u64 = serde_json::from_value(spec.call["download"].clone())
        .expect("the downloads_is_action_enabled traces carry the download handle");
    let action: String = serde_json::from_value(spec.call["action"].clone())
        .expect("the downloads_is_action_enabled traces carry the action operand");
    let has_partial_data: bool = serde_json::from_value(spec.call["has_partial_data"].clone())
        .expect("the downloads_is_action_enabled traces carry the has_partial_data operand");
    let error: bool = serde_json::from_value(spec.call["error"].clone())
        .expect("the downloads_is_action_enabled traces carry the error operand");
    let stopped: bool = serde_json::from_value(spec.call["stopped"].clone())
        .expect("the downloads_is_action_enabled traces carry the stopped operand");
    let is_data_uri_cleared: bool =
        serde_json::from_value(spec.call["is_data_uri_cleared"].clone())
            .expect("the downloads_is_action_enabled traces carry the is_data_uri_cleared operand");
    let has_file_answer: bool = serde_json::from_value(spec.call["has_file_answer"].clone())
        .expect("the downloads_is_action_enabled traces carry the has_file_answer fact");
    let is_blocked_answer: bool = serde_json::from_value(spec.call["is_blocked_answer"].clone())
        .expect("the downloads_is_action_enabled traces carry the is_blocked_answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let state = downloads::DownloadsActionEnabledState {
        has_partial_data,
        error,
        stopped,
        source: downloads::DownloadSourceUriState {
            is_data_uri_cleared,
        },
    };
    let result = downloads::is_action_enabled(
        &action,
        download,
        state,
        |called| {
            legs.borrow_mut().push(format!("has_file:{called}"));
            has_file_answer
        },
        |called| {
            legs.borrow_mut().push(format!("is_blocked:{called}"));
            is_blocked_answer
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1572 do_action wiring (the FILE marker matches the
/// QUEUE canon): the nine exclusive cases + the NO-default
/// fall-through (the unknown action rides ZERO legs — the
/// original's switch has no default arm). The pause/resume cases
/// ride the TWO-leg chains (the action seam THEN the shared
/// console catch — the B239 modeling); the unblock case carries
/// the download + window handle pair. The boxed seams forbid
/// reference capture ('static) — the thread-scoped cell rides
/// the log. UNIT.
pub(in crate::host::equivalence) fn wire_downloads_do_action(spec: &TraceSpec) -> Verdict {
    let download: u64 = serde_json::from_value(spec.call["download"].clone())
        .expect("the downloads_do_action traces carry the download handle");
    let window: u64 = serde_json::from_value(spec.call["window"].clone())
        .expect("the downloads_do_action traces carry the window handle");
    let action: String = serde_json::from_value(spec.call["action"].clone())
        .expect("the downloads_do_action traces carry the action operand");
    let cancel_answer: u64 = serde_json::from_value(spec.call["cancel_answer"].clone())
        .expect("the downloads_do_action traces carry the cancel_answer fact");
    let start_answer: u64 = serde_json::from_value(spec.call["start_answer"].clone())
        .expect("the downloads_do_action traces carry the start_answer fact");
    DL_ACT_LOG.with(|log| log.borrow_mut().clear());
    let seams = downloads::DoActionSeams {
        open_download: Box::new(|called| {
            DL_ACT_LOG.with(|log| log.borrow_mut().push(format!("open_download:{called}")));
        }),
        copy_file: Box::new(|called| {
            DL_ACT_LOG.with(|log| log.borrow_mut().push(format!("copy_file:{called}")));
        }),
        copy_download_link: Box::new(|called| {
            DL_ACT_LOG.with(|log| {
                log.borrow_mut()
                    .push(format!("copy_download_link:{called}"))
            });
        }),
        show_in_folder: Box::new(|called| {
            DL_ACT_LOG.with(|log| log.borrow_mut().push(format!("show_in_folder:{called}")));
        }),
        cancel: Box::new(move |called| {
            DL_ACT_LOG.with(|log| log.borrow_mut().push(format!("cancel:{called}")));
            cancel_answer
        }),
        catch_console: Box::new(|called| {
            DL_ACT_LOG.with(|log| log.borrow_mut().push(format!("catch_console:{called}")));
        }),
        start: Box::new(move |called| {
            DL_ACT_LOG.with(|log| log.borrow_mut().push(format!("start:{called}")));
            start_answer
        }),
        confirm_unblock: Box::new(|called, win| {
            DL_ACT_LOG.with(|log| {
                log.borrow_mut()
                    .push(format!("confirm_unblock:{called}|{win}"))
            });
        }),
        hide_download: Box::new(|called| {
            DL_ACT_LOG.with(|log| log.borrow_mut().push(format!("hide_download:{called}")));
        }),
        delete_download_file: Box::new(|called| {
            DL_ACT_LOG.with(|log| {
                log.borrow_mut()
                    .push(format!("delete_download_file:{called}"))
            });
        }),
    };
    downloads::do_action(&action, download, window, seams);
    let observed = DL_ACT_LOG.with(|log| log.borrow().clone());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1567 copy_file wiring (the FILE marker matches the
/// QUEUE canon): the hasFile guard (the false answer rides the
/// EARLY RETURN — ONE leg); the happy path chains SIX seams —
/// the VERBATIM contract id «@mozilla.org/widget/transferable;1»
/// (the port carries it; the leg witnesses it), the init with
/// the host-resolved load context, the addDataFlavor with the
/// ported FILE_MIME constant, the file leg BEFORE the
/// setTransferData leg (the argument order), the clipboard set
/// (the null slot + the ambient constant ride host-side). The
/// boxed seams forbid reference capture — the thread-scoped cell
/// rides the log. UNIT.
pub(in crate::host::equivalence) fn wire_downloads_copy_file(spec: &TraceSpec) -> Verdict {
    let download: u64 = serde_json::from_value(spec.call["download"].clone())
        .expect("the downloads_copy_file traces carry the download handle");
    let load_context: u64 = serde_json::from_value(spec.call["load_context"].clone())
        .expect("the downloads_copy_file traces carry the load_context handle");
    let has_file_answer: bool = serde_json::from_value(spec.call["has_file_answer"].clone())
        .expect("the downloads_copy_file traces carry the has_file_answer fact");
    let transferable_handle: u64 = serde_json::from_value(spec.call["transferable_handle"].clone())
        .expect("the downloads_copy_file traces carry the transferable_handle fact");
    let file_answer: u64 = serde_json::from_value(spec.call["file_answer"].clone())
        .expect("the downloads_copy_file traces carry the file_answer fact");
    DL_COPY_LOG.with(|log| log.borrow_mut().clear());
    let seams = downloads::CopyFileSeams {
        has_file: Box::new(move |called| {
            DL_COPY_LOG.with(|log| log.borrow_mut().push(format!("has_file:{called}")));
            has_file_answer
        }),
        create_transferable: Box::new(move |contract| {
            DL_COPY_LOG.with(|log| {
                log.borrow_mut()
                    .push(format!("create_transferable:{contract}"))
            });
            transferable_handle
        }),
        init_transferable: Box::new(move |transferable, context| {
            DL_COPY_LOG.with(|log| {
                log.borrow_mut()
                    .push(format!("init_transferable:{transferable}|{context}"))
            });
        }),
        add_data_flavor: Box::new(move |transferable, mime| {
            DL_COPY_LOG.with(|log| {
                log.borrow_mut()
                    .push(format!("add_data_flavor:{transferable}|{mime}"))
            });
        }),
        file: Box::new(move |called| {
            DL_COPY_LOG.with(|log| log.borrow_mut().push(format!("file:{called}")));
            file_answer
        }),
        set_transfer_data: Box::new(move |transferable, mime, file_handle| {
            DL_COPY_LOG.with(|log| {
                log.borrow_mut().push(format!(
                    "set_transfer_data:{transferable}|{mime}|{file_handle}"
                ))
            });
        }),
        set_clipboard_data: Box::new(move |transferable| {
            DL_COPY_LOG.with(|log| {
                log.borrow_mut()
                    .push(format!("set_clipboard_data:{transferable}"))
            });
        }),
    };
    downloads::copy_file(download, load_context, seams);
    let observed = DL_COPY_LOG.with(|log| log.borrow().clone());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The SPACES-SECTION slice (INTEGRATION-54) — slice A of the
// --- ZenLibrarySpacesSection family: the SIXTEEN light ports (the
// --- hooks, the PURE helpers, the getters, the openers, the TWO
// --- element-lifecycle ports). The heavy half (the drag/pointer
// --- machinery, the width/sizing family, the fill pipeline)
// --- rides the NEXT slice. ---

/// The Q1720 onShown wiring — the single delegation: the shown
/// hook calls the private width updater (the Q1727 sibling — the
/// seam carries the handle; the port body is ONE call). The
/// FILE doc-marker of the port says Q1691 — the QUEUE canon is
/// Q1720 (the recorded b45-class discrepancy).
pub(in crate::host::equivalence) fn wire_spaces_section_on_shown(spec: &TraceSpec) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::on_shown(|| {
        legs.borrow_mut().push(String::from("update_library_width"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1743 realElementFor wiring — the PURE map lookup: the
/// copy-to-real element table answers the recorded value or
/// nothing (the JS Map.get undefined — the null projection).
/// The FILE doc-marker says Q1714 — the QUEUE canon is Q1743
/// (the recorded b45-class discrepancy). PURE.
pub(in crate::host::equivalence) fn wire_spaces_section_real_element_for(
    spec: &TraceSpec,
) -> Verdict {
    let real_elements: std::collections::HashMap<u64, u64> =
        serde_json::from_value(spec.call["real_elements"].clone())
            .expect("the spaces_section_real_element_for traces carry the real_elements table");
    let copy: u64 = serde_json::from_value(spec.call["copy"].clone())
        .expect("the spaces_section_real_element_for traces carry the copy handle");
    pure_verdict(
        spec,
        serde_json::json!(spaces::real_element_for(&real_elements, copy)),
    )
}

/// The Q1744 refreshStripsNow wiring — the single delegation:
/// the immediate refresh calls the private strip filler with
/// the rebuild=true VERBATIM literal. The FILE doc-marker says
/// Q1715 — the QUEUE canon is Q1744 (the recorded b45-class
/// discrepancy; Q1715 is the render row — NOT_STARTED).
pub(in crate::host::equivalence) fn wire_spaces_section_refresh_strips_now(
    spec: &TraceSpec,
) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::refresh_strips_now(|rebuild| {
        legs.borrow_mut().push(format!("fill_strips:{rebuild}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1767 onPlusButtonClick wiring — the single delegation:
/// the click handler opens the workspace creation (the
/// gZenWorkspaces call is host-side). The FILE doc-marker says
/// Q1736 — the QUEUE canon is Q1767 (the recorded b45-class
/// discrepancy; Q1736 is the fillStrips row — NOT_STARTED).
pub(in crate::host::equivalence) fn wire_spaces_section_on_plus_button_click(
    spec: &TraceSpec,
) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::on_plus_button_click(|| {
        legs.borrow_mut()
            .push(String::from("open_workspace_creation"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1721 onHidden wiring — the THREE-leg order: the timer
/// CLEAR runs UNCONDITIONALLY first (no optional chain — the
/// window handle is host-side), then the TWO library legs
/// guarded by the OPTIONAL CHAIN (None → BOTH skipped — probe
/// P1 witness); the «sizing» attribute name + the
/// «--zen-library-content-width» CSS property are VERBATIM.
pub(in crate::host::equivalence) fn wire_spaces_section_on_hidden(spec: &TraceSpec) -> Verdict {
    let library: Option<u64> = serde_json::from_value(spec.call["library"].clone())
        .expect("the spaces_section_on_hidden traces carry the library fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::on_hidden(
        library,
        || {
            legs.borrow_mut().push(String::from("clear_timeout"));
        },
        |handle, name| {
            legs.borrow_mut()
                .push(format!("remove_attribute:{handle}:{name}"));
        },
        |handle, name| {
            legs.borrow_mut()
                .push(format!("remove_style_property:{handle}:{name}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1723 onLibraryOpening wiring — the TWO-leg order
/// (fillStrips → watchCards — probe P2); the rebuild=false +
/// uuids=null literals are VERBATIM; the third argument is the
/// resolved active-cards list (the Q1724 sibling feeds it —
/// the wire joins the handles with «|»).
pub(in crate::host::equivalence) fn wire_spaces_section_on_library_opening(
    spec: &TraceSpec,
) -> Verdict {
    let cards: Vec<u64> = serde_json::from_value(spec.call["active_cards"].clone())
        .expect("the spaces_section_on_library_opening traces carry the active-cards list");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::on_library_opening(
        cards,
        |rebuild, uuids, list| {
            let uuid_text = match uuids {
                Some(value) => value.to_string(),
                None => String::from("null"),
            };
            let cards_text = list
                .iter()
                .map(|handle| handle.to_string())
                .collect::<Vec<String>>()
                .join("|");
            legs.borrow_mut()
                .push(format!("fill_strips:{rebuild}:{uuid_text}:{cards_text}"));
        },
        || {
            legs.borrow_mut().push(String::from("watch_cards"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1724 activeCards wiring — the PURE filter: only the
/// cards whose uuid STRICTLY equals the active workspace
/// survive (the case matters — «A» is not «a»; probe P3); the ORDER
/// preserves; the gZenWorkspaces read is host-side. PURE.
pub(in crate::host::equivalence) fn wire_spaces_section_active_cards(spec: &TraceSpec) -> Verdict {
    let cards: Vec<(u64, String)> = serde_json::from_value(spec.call["cards"].clone())
        .expect("the spaces_section_active_cards traces carry the cards table");
    let active_workspace: String = serde_json::from_value(spec.call["active_workspace"].clone())
        .expect("the spaces_section_active_cards traces carry the active workspace");
    pure_verdict(
        spec,
        serde_json::json!(spaces::active_cards(&cards, &active_workspace)),
    )
}

/// The Q1732 cards wiring — the getter: the VERBATIM selector
/// literal «.zen-library-space» lives in the port; the spread
/// copy is the fresh Vec the seam answers (probe P4).
pub(in crate::host::equivalence) fn wire_spaces_section_cards(spec: &TraceSpec) -> Verdict {
    let found: Vec<u64> = serde_json::from_value(spec.call["found"].clone())
        .expect("the spaces_section_cards traces carry the found list");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = spaces::cards(|selector| {
        legs.borrow_mut()
            .push(format!("query_selector_all:{selector}"));
        found.clone()
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1735 refreshStrips wiring — the LANDING GUARD is
/// port-side (landing → SILENT — zero legs — probe P5); the
/// rebuild=true literal is VERBATIM; the uuids=None default
/// parameter rides the Option (the «null» leg text).
pub(in crate::host::equivalence) fn wire_spaces_section_refresh_strips(
    spec: &TraceSpec,
) -> Verdict {
    let landing: bool = serde_json::from_value(spec.call["landing"].clone())
        .expect("the spaces_section_refresh_strips traces carry the landing fact");
    let uuids: Option<u64> = serde_json::from_value(spec.call["uuids"].clone())
        .expect("the spaces_section_refresh_strips traces carry the uuids fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::refresh_strips(landing, uuids, |rebuild, uuid| {
        let uuid_text = match uuid {
            Some(value) => value.to_string(),
            None => String::from("null"),
        };
        legs.borrow_mut()
            .push(format!("fill_strips:{rebuild}:{uuid_text}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1714 spaceOf wiring — the NULLISH COALESCING chain:
/// the direct getAttribute leg runs FIRST and SHORT-CIRCUITS
/// the closest leg when it wins (probe P1 witness — the
/// closest seam never fires); the TWO selector literals are
/// VERBATIM («zen-workspace-id» / «[zen-workspace-id]»); both
/// null → the None result.
pub(in crate::host::equivalence) fn wire_spaces_section_space_of(spec: &TraceSpec) -> Verdict {
    let target: u64 = serde_json::from_value(spec.call["target"].clone())
        .expect("the spaces_section_space_of traces carry the target handle");
    let direct: Option<String> = serde_json::from_value(spec.call["direct"].clone())
        .expect("the spaces_section_space_of traces carry the direct fact");
    let closest: Option<String> = serde_json::from_value(spec.call["closest"].clone())
        .expect("the spaces_section_space_of traces carry the closest fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = spaces::space_of(
        target,
        |handle, selector| {
            legs.borrow_mut()
                .push(format!("get_attribute:{handle}:{selector}"));
            direct.clone()
        },
        |handle, selector| {
            legs.borrow_mut()
                .push(format!("closest_then_get_attribute:{handle}:{selector}"));
            closest.clone()
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1740 renameIds wiring — the setAttribute leg runs
/// FIRST (probe P2 order witness: the resolved attribute name
/// «zen-library-copy» + the value «true» VERBATIM), then the
/// iteration list (the copy FIRST, then the [id]-selector
/// results in order — the query leg rides the list build),
/// then the FALSY empty-id skip per element (probe P2: the
/// empty id produces NO write) + the «-copy» suffix VERBATIM.
pub(in crate::host::equivalence) fn wire_spaces_section_rename_ids(spec: &TraceSpec) -> Verdict {
    let copy: u64 = serde_json::from_value(spec.call["copy"].clone())
        .expect("the spaces_section_rename_ids traces carry the copy handle");
    let found: Vec<u64> = serde_json::from_value(spec.call["found"].clone())
        .expect("the spaces_section_rename_ids traces carry the found list");
    let ids: std::collections::BTreeMap<String, String> =
        serde_json::from_value(spec.call["ids"].clone())
            .expect("the spaces_section_rename_ids traces carry the ids table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::rename_ids(
        copy,
        |handle, name, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{handle}:{name}:{value}"));
        },
        |selector| {
            legs.borrow_mut()
                .push(format!("query_selector_all:{selector}"));
            found.clone()
        },
        |handle| {
            let id = ids
                .get(&handle.to_string())
                .cloned()
                .expect("the spaces_section_rename_ids traces record every element id");
            legs.borrow_mut().push(format!("read_id:{handle}:{id}"));
            id
        },
        |handle, new_id| {
            legs.borrow_mut()
                .push(format!("write_id:{handle}:{new_id}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1749 openThemePicker wiring — the THREE-argument
/// forward (workspace + currentTarget + event all reach the
/// seam in order — probe P3); the gZenThemePicker resolution
/// is host-side.
pub(in crate::host::equivalence) fn wire_spaces_section_open_theme_picker(
    spec: &TraceSpec,
) -> Verdict {
    let workspace: u64 = serde_json::from_value(spec.call["workspace"].clone())
        .expect("the spaces_section_open_theme_picker traces carry the workspace handle");
    let current_target: u64 = serde_json::from_value(spec.call["current_target"].clone())
        .expect("the spaces_section_open_theme_picker traces carry the current-target handle");
    let event: u64 = serde_json::from_value(spec.call["event"].clone())
        .expect("the spaces_section_open_theme_picker traces carry the event handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::open_theme_picker(workspace, current_target, event, |ws, target, ev| {
        legs.borrow_mut()
            .push(format!("open_for_workspace:{ws}:{target}:{ev}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1750 openActions wiring — the TWO legs (the
/// getElementById with the camelCase «zenWorkspaceMoreActions»
/// VERBATIM — probe P4, then the openPopup with the SEVEN
/// VERBATIM arguments: the anchor «after_end», the numeric
/// offsets 0/0, the booleans true/false).
pub(in crate::host::equivalence) fn wire_spaces_section_open_actions(spec: &TraceSpec) -> Verdict {
    let current_target: u64 = serde_json::from_value(spec.call["current_target"].clone())
        .expect("the spaces_section_open_actions traces carry the current-target handle");
    let event: u64 = serde_json::from_value(spec.call["event"].clone())
        .expect("the spaces_section_open_actions traces carry the event handle");
    let menu: u64 = serde_json::from_value(spec.call["menu"].clone())
        .expect("the spaces_section_open_actions traces carry the menu handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::open_actions(
        current_target,
        event,
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            menu
        },
        |found_menu, target, anchor, offset_x, offset_y, flip_x, flip_y, ev| {
            legs.borrow_mut().push(format!(
                "open_popup:{found_menu}:{target}:{anchor}:{offset_x}:{offset_y}:{flip_x}:{flip_y}:{ev}"
            ));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1756 list wiring — the getter: the VERBATIM class-
/// selector literal «.zen-library-spaces» lives in the port
/// (probe P5); the SINGLE-element query (DISTINCT from the
/// cards getter sibling — querySelector, NOT All).
pub(in crate::host::equivalence) fn wire_spaces_section_list(spec: &TraceSpec) -> Verdict {
    let found: u64 = serde_json::from_value(spec.call["found"].clone())
        .expect("the spaces_section_list traces carry the found handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = spaces::list(|selector| {
        legs.borrow_mut().push(format!("query_selector:{selector}"));
        found
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1717 connectedCallback wiring — the leg sequence: the
/// super call FIRST, then the THREE window data-changed
/// listeners (the SAME handler forwards three times — probe
/// P1), the observer add (the topic «zen-space-gradient-update»
/// VERBATIM), the resize observe, the «dragend» listener, the
/// «scroll» capture=true, the EIGHT-event CONTAINED_EVENTS loop
/// (capture=true) and the THIRTEEN-event STRIP_EVENTS loop (NO
/// capture) — the event lists live in the port (the VERBATIM
/// const arrays :61-70 / :30-44); the legs witness the full
/// order. The own-module placement: the full path
/// zen::library::sections::spaces_lifecycle is the reached one.
pub(in crate::host::equivalence) fn wire_spaces_section_connected_callback(
    spec: &TraceSpec,
) -> Verdict {
    let element: u64 = serde_json::from_value(spec.call["element"].clone())
        .expect("the spaces_section_connected_callback traces carry the element handle");
    let data_changed_handler: u64 =
        serde_json::from_value(spec.call["data_changed_handler"].clone())
            .expect("the spaces_section_connected_callback traces carry the data-changed handler");
    let observer: u64 = serde_json::from_value(spec.call["observer"].clone())
        .expect("the spaces_section_connected_callback traces carry the observer handle");
    let drag_end_handler: u64 = serde_json::from_value(spec.call["drag_end_handler"].clone())
        .expect("the spaces_section_connected_callback traces carry the drag-end handler");
    let scroll_handler: u64 = serde_json::from_value(spec.call["scroll_handler"].clone())
        .expect("the spaces_section_connected_callback traces carry the scroll handler");
    let contain_event_handler: u64 =
        serde_json::from_value(spec.call["contain_event_handler"].clone())
            .expect("the spaces_section_connected_callback traces carry the contain handler");
    let strip_event_handler: u64 = serde_json::from_value(spec.call["strip_event_handler"].clone())
        .expect("the spaces_section_connected_callback traces carry the strip handler");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces_lifecycle::connected_callback(
        || {
            legs.borrow_mut().push(String::from("super_connected"));
        },
        element,
        |event_type, handler| {
            legs.borrow_mut()
                .push(format!("add_window_listener:{event_type}:{handler}"));
        },
        data_changed_handler,
        |obs, topic| {
            legs.borrow_mut()
                .push(format!("add_observer:{obs}:{topic}"));
        },
        observer,
        |el| {
            legs.borrow_mut().push(format!("resize_observe:{el}"));
        },
        drag_end_handler,
        |event_type, handler, capture| {
            legs.borrow_mut().push(format!(
                "add_self_listener:{event_type}:{handler}:{capture}"
            ));
        },
        scroll_handler,
        contain_event_handler,
        strip_event_handler,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1718 disconnectedCallback wiring — the MIRROR of the
/// connected removals (the THREE data-changed + the observer
/// remove + the resize disconnect + the «dragend» + the
/// «scroll» capture=true + the TWO event loops) plus the
/// cleanup legs (the refresh-timer clear bundle + the sizing-
/// timer clear + the OPTIONAL library chain: «sizing»
/// removeAttribute THEN «--zen-library-content-width»
/// removeProperty — probe P2 witness; None → NEITHER library
/// leg).
pub(in crate::host::equivalence) fn wire_spaces_section_disconnected_callback(
    spec: &TraceSpec,
) -> Verdict {
    let data_changed_handler: u64 = serde_json::from_value(
        spec.call["data_changed_handler"].clone(),
    )
    .expect("the spaces_section_disconnected_callback traces carry the data-changed handler");
    let observer: u64 = serde_json::from_value(spec.call["observer"].clone())
        .expect("the spaces_section_disconnected_callback traces carry the observer handle");
    let drag_end_handler: u64 = serde_json::from_value(spec.call["drag_end_handler"].clone())
        .expect("the spaces_section_disconnected_callback traces carry the drag-end handler");
    let scroll_handler: u64 = serde_json::from_value(spec.call["scroll_handler"].clone())
        .expect("the spaces_section_disconnected_callback traces carry the scroll handler");
    let contain_event_handler: u64 =
        serde_json::from_value(spec.call["contain_event_handler"].clone())
            .expect("the spaces_section_disconnected_callback traces carry the contain handler");
    let strip_event_handler: u64 = serde_json::from_value(spec.call["strip_event_handler"].clone())
        .expect("the spaces_section_disconnected_callback traces carry the strip handler");
    let library: Option<u64> = serde_json::from_value(spec.call["library"].clone())
        .expect("the spaces_section_disconnected_callback traces carry the library fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces_lifecycle::disconnected_callback(
        || {
            legs.borrow_mut().push(String::from("super_disconnected"));
        },
        |event_type, handler| {
            legs.borrow_mut()
                .push(format!("remove_window_listener:{event_type}:{handler}"));
        },
        data_changed_handler,
        |obs, topic| {
            legs.borrow_mut()
                .push(format!("remove_observer:{obs}:{topic}"));
        },
        observer,
        || {
            legs.borrow_mut().push(String::from("resize_disconnect"));
        },
        |event_type, handler, capture| {
            legs.borrow_mut().push(format!(
                "remove_self_listener:{event_type}:{handler}:{capture}"
            ));
        },
        drag_end_handler,
        scroll_handler,
        contain_event_handler,
        strip_event_handler,
        || {
            legs.borrow_mut().push(String::from("clear_refresh_timer"));
        },
        || {
            legs.borrow_mut().push(String::from("clear_sizing_timer"));
        },
        library,
        |handle, name| {
            legs.borrow_mut()
                .push(format!("remove_sizing_attribute:{handle}:{name}"));
        },
        |handle, name| {
            legs.borrow_mut()
                .push(format!("remove_content_width_property:{handle}:{name}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The SPACES-SECTION slice (INTEGRATION-55) — slice B of the
// --- ZenLibrarySpacesSection family: the FIFTEEN heavy ports of
// --- the B213-B216 clusters (the tab-landing pair + the
// --- library-closing hook + the rename-key handler; the
// --- rename/drag/metrics family; the lifecycle/drag pair; the
// --- drag-pointer family). The remaining eight ports (the
// --- width/sizing family + the fill pipeline — B217/B218) ride
// --- the NEXT slice. ---

/// The Q1745 beginTabLanding wiring — the FIVE-leg order: the
/// landing flag write FIRST, the refreshStripsNow delegation
/// SECOND, the copyForTab lookup THIRD (the None result
/// SHORT-CIRCUITS the rest — the `?` propagation IS the
/// short-circuit — probe P1), the isConnected guard FOURTH and
/// the bounding-rect truthiness guard FIFTH (ZERO is falsy; the
/// NaN domain stays unrepresentable in the trace format — the
/// json_f64 convention). The result: the copy handle or null.
pub(in crate::host::equivalence) fn wire_spaces_section_begin_tab_landing(
    spec: &TraceSpec,
) -> Verdict {
    let tab: u64 = serde_json::from_value(spec.call["tab"].clone())
        .expect("the spaces_section_begin_tab_landing traces carry the tab handle");
    let copy_answer: Option<u64> = serde_json::from_value(spec.call["copy_answer"].clone())
        .expect("the spaces_section_begin_tab_landing traces carry the copy answer");
    let connected: bool = serde_json::from_value(spec.call["connected"].clone())
        .expect("the spaces_section_begin_tab_landing traces carry the connected fact");
    let rect: (f64, f64) = serde_json::from_value(spec.call["rect"].clone())
        .expect("the spaces_section_begin_tab_landing traces carry the rect pair");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = spaces::begin_tab_landing(
        tab,
        |flag| {
            legs.borrow_mut().push(format!("set_landing:{flag}"));
        },
        || {
            legs.borrow_mut().push(String::from("refresh_strips_now"));
        },
        |handle| {
            legs.borrow_mut().push(format!("copy_for_tab:{handle}"));
            copy_answer
        },
        |handle| {
            legs.borrow_mut().push(format!("is_connected:{handle}"));
            connected
        },
        |handle| {
            legs.borrow_mut()
                .push(format!("get_bounding_rect:{handle}"));
            rect
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1746 copyForTab wiring — the NESTED-LOOP search: the
/// outer card order, the inner copy order, the FIRST match wins
/// (probe P2 witness); the compound selector «.zen-library-space-tabs
/// tab» is VERBATIM port-side and rides the leg text; the
/// realElements answers ride the recorded table (an UNRECORDED
/// copy converges to None — the adapter MISS domain, the Map.get
/// undefined semantics); the copies table is REQUIRED per card
/// (the fixture typo guard — the querySelectorAll always answers
/// a list in JS). The result: the copy handle or null.
pub(in crate::host::equivalence) fn wire_spaces_section_copy_for_tab(spec: &TraceSpec) -> Verdict {
    let cards: Vec<u64> = serde_json::from_value(spec.call["cards"].clone())
        .expect("the spaces_section_copy_for_tab traces carry the cards list");
    let tab: u64 = serde_json::from_value(spec.call["tab"].clone())
        .expect("the spaces_section_copy_for_tab traces carry the tab handle");
    let copies: std::collections::BTreeMap<String, Vec<u64>> =
        serde_json::from_value(spec.call["copies"].clone())
            .expect("the spaces_section_copy_for_tab traces carry the copies table");
    let real_elements: std::collections::BTreeMap<String, Option<u64>> =
        serde_json::from_value(spec.call["real_elements"].clone())
            .expect("the spaces_section_copy_for_tab traces carry the real_elements table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = spaces::copy_for_tab(
        &cards,
        tab,
        |card, selector| {
            legs.borrow_mut()
                .push(format!("query_selector_all:{card}:{selector}"));
            copies
                .get(&card.to_string())
                .cloned()
                .expect("the spaces_section_copy_for_tab traces record every card's copies")
        },
        |copy| {
            legs.borrow_mut().push(format!("real_element_for:{copy}"));
            real_elements.get(&copy.to_string()).cloned().flatten()
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1722 onLibraryClosing wiring — the SEVEN-leg order: the
/// observer disconnect BEHIND the optional chain (None → the leg
/// skipped — probe P3 witness), the cardsInView clear, the
/// per-card query → replaceChildren pair in order (the tabs
/// table is REQUIRED per card — the fixture typo guard), the
/// pendingSpaces Set-reset and the timer clear/null bundle.
pub(in crate::host::equivalence) fn wire_spaces_section_on_library_closing(
    spec: &TraceSpec,
) -> Verdict {
    let observer: Option<u64> = serde_json::from_value(spec.call["observer"].clone())
        .expect("the spaces_section_on_library_closing traces carry the observer fact");
    let cards: Vec<u64> = serde_json::from_value(spec.call["cards"].clone())
        .expect("the spaces_section_on_library_closing traces carry the cards list");
    let tabs: std::collections::BTreeMap<String, u64> =
        serde_json::from_value(spec.call["tabs"].clone())
            .expect("the spaces_section_on_library_closing traces carry the tabs table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::on_library_closing(
        observer,
        &cards,
        |handle| {
            legs.borrow_mut()
                .push(format!("disconnect_observer:{handle}"));
        },
        || {
            legs.borrow_mut().push(String::from("clear_cards_in_view"));
        },
        |card, selector| {
            legs.borrow_mut()
                .push(format!("query_selector:{card}:{selector}"));
            tabs.get(&card.to_string())
                .cloned()
                .expect("the spaces_section_on_library_closing traces record every card's tabs")
        },
        |handle| {
            legs.borrow_mut().push(format!("replace_children:{handle}"));
        },
        || {
            legs.borrow_mut().push(String::from("reset_pending_spaces"));
        },
        || {
            legs.borrow_mut().push(String::from("clear_refresh_timer"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1753 onRenameKeyDown wiring — the KEY DISPATCH: the
/// STRICT-equality keys «Enter» / «Escape» are VERBATIM (probe
/// P4 witness: Enter → the commit leg; Escape → the clear leg;
/// ANY other key → SILENT — zero legs).
pub(in crate::host::equivalence) fn wire_spaces_section_on_rename_key_down(
    spec: &TraceSpec,
) -> Verdict {
    let key: String = serde_json::from_value(spec.call["key"].clone())
        .expect("the spaces_section_on_rename_key_down traces carry the key fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::on_rename_key_down(
        &key,
        || {
            legs.borrow_mut().push(String::from("commit_rename"));
        },
        || {
            legs.borrow_mut().push(String::from("clear_renaming"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1752 commitRename wiring — the GUARD-FIRST order: the
/// uuid read + the strict compare run BEFORE anything else (the
/// mismatch → the read leg ALONE — probe P1 witness); the trim
/// is PORT-side (the leg carries the bare seam name — the raw
/// input rides the call; the trimmed result rides the write leg);
/// the renaming clear is UNCONDITIONAL (the clear precedes the
/// guard); the truthiness + strict inequality guard the write →
/// save pair (an equal or empty-after-trim name → NO write).
pub(in crate::host::equivalence) fn wire_spaces_section_commit_rename(spec: &TraceSpec) -> Verdict {
    let workspace: u64 = serde_json::from_value(spec.call["workspace"].clone())
        .expect("the spaces_section_commit_rename traces carry the workspace handle");
    let renaming: Option<u64> = serde_json::from_value(spec.call["renaming"].clone())
        .expect("the spaces_section_commit_rename traces carry the renaming fact");
    let uuid_answer: Option<u64> = serde_json::from_value(spec.call["uuid_answer"].clone())
        .expect("the spaces_section_commit_rename traces carry the uuid answer");
    let input_value: String = serde_json::from_value(spec.call["input_value"].clone())
        .expect("the spaces_section_commit_rename traces carry the input value");
    let name_answer: String = serde_json::from_value(spec.call["name_answer"].clone())
        .expect("the spaces_section_commit_rename traces carry the name answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::commit_rename(
        workspace,
        renaming,
        |handle| {
            let uuid_text = match uuid_answer {
                Some(value) => value.to_string(),
                None => String::from("null"),
            };
            legs.borrow_mut()
                .push(format!("read_uuid:{handle}:{uuid_text}"));
            uuid_answer
        },
        || {
            legs.borrow_mut().push(String::from("read_input_value"));
            input_value.clone()
        },
        || {
            legs.borrow_mut().push(String::from("clear_renaming"));
        },
        |handle| {
            legs.borrow_mut()
                .push(format!("read_name:{handle}:{name_answer}"));
            name_answer.clone()
        },
        |handle, new_name| {
            legs.borrow_mut()
                .push(format!("write_name:{handle}:{new_name}"));
        },
        |handle| {
            legs.borrow_mut().push(format!("save_workspace:{handle}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1757 onPointerMove wiring — the STRICT -1 sentinel
/// guard (probe P2 witness: ONLY -1 is silent; -2 and 0 and 3
/// all run); the clientX write + the updateDrag delegation order
/// (the Q1758 sibling via the seam). The f64 clientX leg takes
/// the Rust Display form (the integral values never carry the
/// .0 tail — the JS toString corner).
pub(in crate::host::equivalence) fn wire_spaces_section_on_pointer_move(
    spec: &TraceSpec,
) -> Verdict {
    let client_x: f64 = serde_json::from_value(spec.call["client_x"].clone())
        .expect("the spaces_section_on_pointer_move traces carry the clientX fact");
    let drag_index: i64 = serde_json::from_value(spec.call["drag_index"].clone())
        .expect("the spaces_section_on_pointer_move traces carry the dragIndex fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::on_pointer_move(
        client_x,
        drag_index,
        |value| {
            legs.borrow_mut()
                .push(format!("write_last_pointer_x:{value}"));
        },
        || {
            legs.borrow_mut().push(String::from("update_drag"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1766 plusButtonWidth wiring — BOTH queries run BEFORE
/// the null guard (probe P3 witness: the list-null case still
/// queries the button); the selector answers ride the recorded
/// ORDER (the queries fire in source order — the two VERBATIM
/// literals «.zen-library-spaces» / «.zen-swipe-add-space-container»
/// ride the leg text); the TWO truthiness fallbacks are port-side
/// (the PLUS_BUTTON_WIDTH_PX 50 constant; the raw width/gap ride
/// the call). The f64 result rides the json_f64 normalization.
pub(in crate::host::equivalence) fn wire_spaces_section_plus_button_width(
    spec: &TraceSpec,
) -> Verdict {
    let answers: Vec<Option<u64>> = serde_json::from_value(spec.call["selector_answers"].clone())
        .expect("the spaces_section_plus_button_width traces carry the selector answers");
    let width: f64 = serde_json::from_value(spec.call["width"].clone())
        .expect("the spaces_section_plus_button_width traces carry the width fact");
    let gap: f64 = serde_json::from_value(spec.call["gap"].clone())
        .expect("the spaces_section_plus_button_width traces carry the gap fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answers = std::cell::RefCell::new(answers.into_iter());
    let result = spaces::plus_button_width(
        |selector| {
            legs.borrow_mut().push(format!("query_selector:{selector}"));
            answers
                .borrow_mut()
                .next()
                .expect("the spaces_section_plus_button_width traces carry both selector answers")
        },
        |handle| {
            legs.borrow_mut().push(format!("get_bounds_width:{handle}"));
            width
        },
        |handle| {
            legs.borrow_mut().push(format!("get_column_gap:{handle}"));
            gap
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1731 cardsWidth wiring — the PADDING leg runs BEFORE the
/// empty guard (probe P4 witness: the empty-cards case still
/// reads the padding); the sum order left(last) → width(last) →
/// left(first) → padding is port-side; the offset tables are
/// REQUIRED per read handle (the fixture typo guard); the
/// get_padding pair rides the call as the [left, right] array.
/// The f64 result rides the json_f64 normalization.
pub(in crate::host::equivalence) fn wire_spaces_section_cards_width(spec: &TraceSpec) -> Verdict {
    let list: u64 = serde_json::from_value(spec.call["list"].clone())
        .expect("the spaces_section_cards_width traces carry the list handle");
    let cards: Vec<u64> = serde_json::from_value(spec.call["cards"].clone())
        .expect("the spaces_section_cards_width traces carry the cards list");
    let padding: (f64, f64) = serde_json::from_value(spec.call["padding"].clone())
        .expect("the spaces_section_cards_width traces carry the padding pair");
    let offset_lefts: std::collections::BTreeMap<String, f64> =
        serde_json::from_value(spec.call["offset_lefts"].clone())
            .expect("the spaces_section_cards_width traces carry the offset_lefts table");
    let offset_widths: std::collections::BTreeMap<String, f64> =
        serde_json::from_value(spec.call["offset_widths"].clone())
            .expect("the spaces_section_cards_width traces carry the offset_widths table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = spaces::cards_width(
        list,
        &cards,
        |handle| {
            legs.borrow_mut().push(format!("get_padding:{handle}"));
            padding
        },
        |handle| {
            legs.borrow_mut().push(format!("offset_left:{handle}"));
            offset_lefts
                .get(&handle.to_string())
                .copied()
                .expect("the spaces_section_cards_width traces record every offsetLeft read")
        },
        |handle| {
            legs.borrow_mut().push(format!("offset_width:{handle}"));
            offset_widths
                .get(&handle.to_string())
                .copied()
                .expect("the spaces_section_cards_width traces record every offsetWidth read")
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1733 updateScrollBorders wiring — the FALSY-body guard
/// (None → SILENT — zero legs — probe P5 witness: the metrics
/// are NOT read); the attribute names «scrolled-top» /
/// «scrolled-bottom» + the threshold 1 are VERBATIM; the TOP
/// toggle runs FIRST (probe P5 order witness); the compound
/// bottom condition is port-side. The metrics triple rides the
/// call as the [scrollHeight, clientHeight, scrollTop] array.
pub(in crate::host::equivalence) fn wire_spaces_section_update_scroll_borders(
    spec: &TraceSpec,
) -> Verdict {
    let body: Option<u64> = serde_json::from_value(spec.call["body"].clone())
        .expect("the spaces_section_update_scroll_borders traces carry the body fact");
    let metrics: (f64, f64, f64) = serde_json::from_value(spec.call["metrics"].clone())
        .expect("the spaces_section_update_scroll_borders traces carry the metrics triple");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::update_scroll_borders(
        body,
        |handle| {
            legs.borrow_mut().push(format!("read_metrics:{handle}"));
            metrics
        },
        |handle, name, forced| {
            legs.borrow_mut()
                .push(format!("toggle_attribute:{handle}:{name}:{forced}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1719 updated wiring — the FULL lifecycle order: the
/// super leg FIRST, the activeCards call INSIDE the fillStrips
/// delegation (the argument evaluation order — the active_cards
/// leg precedes the fill_strips leg; the rebuild=false +
/// uuids=null literals VERBATIM; the cards list joins with «|»),
/// the watchCards + updateLibraryWidth delegations, the per-card
/// query → updateScrollBorders pair (the bodies table rides the
/// MISS domain — an unrecorded card converges to None, the
/// querySelector null semantics), then the renaming branch (the
/// has() check FIRST + the truthiness; the input None → NEITHER
/// the focus NOR the select leg — probe P3 witness).
pub(in crate::host::equivalence) fn wire_spaces_section_updated(spec: &TraceSpec) -> Verdict {
    let active: Vec<u64> = serde_json::from_value(spec.call["active_cards"].clone())
        .expect("the spaces_section_updated traces carry the active-cards list");
    let cards: Vec<u64> = serde_json::from_value(spec.call["cards"].clone())
        .expect("the spaces_section_updated traces carry the cards list");
    let bodies: std::collections::BTreeMap<String, Option<u64>> =
        serde_json::from_value(spec.call["bodies"].clone())
            .expect("the spaces_section_updated traces carry the bodies table");
    let renaming_changed: bool = serde_json::from_value(spec.call["renaming_changed"].clone())
        .expect("the spaces_section_updated traces carry the renaming_changed fact");
    let renaming: Option<u64> = serde_json::from_value(spec.call["renaming"].clone())
        .expect("the spaces_section_updated traces carry the renaming fact");
    let input_answer: Option<u64> = serde_json::from_value(spec.call["input"].clone())
        .expect("the spaces_section_updated traces carry the input answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::updated(
        || {
            legs.borrow_mut().push(String::from("super_updated"));
        },
        || {
            legs.borrow_mut().push(String::from("active_cards"));
            active.clone()
        },
        |rebuild, uuids, list| {
            let uuid_text = match uuids {
                Some(value) => value.to_string(),
                None => String::from("null"),
            };
            let cards_text = list
                .iter()
                .map(|handle| handle.to_string())
                .collect::<Vec<String>>()
                .join("|");
            legs.borrow_mut()
                .push(format!("fill_strips:{rebuild}:{uuid_text}:{cards_text}"));
        },
        || {
            legs.borrow_mut().push(String::from("watch_cards"));
        },
        || {
            legs.borrow_mut().push(String::from("update_library_width"));
        },
        &cards,
        |card, selector| {
            legs.borrow_mut()
                .push(format!("query_body:{card}:{selector}"));
            bodies.get(&card.to_string()).cloned().flatten()
        },
        |body| {
            let body_text = match body {
                Some(value) => value.to_string(),
                None => String::from("null"),
            };
            legs.borrow_mut()
                .push(format!("update_scroll_borders:{body_text}"));
        },
        renaming_changed,
        renaming,
        |selector| {
            legs.borrow_mut().push(format!("query_input:{selector}"));
            input_answer
        },
        |handle| {
            legs.borrow_mut().push(format!("focus_input:{handle}"));
        },
        |handle| {
            legs.borrow_mut().push(format!("select_input:{handle}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1758 updateDrag wiring — the scroll/travel arithmetic
/// is PORT-side (the left-to-right sum); the translate template
/// suffix «px 0» is VERBATIM (the leg carries the port-formatted
/// string — the Rust Display form of the travel, the JS toString
/// corner); the card read uses get() (the out-of-range index
/// SKIPS the translate leg defensively — the host invariant
/// keeps the index in range on the real path); the filter count
/// is STRICT > (equality does NOT count — probe P4 witness);
/// the equal-index corner → NEITHER the drop-index write NOR the
/// shift leg. The cards list of the shift leg joins with «|».
pub(in crate::host::equivalence) fn wire_spaces_section_update_drag(spec: &TraceSpec) -> Verdict {
    let cards: Vec<u64> = serde_json::from_value(spec.call["cards"].clone())
        .expect("the spaces_section_update_drag traces carry the cards list");
    let scroll_left: f64 = serde_json::from_value(spec.call["scroll_left"].clone())
        .expect("the spaces_section_update_drag traces carry the scrollLeft fact");
    let drag_start_scroll: f64 = serde_json::from_value(spec.call["drag_start_scroll"].clone())
        .expect("the spaces_section_update_drag traces carry the dragStartScroll fact");
    let last_pointer_x: f64 = serde_json::from_value(spec.call["last_pointer_x"].clone())
        .expect("the spaces_section_update_drag traces carry the lastPointerX fact");
    let drag_start_x: f64 = serde_json::from_value(spec.call["drag_start_x"].clone())
        .expect("the spaces_section_update_drag traces carry the dragStartX fact");
    let drag_index: usize = serde_json::from_value(spec.call["drag_index"].clone())
        .expect("the spaces_section_update_drag traces carry the dragIndex fact");
    let drag_center_x: f64 = serde_json::from_value(spec.call["drag_center_x"].clone())
        .expect("the spaces_section_update_drag traces carry the dragCenterX fact");
    let slot_centers: Vec<f64> = serde_json::from_value(spec.call["slot_centers"].clone())
        .expect("the spaces_section_update_drag traces carry the slotCenters list");
    let drop_index: usize = serde_json::from_value(spec.call["drop_index"].clone())
        .expect("the spaces_section_update_drag traces carry the dropIndex fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::update_drag(
        &cards,
        scroll_left,
        drag_start_scroll,
        last_pointer_x,
        drag_start_x,
        drag_index,
        drag_center_x,
        &slot_centers,
        drop_index,
        |card, translate| {
            legs.borrow_mut()
                .push(format!("set_style_translate:{card}:{translate}"));
        },
        |index| {
            legs.borrow_mut().push(format!("set_drop_index:{index}"));
        },
        |shifted| {
            let text = shifted
                .iter()
                .map(|handle| handle.to_string())
                .collect::<Vec<String>>()
                .join("|");
            legs.borrow_mut().push(format!("shift_cards:{text}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1754 onPointerDown wiring — the button guard FIRST
/// (buttons 1/2 → SILENT — zero legs — probe P1 witness); the
/// full path carries 16 legs: the closest lookup, the TWO index
/// writes (the indexOf — a miss gives -1 and the FULL path still
/// runs — probe P1 miss witness), the TWO clientX writes, the
/// scrollLeft read + write, the card bounds + the center write,
/// the per-slot bounds legs (the -1 sentinel passes ALL cards),
/// the slot-centers write (the f64 Display form, «|»-joined),
/// the «dragging» attribute, the pointer capture, the
/// preventDefault and the autoScroll delegation; the null-card
/// STOP after the 7-leg prefix (JS throws at the bounds of null
/// — the port returns, no panic — B193).
pub(in crate::host::equivalence) fn wire_spaces_section_on_pointer_down(
    spec: &TraceSpec,
) -> Verdict {
    let button: i64 = serde_json::from_value(spec.call["button"].clone())
        .expect("the spaces_section_on_pointer_down traces carry the button fact");
    let client_x: f64 = serde_json::from_value(spec.call["client_x"].clone())
        .expect("the spaces_section_on_pointer_down traces carry the clientX fact");
    let pointer_id: u64 = serde_json::from_value(spec.call["pointer_id"].clone())
        .expect("the spaces_section_on_pointer_down traces carry the pointerId fact");
    let cards: Vec<u64> = serde_json::from_value(spec.call["cards"].clone())
        .expect("the spaces_section_on_pointer_down traces carry the cards list");
    let card_answer: Option<u64> = serde_json::from_value(spec.call["closest"].clone())
        .expect("the spaces_section_on_pointer_down traces carry the closest answer");
    let scroll_left: f64 = serde_json::from_value(spec.call["scroll_left"].clone())
        .expect("the spaces_section_on_pointer_down traces carry the scrollLeft fact");
    let bounds: std::collections::BTreeMap<String, [f64; 2]> =
        serde_json::from_value(spec.call["bounds"].clone())
            .expect("the spaces_section_on_pointer_down traces carry the bounds table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::on_pointer_down(
        button,
        client_x,
        pointer_id,
        &cards,
        |selector| {
            legs.borrow_mut().push(format!("closest_card:{selector}"));
            card_answer
        },
        || {
            legs.borrow_mut()
                .push(format!("read_scroll_left:{scroll_left}"));
            scroll_left
        },
        |handle| {
            legs.borrow_mut().push(format!("bounds_of:{handle}"));
            let pair = bounds
                .get(&handle.to_string())
                .copied()
                .expect("the spaces_section_on_pointer_down traces record every bounds read");
            (pair[0], pair[1])
        },
        |value| {
            legs.borrow_mut().push(format!("write_drag_index:{value}"));
        },
        |value| {
            legs.borrow_mut().push(format!("write_drop_index:{value}"));
        },
        |value| {
            legs.borrow_mut()
                .push(format!("write_drag_start_x:{value}"));
        },
        |value| {
            legs.borrow_mut()
                .push(format!("write_last_pointer_x:{value}"));
        },
        |value| {
            legs.borrow_mut()
                .push(format!("write_drag_start_scroll:{value}"));
        },
        |value| {
            legs.borrow_mut()
                .push(format!("write_drag_center_x:{value}"));
        },
        |centers| {
            let text = centers
                .iter()
                .map(|center| format!("{center}"))
                .collect::<Vec<String>>()
                .join("|");
            legs.borrow_mut().push(format!("write_slot_centers:{text}"));
        },
        |card, name, value| {
            legs.borrow_mut()
                .push(format!("set_card_attr:{card}:{name}:{value}"));
        },
        |pid| {
            legs.borrow_mut().push(format!("set_pointer_capture:{pid}"));
        },
        || {
            legs.borrow_mut().push(String::from("prevent_default"));
        },
        || {
            legs.borrow_mut().push(String::from("auto_scroll"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1759 autoScroll wiring — the STRICT -1 sentinel guard
/// (-1 → SILENT; -2 RUNS — probe P2 witness); the list getter +
/// the bounds (left, right); the edge arithmetic (the SCROLL_EDGE_PX
/// 48 / SCROLL_STEP_PX 12 constants are port-side; the equality
/// corner — exactly left+48 → NO step); the scroll write with
/// the RE-READ clamp capture (the read seam answers the recorded
/// [before, after] sequence — the partial clamp runs the
/// updateDrag leg, the full clamp does NOT — probe P2); the
/// UNCONDITIONAL rAF schedule tail.
pub(in crate::host::equivalence) fn wire_spaces_section_auto_scroll(spec: &TraceSpec) -> Verdict {
    let drag_index: i64 = serde_json::from_value(spec.call["drag_index"].clone())
        .expect("the spaces_section_auto_scroll traces carry the dragIndex fact");
    let last_pointer_x: f64 = serde_json::from_value(spec.call["last_pointer_x"].clone())
        .expect("the spaces_section_auto_scroll traces carry the lastPointerX fact");
    let list: u64 = serde_json::from_value(spec.call["list"].clone())
        .expect("the spaces_section_auto_scroll traces carry the list handle");
    let rect: (f64, f64) = serde_json::from_value(spec.call["rect"].clone())
        .expect("the spaces_section_auto_scroll traces carry the rect pair");
    let scroll_lefts: Vec<f64> = serde_json::from_value(spec.call["scroll_lefts"].clone())
        .expect("the spaces_section_auto_scroll traces carry the scrollLeft sequence");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let mut lefts = scroll_lefts.into_iter();
    spaces::auto_scroll(
        drag_index,
        last_pointer_x,
        |selector| {
            legs.borrow_mut().push(format!("query_list:{selector}"));
            list
        },
        |handle| {
            legs.borrow_mut().push(format!("bounds_of:{handle}"));
            rect
        },
        || {
            let value = lefts
                .next()
                .expect("the spaces_section_auto_scroll traces carry the full scrollLeft sequence");
            legs.borrow_mut().push(format!("read_scroll_left:{value}"));
            value
        },
        |value| {
            legs.borrow_mut().push(format!("write_scroll_left:{value}"));
        },
        || {
            legs.borrow_mut().push(String::from("update_drag"));
        },
        || {
            legs.borrow_mut().push(String::from("schedule_frame"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1760 shiftCards wiring — the per-card ordered iteration;
/// the two STRICT boundary compares («left»/«right» literals
/// VERBATIM; the empty string → the remove leg); the -1/-1
/// sentinel pair → ALL removes (probe P3 witness); the i64
/// indices carry the sentinel (the update_drag sibling indexes
/// with usize — the sentinel corner is CORE here).
pub(in crate::host::equivalence) fn wire_spaces_section_shift_cards(spec: &TraceSpec) -> Verdict {
    let drag_index: i64 = serde_json::from_value(spec.call["drag_index"].clone())
        .expect("the spaces_section_shift_cards traces carry the dragIndex fact");
    let drop_index: i64 = serde_json::from_value(spec.call["drop_index"].clone())
        .expect("the spaces_section_shift_cards traces carry the dropIndex fact");
    let cards: Vec<u64> = serde_json::from_value(spec.call["cards"].clone())
        .expect("the spaces_section_shift_cards traces carry the cards list");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::shift_cards(
        drag_index,
        drop_index,
        &cards,
        |card, name, value| {
            legs.borrow_mut()
                .push(format!("set_card_attr:{card}:{name}:{value}"));
        },
        |card, name| {
            legs.borrow_mut()
                .push(format!("remove_card_attr:{card}:{name}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1762 onPointerUp wiring — the STRICT -1 sentinel guard
/// (probe P4); the capture release + the UNCONDITIONAL
/// cancelAnimationFrame (the null/zero handles are DOM no-ops
/// but the CALL happens — the «null» leg text); the frame-null
/// write; the moved short-circuit (the drop !== drag pair AND
/// the «pointerup» event type — the pointercancel type → NOT
/// moved); the drop capture BEFORE the -1 resets; the list
/// «no-transition» attribute; the reorder → await branch (the
/// TWO JS await points are linearized seams — the host wires
/// the real waits); the per-card 3-leg cleanup (the empty
/// translate string rides the leg text); the rAF-promise await +
/// the attribute removal.
pub(in crate::host::equivalence) fn wire_spaces_section_on_pointer_up(spec: &TraceSpec) -> Verdict {
    let drag_index: i64 = serde_json::from_value(spec.call["drag_index"].clone())
        .expect("the spaces_section_on_pointer_up traces carry the dragIndex fact");
    let drop_index: i64 = serde_json::from_value(spec.call["drop_index"].clone())
        .expect("the spaces_section_on_pointer_up traces carry the dropIndex fact");
    let pointer_id: u64 = serde_json::from_value(spec.call["pointer_id"].clone())
        .expect("the spaces_section_on_pointer_up traces carry the pointerId fact");
    let event_type: String = serde_json::from_value(spec.call["event_type"].clone())
        .expect("the spaces_section_on_pointer_up traces carry the event_type fact");
    let workspace_uuid: u64 = serde_json::from_value(spec.call["workspace_uuid"].clone())
        .expect("the spaces_section_on_pointer_up traces carry the workspace uuid");
    let scroll_frame: Option<u64> = serde_json::from_value(spec.call["scroll_frame"].clone())
        .expect("the spaces_section_on_pointer_up traces carry the scrollFrame fact");
    let cards: Vec<u64> = serde_json::from_value(spec.call["cards"].clone())
        .expect("the spaces_section_on_pointer_up traces carry the cards list");
    let list: u64 = serde_json::from_value(spec.call["list"].clone())
        .expect("the spaces_section_on_pointer_up traces carry the list handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::on_pointer_up(
        drag_index,
        drop_index,
        pointer_id,
        &event_type,
        workspace_uuid,
        scroll_frame,
        &cards,
        |pid| {
            legs.borrow_mut()
                .push(format!("release_pointer_capture:{pid}"));
        },
        |frame| {
            let frame_text = match frame {
                Some(value) => value.to_string(),
                None => String::from("null"),
            };
            legs.borrow_mut().push(format!("cancel_frame:{frame_text}"));
        },
        || {
            legs.borrow_mut()
                .push(String::from("write_scroll_frame_null"));
        },
        |value| {
            legs.borrow_mut().push(format!("write_drag_index:{value}"));
        },
        |value| {
            legs.borrow_mut().push(format!("write_drop_index:{value}"));
        },
        |selector| {
            legs.borrow_mut().push(format!("query_list:{selector}"));
            list
        },
        |handle, name, value| {
            legs.borrow_mut()
                .push(format!("set_list_attr:{handle}:{name}:{value}"));
        },
        |uuid, drop| {
            legs.borrow_mut()
                .push(format!("reorder_workspace:{uuid}:{drop}"));
        },
        || {
            legs.borrow_mut().push(String::from("await_update"));
        },
        |card, name| {
            legs.borrow_mut()
                .push(format!("remove_card_attr:{card}:{name}"));
        },
        |card, translate| {
            legs.borrow_mut()
                .push(format!("write_card_translate:{card}:{translate}"));
        },
        || {
            legs.borrow_mut().push(String::from("await_frame"));
        },
        |handle, name| {
            legs.borrow_mut()
                .push(format!("remove_list_attr:{handle}:{name}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The SPACES-SECTION slice (INTEGRATION-56) — slice C of the
// --- ZenLibrarySpacesSection family: the EIGHT remaining ports of
// --- the B217/B218 clusters (the width/sizing quartet; the fill
// --- pipeline). The family is COMPLETE after this slice. ---

/// The Q1727 updateLibraryWidth wiring — the OPTIONAL library
/// chain («#zen-library-side» VERBATIM — None → the side seam is
/// NEVER called) + the list query BEFORE the guard + the TRIPLE
/// guard (the left-to-right short-circuit) + the «{sum}px»
/// template (the left-to-right f64 sum — the Rust Display form) +
/// the STRICT getPropertyValue equality guard
/// («--zen-library-content-width» VERBATIM — the near-case
/// «320PX» does NOT match — probe P1 witness) + the
/// markResizing delegation — 8 legs on the full path.
pub(in crate::host::equivalence) fn wire_spaces_section_update_library_width(
    spec: &TraceSpec,
) -> Verdict {
    let library: Option<u64> = serde_json::from_value(spec.call["library"].clone())
        .expect("the spaces_section_update_library_width traces carry the library fact");
    let hidden: bool = serde_json::from_value(spec.call["hidden"].clone())
        .expect("the spaces_section_update_library_width traces carry the hidden fact");
    let side_answer: Option<u64> = serde_json::from_value(spec.call["side_answer"].clone())
        .expect("the spaces_section_update_library_width traces carry the side answer");
    let list_answer: Option<u64> = serde_json::from_value(spec.call["list_answer"].clone())
        .expect("the spaces_section_update_library_width traces carry the list answer");
    let side_width: f64 = serde_json::from_value(spec.call["side_width"].clone())
        .expect("the spaces_section_update_library_width traces carry the side width");
    let cards_width: f64 = serde_json::from_value(spec.call["cards_width"].clone())
        .expect("the spaces_section_update_library_width traces carry the cards width");
    let plus_width: f64 = serde_json::from_value(spec.call["plus_width"].clone())
        .expect("the spaces_section_update_library_width traces carry the plus width");
    let property_answer: String = serde_json::from_value(spec.call["property_answer"].clone())
        .expect("the spaces_section_update_library_width traces carry the property answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::update_library_width(
        library,
        hidden,
        |handle, selector| {
            legs.borrow_mut()
                .push(format!("query_side:{handle}:{selector}"));
            side_answer
        },
        |selector| {
            legs.borrow_mut().push(format!("query_list:{selector}"));
            list_answer
        },
        |handle| {
            legs.borrow_mut().push(format!("bounds_width:{handle}"));
            side_width
        },
        |handle| {
            legs.borrow_mut().push(format!("cards_width:{handle}"));
            cards_width
        },
        || {
            legs.borrow_mut().push(String::from("plus_button_width"));
            plus_width
        },
        |handle, prop| {
            legs.borrow_mut()
                .push(format!("get_property:{handle}:{prop}"));
            property_answer
        },
        |handle, prop, value| {
            legs.borrow_mut()
                .push(format!("set_property:{handle}:{prop}:{value}"));
        },
        || {
            legs.borrow_mut().push(String::from("mark_resizing"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1728 markResizing wiring — the library handle
/// (host-injected — NO optional chain HERE, unlike the update
/// sibling) + the FOUR-leg order: the «sizing»/«true» attr pair,
/// the timer clear, the «transitionend» listener and the
/// SIZING_FALLBACK_MS 600 timer schedule (the VERBATIM constant;
/// the done/onEnd closures ride the Q1729/Q1730 ports — probe
/// P2 witness).
pub(in crate::host::equivalence) fn wire_spaces_section_mark_resizing(spec: &TraceSpec) -> Verdict {
    let library: u64 = serde_json::from_value(spec.call["library"].clone())
        .expect("the spaces_section_mark_resizing traces carry the library handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::mark_resizing(
        library,
        |handle, name, value| {
            legs.borrow_mut()
                .push(format!("set_attr:{handle}:{name}:{value}"));
        },
        || {
            legs.borrow_mut().push(String::from("clear_timer"));
        },
        |handle, event| {
            legs.borrow_mut()
                .push(format!("add_listener:{handle}:{event}"));
        },
        |ms| {
            legs.borrow_mut().push(format!("schedule_timer:{ms}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1729 done wiring — the sizing-finisher closure (the
/// GENERIC canon name — collision-free at B217 time): the timer
/// clear + the «sizing» attr removal + the «transitionend»
/// listener removal — 3 legs, no branches (probe P3 witness).
pub(in crate::host::equivalence) fn wire_spaces_section_done(spec: &TraceSpec) -> Verdict {
    let library: u64 = serde_json::from_value(spec.call["library"].clone())
        .expect("the spaces_section_done traces carry the library handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::done(
        library,
        || {
            legs.borrow_mut().push(String::from("clear_timer"));
        },
        |handle, name| {
            legs.borrow_mut()
                .push(format!("remove_attr:{handle}:{name}"));
        },
        |handle, event| {
            legs.borrow_mut()
                .push(format!("remove_listener:{handle}:{event}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1730 onEnd wiring — the transitionend filter closure
/// (the GENERIC canon name): the STRICT target reference equality,
/// the «width» property-name literal and the && short-circuit —
/// 0/1 legs (the target/property mismatches and the near-case
/// «Width» all SILENT — probe P4 witnesses).
pub(in crate::host::equivalence) fn wire_spaces_section_on_end(spec: &TraceSpec) -> Verdict {
    let event_target: u64 = serde_json::from_value(spec.call["event_target"].clone())
        .expect("the spaces_section_on_end traces carry the event target handle");
    let library: u64 = serde_json::from_value(spec.call["library"].clone())
        .expect("the spaces_section_on_end traces carry the library handle");
    let property_name: String = serde_json::from_value(spec.call["property_name"].clone())
        .expect("the spaces_section_on_end traces carry the property name");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::on_end(event_target, library, &property_name, || {
        legs.borrow_mut().push(String::from("done"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1737 fillGroups wiring — the while-shift DRAIN loop over
/// the pending pairs: the shift seam carries NO arguments — the
/// leg carries the drained pair (the observable payload of the
/// drain — the copy:inner handles), the Q1742 copyFolderIcon
/// delegation fires BEFORE the children loop, the «zen-tab-group-
/// start» class filter is VERBATIM port-side (the literal rides
/// the leg text) and the appendCopy delegation covers every
/// non-start child in order. The empty pending list → ZERO legs
/// (probe P4 witness).
pub(in crate::host::equivalence) fn wire_spaces_section_fill_groups(spec: &TraceSpec) -> Verdict {
    let pending: Vec<(u64, u64)> = serde_json::from_value(spec.call["pending"].clone())
        .expect("the spaces_section_fill_groups traces carry the pending pairs");
    let inner_children: std::collections::BTreeMap<String, Vec<u64>> =
        serde_json::from_value(spec.call["inner_children"].clone())
            .expect("the spaces_section_fill_groups traces carry the inner-children table");
    let class_answers: std::collections::BTreeMap<String, bool> =
        serde_json::from_value(spec.call["class_answers"].clone())
            .expect("the spaces_section_fill_groups traces carry the class-answers table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let pending = std::cell::RefCell::new(pending.into_iter());
    spaces::fill_groups(
        || {
            let pair = pending.borrow_mut().next();
            if let Some((copy, inner)) = &pair {
                legs.borrow_mut()
                    .push(format!("shift_pending:{copy}:{inner}"));
            }
            pair
        },
        |copy| {
            legs.borrow_mut().push(format!("copy_folder_icon:{copy}"));
        },
        |inner| {
            legs.borrow_mut().push(format!("inner_children:{inner}"));
            inner_children
                .get(&inner.to_string())
                .cloned()
                .expect("the spaces_section_fill_groups traces record every inner's children")
        },
        |child, class| {
            legs.borrow_mut()
                .push(format!("class_contains:{child}:{class}"));
            class_answers
                .get(&child.to_string())
                .copied()
                .expect("the spaces_section_fill_groups traces record every child's class answer")
        },
        |copy, child| {
            legs.borrow_mut()
                .push(format!("append_copy:{copy}:{child}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1738 rowPositions wiring — the «tab, .tab-group-label-
/// container» VERBATIM query + the id-chain `row.id ||
/// row.closest("[id]")?.id` (the || short-circuit — the closest
/// seam is NEVER called when the own id is present — probe P1
/// row-1 witness) + the truthiness guard (None = falsy) + the
/// rect + the position push. The answer tables are REQUIRED per
/// row (the fixture typo guard — the attribute reads always
/// answer in JS; None encodes the falsy answer). The result: the
/// [[id, left, top], ...] list with the json_f64 normalization.
pub(in crate::host::equivalence) fn wire_spaces_section_row_positions(spec: &TraceSpec) -> Verdict {
    let rows: Vec<u64> = serde_json::from_value(spec.call["rows"].clone())
        .expect("the spaces_section_row_positions traces carry the rows list");
    let row_ids: std::collections::BTreeMap<String, Option<u64>> =
        serde_json::from_value(spec.call["row_ids"].clone())
            .expect("the spaces_section_row_positions traces carry the row-ids table");
    let closest_ids: std::collections::BTreeMap<String, Option<u64>> =
        serde_json::from_value(spec.call["closest_ids"].clone())
            .expect("the spaces_section_row_positions traces carry the closest-ids table");
    let rects: std::collections::BTreeMap<String, (f64, f64)> =
        serde_json::from_value(spec.call["rects"].clone())
            .expect("the spaces_section_row_positions traces carry the rects table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = spaces::row_positions(
        |selector| {
            legs.borrow_mut().push(format!("query_rows:{selector}"));
            rows.clone()
        },
        |row| {
            legs.borrow_mut().push(format!("row_id:{row}"));
            row_ids
                .get(&row.to_string())
                .cloned()
                .expect("the spaces_section_row_positions traces record every row's id answer")
        },
        |row, selector| {
            legs.borrow_mut()
                .push(format!("closest_id:{row}:{selector}"));
            closest_ids
                .get(&row.to_string())
                .cloned()
                .expect("the spaces_section_row_positions traces record every row's closest answer")
        },
        |row| {
            legs.borrow_mut().push(format!("get_rect:{row}"));
            rects
                .get(&row.to_string())
                .copied()
                .expect("the spaces_section_row_positions traces record every row's rect")
        },
    );
    let observed = legs.borrow().clone();
    let positions: Vec<serde_json::Value> = result
        .iter()
        .map(|(id, left, top)| serde_json::json!([id, json_f64(*left), json_f64(*top)]))
        .collect();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(positions)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1739 animateRows wiring — the ambient gReduceMotion guard
/// (ZERO legs — probe P2 reduce witness) + the id-chain (the ||
/// short-circuit) + the before.get MISS domain (the unrecorded id
/// converges to None — the JS Map.get undefined semantics) + the
/// falsy-old guard BEFORE the rect (the rect is NEVER fetched
/// without an old — probe P2 miss witness) + the JS TRUTHINESS
/// dx/dy (0/-0/NaN all FALSY — the NaN domain stays
/// unrepresentable in the trace format — the json_f64
/// convention) + the elementAnimate with the VERBATIM 180 +
/// «ease-out» literals (they ride the leg text).
pub(in crate::host::equivalence) fn wire_spaces_section_animate_rows(spec: &TraceSpec) -> Verdict {
    let reduce_motion: bool = serde_json::from_value(spec.call["reduce_motion"].clone())
        .expect("the spaces_section_animate_rows traces carry the reduce-motion fact");
    let rows: Vec<u64> = serde_json::from_value(spec.call["rows"].clone())
        .expect("the spaces_section_animate_rows traces carry the rows list");
    let row_ids: std::collections::BTreeMap<String, Option<u64>> =
        serde_json::from_value(spec.call["row_ids"].clone())
            .expect("the spaces_section_animate_rows traces carry the row-ids table");
    let closest_ids: std::collections::BTreeMap<String, Option<u64>> =
        serde_json::from_value(spec.call["closest_ids"].clone())
            .expect("the spaces_section_animate_rows traces carry the closest-ids table");
    let before: std::collections::BTreeMap<String, Option<(f64, f64)>> =
        serde_json::from_value(spec.call["before"].clone())
            .expect("the spaces_section_animate_rows traces carry the before table");
    let rects: std::collections::BTreeMap<String, (f64, f64)> =
        serde_json::from_value(spec.call["rects"].clone())
            .expect("the spaces_section_animate_rows traces carry the rects table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::animate_rows(
        reduce_motion,
        |selector| {
            legs.borrow_mut().push(format!("query_rows:{selector}"));
            rows.clone()
        },
        |row| {
            legs.borrow_mut().push(format!("row_id:{row}"));
            row_ids
                .get(&row.to_string())
                .cloned()
                .expect("the spaces_section_animate_rows traces record every row's id answer")
        },
        |row, selector| {
            legs.borrow_mut()
                .push(format!("closest_id:{row}:{selector}"));
            closest_ids
                .get(&row.to_string())
                .cloned()
                .expect("the spaces_section_animate_rows traces record every row's closest answer")
        },
        |id| {
            legs.borrow_mut().push(format!("before_get:{id}"));
            before.get(&id.to_string()).cloned().flatten()
        },
        |row| {
            legs.borrow_mut().push(format!("get_rect:{row}"));
            rects
                .get(&row.to_string())
                .copied()
                .expect("the spaces_section_animate_rows traces record every row's rect")
        },
        |row, dx, dy, duration, easing| {
            legs.borrow_mut()
                .push(format!("animate:{row}:{dx}:{dy}:{duration}:{easing}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1742 copyFolderIcon wiring — the icon query + the
/// OPTIONAL realElements chain (the get RUNS unconditionally —
/// probe P3 no-real witness: the real_query leg is NEVER called
/// on a get miss) + the BOTH-icons guard (the real legs STILL ran
/// before the guard — probe P3 no-icon witness) + the children
/// spread + the deep clone per child (the order preserved) + the
/// replaceChildren (the empty-children corner — the «|»-joined
/// clone list rides an EMPTY tail). The clones table is REQUIRED
/// per child (the fixture typo guard — the cloneNode always
/// answers in JS).
pub(in crate::host::equivalence) fn wire_spaces_section_copy_folder_icon(
    spec: &TraceSpec,
) -> Verdict {
    let copy: u64 = serde_json::from_value(spec.call["copy"].clone())
        .expect("the spaces_section_copy_folder_icon traces carry the copy handle");
    let icon_answer: Option<u64> = serde_json::from_value(spec.call["icon_answer"].clone())
        .expect("the spaces_section_copy_folder_icon traces carry the icon answer");
    let real_answer: Option<u64> = serde_json::from_value(spec.call["real_answer"].clone())
        .expect("the spaces_section_copy_folder_icon traces carry the real answer");
    let real_icon_answer: Option<u64> =
        serde_json::from_value(spec.call["real_icon_answer"].clone())
            .expect("the spaces_section_copy_folder_icon traces carry the real-icon answer");
    let children_list: Vec<u64> = serde_json::from_value(spec.call["children_list"].clone())
        .expect("the spaces_section_copy_folder_icon traces carry the children list");
    let clones: std::collections::BTreeMap<String, u64> =
        serde_json::from_value(spec.call["clones"].clone())
            .expect("the spaces_section_copy_folder_icon traces carry the clones table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    spaces::copy_folder_icon(
        copy,
        |handle, selector| {
            legs.borrow_mut()
                .push(format!("query_icon:{handle}:{selector}"));
            icon_answer
        },
        |handle| {
            legs.borrow_mut()
                .push(format!("real_elements_get:{handle}"));
            real_answer
        },
        |handle, selector| {
            legs.borrow_mut()
                .push(format!("real_query_icon:{handle}:{selector}"));
            real_icon_answer
        },
        |handle| {
            legs.borrow_mut().push(format!("children:{handle}"));
            children_list
        },
        |child| {
            legs.borrow_mut().push(format!("clone_node:{child}"));
            clones
                .get(&child.to_string())
                .copied()
                .expect("the spaces_section_copy_folder_icon traces record every child's clone")
        },
        |handle, clone_list| {
            let text = clone_list
                .iter()
                .map(|clone| clone.to_string())
                .collect::<Vec<String>>()
                .join("|");
            legs.borrow_mut()
                .push(format!("replace_children:{handle}:{text}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The DOWNLOADS-LIFECYCLE slice (INTEGRATION-171) — slice 1 of
// --- the ZenLibraryDownloadsSection remainder: TEN of the ELEVEN
// --- unwired DONE ports of the family DONE-tier (the slice CLOSES
// --- the tier 43/43: 32 already wired + 10 new wires + ONE
// --- shared-port row RECORDED, NOT re-wired — the clamp precedent:
// --- Q1555 previewUrl (:295) is VERBATIM-IDENTICAL to the widget
// --- Q1497 #previewUrl — the physical port widget.rs:362 is
// --- ALREADY WIRED via the widget_preview_url key + 4 traces; the
// --- downloads row rides the RECORDED note, NOT a second wire).
// --- The ports (the module downloads_lifecycle.rs — NOT
// --- glob-re-exported, the FULL path reached; the Q1545/Q1553
// --- ports ride sections/downloads.rs): disconnectedCallback
// --- Q1530 + onDownloadAdded Q1539 + onDownloadRemoved Q1541 +
// --- updated Q1543 + onShown Q1544 + fileName Q1545 +
// --- matchesQuery Q1549 + computeVisible Q1553 + iconUrl Q1554 +
// --- isActionShown Q1570. The witness contract = the TEN
// --- port-phase bins (the compute_visible bin carries NO
// --- downloads infix). Q1545 fileName rides the SECTION-side
// --- carrier (DownloadNameRow); the widget-side twin
// --- (widget.rs:497 — host-extracted members) is a DIFFERENT
// --- port, already exercised via widget_file_name (the B169
// --- audit lesson note in the port doc). The leg conventions
// --- (the b102-b117 house style — colon-joined; EVERY seam call
// --- rides a leg): the lifecycle super-legs super_disconnected /
// --- super_updated:{carrier} / super_shown; the data/menu chains
// --- remove_view:{handle} / hide_popup:{handle} / remove_menu:
// --- {handle}; the UNCONDITIONAL nullify legs nullify_data /
// --- nullify_menu (the Q1698/Q1683 precedent — they fire EVEN
// --- when the handle is absent); the list ops push_download:
// --- {download} / splice_download:{index}:{download} (added) /
// --- splice_download:{index} (removed); the in-family schedule
// --- leg schedule_update (the Q1542 DONE port via seam); the
// --- refreshed-set write add_refreshed:{download} BEFORE the
// --- refresh leg refresh:{download} (UP3 — the membership
// --- SURVIVES a failed refresh); the console-error leg
// --- log_error:{msg} (the .catch arm — B309); the shown legs
// --- rebuild_refreshed / request_update; the PathUtils stand-in
// --- leg path_utils_filename:{path} (the b169 L({id}) precedent
// --- — the ambient global injected as the seam); the matches_
// --- query name leg file_name:{download}; the compute_visible
// --- bare seams active_types / when_cutoff (EXACTLY ONCE each
// --- even for the EMPTY list — CV13) + the per-row file_type:
// --- {handle} / end_time:{handle} legs IN REVERSE ITERATION
// --- ORDER + the CHAINED matches_query file_name:{handle} legs
// --- (the in-family Q1549 port rides as the seam — consumer-
// --- ports-take-seams); the is_blocked leg is_blocked:
// --- {download} (ONLY the unblock branch — IA5). The f64
// --- domain: the trace JSON carries NO NaN/Infinity — the
// --- undefined endTime maps onto null (the wire maps null ->
// --- NaN — the documented host mapping); the Infinity probes
// --- stay BIN-ONLY (the generator pins them). ---

/// The Q1530 disconnectedCallback wiring (ZenLibraryDownloads
/// Section.mjs:95-102): the super leg + the OPTIONAL data chain +
/// the UNCONDITIONAL nullify_data + the TWO INDEPENDENT optional
/// menu chains (the SAME handle rides both — DC4) + the
/// UNCONDITIONAL nullify_menu. The handles ride the trace facts
/// (None = the absent member — the optional chains SKIP, the
/// nullify legs fire ANYWAY — DC2/DC5).
pub(in crate::host::equivalence) fn wire_downloads_disconnected_callback(
    spec: &TraceSpec,
) -> Verdict {
    let data: Option<u64> = serde_json::from_value(spec.call["data"].clone())
        .expect("the downloads_disconnected_callback traces carry the data fact");
    let menu: Option<u64> = serde_json::from_value(spec.call["menu"].clone())
        .expect("the downloads_disconnected_callback traces carry the menu fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    downloads_lifecycle::disconnected_callback(
        || {
            legs.borrow_mut().push(String::from("super_disconnected"));
        },
        data,
        |handle| {
            legs.borrow_mut().push(format!("remove_view:{handle}"));
        },
        || {
            legs.borrow_mut().push(String::from("nullify_data"));
        },
        menu,
        |handle| {
            legs.borrow_mut().push(format!("hide_popup:{handle}"));
        },
        |handle| {
            legs.borrow_mut().push(format!("remove_menu:{handle}"));
        },
        || {
            legs.borrow_mut().push(String::from("nullify_menu"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1539 onDownloadAdded wiring (:156-164): the TRUTHINESS
/// gate (the falsy insertBefore — None OR the handle 0 — skips
/// the search — DA4); the sentinel (absent OR not-found — the
/// TWO cases CONVERGE) pushes; a FOUND index splices BEFORE it;
/// the in-family schedule leg ALWAYS fires AFTER the list op
/// (DA6). The download rides VERBATIM in both branches (DA5).
pub(in crate::host::equivalence) fn wire_downloads_on_download_added(spec: &TraceSpec) -> Verdict {
    let downloads_list: Vec<u64> = serde_json::from_value(spec.call["downloads"].clone())
        .expect("the downloads_on_download_added traces carry the downloads list");
    let download: u64 = serde_json::from_value(spec.call["download"].clone())
        .expect("the downloads_on_download_added traces carry the download fact");
    let insert_before: Option<u64> = serde_json::from_value(spec.call["insert_before"].clone())
        .expect("the downloads_on_download_added traces carry the insert_before fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    downloads_lifecycle::on_download_added(
        &downloads_list,
        download,
        insert_before,
        |handle| {
            legs.borrow_mut().push(format!("push_download:{handle}"));
        },
        |index, handle| {
            legs.borrow_mut()
                .push(format!("splice_download:{index}:{handle}"));
        },
        || {
            legs.borrow_mut().push(String::from("schedule_update"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1541 onDownloadRemoved wiring (:170-179): the GUARDED
/// splice (the not-found case splices NOTHING — DR2); the
/// STRICT-equality menuDownload match (the null NEVER matches a
/// handle — DR5) + the OPTIONAL hide chain (None menu = the
/// hide leg SKIPS); the schedule UNCONDITIONAL (DR6).
pub(in crate::host::equivalence) fn wire_downloads_on_download_removed(
    spec: &TraceSpec,
) -> Verdict {
    let downloads_list: Vec<u64> = serde_json::from_value(spec.call["downloads"].clone())
        .expect("the downloads_on_download_removed traces carry the downloads list");
    let download: u64 = serde_json::from_value(spec.call["download"].clone())
        .expect("the downloads_on_download_removed traces carry the download fact");
    let menu_download: Option<u64> = serde_json::from_value(spec.call["menu_download"].clone())
        .expect("the downloads_on_download_removed traces carry the menu_download fact");
    let menu: Option<u64> = serde_json::from_value(spec.call["menu"].clone())
        .expect("the downloads_on_download_removed traces carry the menu fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    downloads_lifecycle::on_download_removed(
        &downloads_list,
        download,
        |index| {
            legs.borrow_mut().push(format!("splice_download:{index}"));
        },
        menu_download,
        menu,
        |handle| {
            legs.borrow_mut().push(format!("hide_popup:{handle}"));
        },
        || {
            legs.borrow_mut().push(String::from("schedule_update"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1543 updated wiring (:187-197): the super leg FIRST (the
/// carrier rides VERBATIM — UP1) + the IN-ORDER sweep over the
/// visible downloads (UP2) — per download the double gate
/// (succeeded && !refreshed — the host-state predicates ride the
/// trace fact lists) -> the add_refreshed write leg BEFORE the
/// refresh (UP3 — the membership SURVIVES the failure — UP6) ->
/// the refresh Result seam (the .catch(console.error) arm feeds
/// the log_error leg — B309). The refresh_errors map keys are
/// the STRINGIFIED handles (the JSON object domain — the wire
/// looks up d.to_string()).
pub(in crate::host::equivalence) fn wire_downloads_updated(spec: &TraceSpec) -> Verdict {
    let changed_properties: u64 = serde_json::from_value(spec.call["changed_properties"].clone())
        .expect("the downloads_updated traces carry the changed_properties carrier");
    let visible: Vec<u64> = serde_json::from_value(spec.call["visible"].clone())
        .expect("the downloads_updated traces carry the visible list");
    let succeeded: Vec<u64> = serde_json::from_value(spec.call["succeeded"].clone())
        .expect("the downloads_updated traces carry the succeeded list");
    let refreshed: Vec<u64> = serde_json::from_value(spec.call["refreshed"].clone())
        .expect("the downloads_updated traces carry the refreshed list");
    let refresh_errors: std::collections::BTreeMap<String, String> =
        serde_json::from_value(spec.call["refresh_errors"].clone())
            .expect("the downloads_updated traces carry the refresh_errors map");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    downloads_lifecycle::updated(
        |carrier| {
            legs.borrow_mut().push(format!("super_updated:{carrier}"));
        },
        changed_properties,
        &visible,
        |download| succeeded.contains(&download),
        |download| refreshed.contains(&download),
        |download| {
            legs.borrow_mut().push(format!("add_refreshed:{download}"));
        },
        |download| {
            legs.borrow_mut().push(format!("refresh:{download}"));
            match refresh_errors.get(&download.to_string()) {
                Some(message) => Err(message.clone()),
                None => Ok(()),
            }
        },
        |message| {
            legs.borrow_mut().push(format!("log_error:{message}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1544 onShown wiring (:199-203): the THREE unconditional
/// legs in order — the super, the UNGUARDED WeakSet rebuild (a
/// FRESH set on EVERY show — OS2; the write seam — the identity
/// is host-side) and the request. The port carries NO operands
/// (the statelessness: the repeat show re-fires ALL — the trace
/// call is EMPTY).
pub(in crate::host::equivalence) fn wire_downloads_on_shown(spec: &TraceSpec) -> Verdict {
    let _ = spec;
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    downloads_lifecycle::on_shown(
        || {
            legs.borrow_mut().push(String::from("super_shown"));
        },
        || {
            legs.borrow_mut().push(String::from("rebuild_refreshed"));
        },
        || {
            legs.borrow_mut().push(String::from("request_update"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1545 fileName wiring (:207-211): the SECTION-side
/// carrier (DownloadNameRow — the target.path + source.url
/// members; the widget-side twin widget.rs:497 is a DIFFERENT
/// port, host-extracted, already exercised via widget_file_name
/// — the B169 audit lesson). The NON-EMPTY path takes the FFI
/// branch (the seam receives the path VERBATIM — no
/// normalization, no trimming, no case change — EXACTLY ONE
/// call; the ANSWER rides back — the marker form pins the
/// pass-through — NOT a computed basename); the EMPTY (falsy)
/// path falls through to source.url VERBATIM (the seam NOT
/// called — P3/FN2; " " is TRUTHY — FN4). The PathUtils stand-in
/// leg path_utils_filename:{path} (the b169 L({id}) precedent —
/// the ambient global injected as the seam).
pub(in crate::host::equivalence) fn wire_downloads_file_name(spec: &TraceSpec) -> Verdict {
    let path: String = serde_json::from_value(spec.call["path"].clone())
        .expect("the downloads_file_name traces carry the path operand");
    let url: String = serde_json::from_value(spec.call["url"].clone())
        .expect("the downloads_file_name traces carry the url operand");
    let answer: String = serde_json::from_value(spec.call["filename_answer"].clone())
        .expect("the downloads_file_name traces carry the filename_answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = downloads::file_name(
        |called| {
            legs.borrow_mut()
                .push(format!("path_utils_filename:{called}"));
            answer
        },
        downloads::DownloadNameRow {
            target: downloads::DownloadTargetPath { path },
            source: downloads::DownloadSourceState { url },
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1549 matchesQuery wiring (:238-244): the query
/// lowercases port-side; the TWO-LEG OR — the in-family fileName
/// leg via seam (the name leg ALWAYS fires — the param
/// extraction is eager — MQ1) OR the source.url leg (the
/// host-extracted param — the pure read); the OR SHORT-CIRCUITS
/// (the url leg SKIPS when the name leg hits); the EMPTY query
/// matches EVERYTHING (contains("") — MQ4); case-insensitive
/// BOTH sides (MQ5).
pub(in crate::host::equivalence) fn wire_downloads_matches_query(spec: &TraceSpec) -> Verdict {
    let download: u64 = serde_json::from_value(spec.call["download"].clone())
        .expect("the downloads_matches_query traces carry the download fact");
    let query: String = serde_json::from_value(spec.call["search_query"].clone())
        .expect("the downloads_matches_query traces carry the search_query operand");
    let answer: String = serde_json::from_value(spec.call["file_name_answer"].clone())
        .expect("the downloads_matches_query traces carry the file_name_answer fact");
    let source_url: String = serde_json::from_value(spec.call["source_url"].clone())
        .expect("the downloads_matches_query traces carry the source_url operand");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = downloads_lifecycle::matches_query(
        download,
        &query,
        |handle| {
            legs.borrow_mut().push(format!("file_name:{handle}"));
            answer
        },
        &source_url,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// One OPAQUE trace row of the compute_visible wiring (the B172
/// opaque precedent — the generic D instantiates as the recorded
/// u64 handle; the per-row members are harness-side extraction —
/// the DownloadFacts module-doc shape).
struct DownloadsCvRow {
    handle: u64,
    file_type: Option<String>,
    end_time: f64,
    file_name: String,
    source_url: String,
}

/// The Q1553 computeVisible wiring (:259-277): the BARE seams
/// (active_types + when_cutoff) run EXACTLY ONCE each EVEN for
/// the EMPTY list (CV13 — they precede the loop); the REVERSE
/// iteration (newest first — CV1); the types gate &&
/// SHORT-CIRCUIT (empty -> the file_type seam NEVER runs — CV2;
/// the None answer -> SKIP — CV4); the cutoff falsy form
/// (!= 0.0 && !is_nan — the -0.0 covers the falsy leg) -> the
/// end_time seam; the NaN endTime (the null in the JSON domain —
/// the documented undefined mapping) -> comparison false ->
/// SKIP; the query guard (empty -> the matches_query seam NEVER
/// runs — CV9); the CHAINED in-family Q1549 matches_query port
/// rides as the seam (consumer-ports-take-seams — its file_name
/// legs ride IN REVERSE order); the limit PUSH-THEN-CHECK
/// (limit 0 answers ONE item — the CV11 QUIRK; VERBATIM >=).
/// The Infinity cutoff/end probes stay BIN-ONLY (the JSON
/// domain cannot carry them — RECORDED).
pub(in crate::host::equivalence) fn wire_downloads_compute_visible(spec: &TraceSpec) -> Verdict {
    let limit: usize = serde_json::from_value(spec.call["limit"].clone())
        .expect("the downloads_compute_visible traces carry the limit operand");
    let query: String = serde_json::from_value(spec.call["search_query"].clone())
        .expect("the downloads_compute_visible traces carry the search_query operand");
    let types: Vec<String> = serde_json::from_value(spec.call["active_types"].clone())
        .expect("the downloads_compute_visible traces carry the active_types list");
    let cutoff: f64 = serde_json::from_value(spec.call["when_cutoff"].clone())
        .expect("the downloads_compute_visible traces carry the when_cutoff operand");
    let raw = spec.call["downloads"]
        .as_array()
        .expect("the downloads_compute_visible traces carry the downloads array");
    let rows: Vec<DownloadsCvRow> = raw
        .iter()
        .map(|row| DownloadsCvRow {
            handle: row["handle"]
                .as_u64()
                .expect("the downloads_compute_visible rows carry the handle"),
            file_type: row["file_type"].as_str().map(str::to_owned),
            end_time: row["end_time"].as_f64().unwrap_or(f64::NAN),
            file_name: row["file_name"]
                .as_str()
                .expect("the downloads_compute_visible rows carry the file_name")
                .to_owned(),
            source_url: row["source_url"]
                .as_str()
                .expect("the downloads_compute_visible rows carry the source_url")
                .to_owned(),
        })
        .collect();
    let handles: Vec<u64> = rows.iter().map(|row| row.handle).collect();
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = downloads::compute_visible(
        &handles,
        limit,
        &query,
        || {
            legs.borrow_mut().push(String::from("active_types"));
            types
        },
        || {
            legs.borrow_mut().push(String::from("when_cutoff"));
            cutoff
        },
        &|handle| {
            let row = rows
                .iter()
                .find(|candidate| candidate.handle == *handle)
                .expect("the downloads_compute_visible traces record every row");
            legs.borrow_mut().push(format!("file_type:{handle}"));
            row.file_type.clone()
        },
        &|handle| {
            legs.borrow_mut().push(format!("end_time:{handle}"));
            rows.iter()
                .find(|candidate| candidate.handle == *handle)
                .expect("the downloads_compute_visible traces record every row")
                .end_time
        },
        &|handle| {
            let row = rows
                .iter()
                .find(|candidate| candidate.handle == *handle)
                .expect("the downloads_compute_visible traces record every row");
            downloads_lifecycle::matches_query(
                *handle,
                &query,
                |inner_handle| {
                    legs.borrow_mut().push(format!("file_name:{inner_handle}"));
                    row.file_name.clone()
                },
                &row.source_url,
            )
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1554 iconUrl wiring (:281-288): PURE (no legs) — the
/// FALSY-path guard (empty AND null -> the VERBATIM unknown
/// literal; the succeeded flag does NOT influence the guard —
/// IC1/IC2); the present path builds the template
/// moz-icon://{path}?size=32 + the succeeded-conditional
/// &state=normal suffix (the path rides VERBATIM — IC5; "/" is
/// TRUTHY — IC6).
pub(in crate::host::equivalence) fn wire_downloads_icon_url(spec: &TraceSpec) -> Verdict {
    let target_path: String = serde_json::from_value(spec.call["target_path"].clone())
        .expect("the downloads_icon_url traces carry the target_path operand");
    let succeeded: bool = serde_json::from_value(spec.call["succeeded"].clone())
        .expect("the downloads_icon_url traces carry the succeeded fact");
    let result = downloads_lifecycle::icon_url(&target_path, succeeded);
    pure_verdict(spec, serde_json::json!(result))
}

/// The Q1570 isActionShown wiring (:488-499): the THREE
/// VERBATIM cases (CASE-SENSITIVE — "Pause" hits the DEFAULT) +
/// the DEFAULT true (the open/copy/show family AND the unknown
/// AND the empty alike — IA4); pause -> !stopped; resume -> the
/// canceled && hasPartialData CONJUNCTION (IA2); unblock -> the
/// lazy.isBlocked delegation (the handle VERBATIM — the leg
/// fires ONLY here — IA5; the answer rides the trace fact).
pub(in crate::host::equivalence) fn wire_downloads_is_action_shown(spec: &TraceSpec) -> Verdict {
    let action: String = serde_json::from_value(spec.call["action"].clone())
        .expect("the downloads_is_action_shown traces carry the action operand");
    let download: u64 = serde_json::from_value(spec.call["download"].clone())
        .expect("the downloads_is_action_shown traces carry the download fact");
    let stopped: bool = serde_json::from_value(spec.call["stopped"].clone())
        .expect("the downloads_is_action_shown traces carry the stopped fact");
    let canceled: bool = serde_json::from_value(spec.call["canceled"].clone())
        .expect("the downloads_is_action_shown traces carry the canceled fact");
    let has_partial_data: bool = serde_json::from_value(spec.call["has_partial_data"].clone())
        .expect("the downloads_is_action_shown traces carry the has_partial_data fact");
    let blocked_answer: bool = serde_json::from_value(spec.call["blocked_answer"].clone())
        .expect("the downloads_is_action_shown traces carry the blocked_answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = downloads_lifecycle::is_action_shown(
        &action,
        download,
        stopped,
        canceled,
        has_partial_data,
        |handle| {
            legs.borrow_mut().push(format!("is_blocked:{handle}"));
            blocked_answer
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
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

    #[test]
    fn engine_sections_route_form_remove_match_verdict() {
        // The Q1704 STRICT-match leg (probe R3 domain): the
        // draft id EQUALS the route id -> the guarded close leg
        // fires -> FOUR legs (remove/save/close/load — the
        // load leg ALWAYS last, EXACTLY ONCE).
        let raw = serde_json::json!({
            "scenario": "inline_sections_route_form_remove_match",
            "port": "space_routing_remove_route",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"route_id": "r-1", "draft_id": "r-1"},
            "expected": {"result": null, "legs": [
                "manager_remove_route:r-1",
                "save_routes",
                "close_form",
                "load_routes"
            ]}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_sections_route_form_draft_regex_trim_verdict() {
        // The Q1702 regex leg (probe V7): the pattern RIDES
        // TRIMMED into the construction (the leg string carries
        // the trimmed form) and the construction fires EXACTLY
        // ONCE (V5) — the host answer OK -> TRUE.
        let raw = serde_json::json!({
            "scenario": "inline_sections_route_form_draft_regex_trim",
            "port": "space_routing_draft_is_valid",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {
                "draft": {"id": null, "reference": "  [a-z]+  ",
                          "match_type": "regex",
                          "open_in": "most-recent-space"},
                "regex_ok": true
            },
            "expected": {"result": true, "legs": ["regex_construct:[a-z]+"]}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_sections_media_kind_for_not_drawn_verdict() {
        // The Q1627 image-leg split (probe KF3): the svg type is
        // in the verbatim NOT_DRAWN set -> canDrawThumbnail FALSE
        // -> «file» (the thumbnail-ineligible leg); the seam
        // fired ONCE with the EXTENSION argument (the cache
        // absorbs the re-lookup).
        let raw = serde_json::json!({
            "scenario": "inline_sections_media_kind_for_not_drawn",
            "port": "media_kind_for",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"file_name": "logo.svg", "mime": "image/svg+xml"},
            "expected": {"result": "file", "legs": ["mime_lookup:svg"]}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_sections_media_shown_inert_folder_verdict() {
        // The Q1651 folder-leg QUIRK (probe SH4): the active
        // filter names a NON-scanned folder -> the folders list
        // stays EMPTY -> the `!folders.length` leg passes EVERY
        // item (the filter is inert, not restrictive).
        let raw = serde_json::json!({
            "scenario": "inline_sections_media_shown_inert_folder",
            "port": "media_shown",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {
                "scanned": ["/a"],
                "items": [
                    {"name": "x.png", "folder": "/a"},
                    {"name": "y.png", "folder": "/b"}
                ],
                "search_query": "",
                "active_filters": ["folder:/c"]
            },
            "expected": {"result": [
                {"name": "x.png", "folder": "/a"},
                {"name": "y.png", "folder": "/b"}
            ]}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_sections_downloads_render_progress_ring_negative_half_verdict() {
        // The DASH QUIRK divergence pin (probe RP3/RP4 — the RUST
        // side): JS Math.round(-0.5) = -0 → String «0»; the Rust
        // .round() breaks away-from-zero → -1 → the style reads
        // «stroke-dasharray: -1 100». The test pins the RUST value
        // (the host divergence is recorded, NOT fixed); progress is
        // non-negative in practice.
        let raw = serde_json::json!({
            "scenario": "inline_sections_downloads_render_progress_ring_negative_half",
            "port": "downloads_render_progress_ring",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"has_progress": true, "progress": -0.5},
            "expected": {"result": {
                "Element": {
                    "tag": "svg",
                    "attrs": [["class", "zen-library-row-progress"],
                              ["viewBox", "0 0 32 32"]],
                    "children": [
                        {"Element": {"tag": "circle",
                            "attrs": [["class", "zen-library-row-progress-track"],
                                      ["cx", "16"], ["cy", "16"], ["r", "14"]],
                            "children": []}},
                        {"Element": {"tag": "circle",
                            "attrs": [["class", "zen-library-row-progress-arc"],
                                      ["cx", "16"], ["cy", "16"], ["r", "14"],
                                      ["pathLength", "100"],
                                      ["style", "stroke-dasharray: -1 100"]],
                            "children": []}}
                    ]
                }
            }}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_sections_history_render_visits_preepoch_key_verdict() {
        // The visit_key template-literal stringification with a
        // NEGATIVE epoch-ms (the pre-epoch date — the carrier is
        // signed): «g1--500» — the DOUBLE DASH rides verbatim
        // (format!("{}-{}", guid, date_ms)).
        let raw = serde_json::json!({
            "scenario": "inline_sections_history_render_visits_preepoch_key",
            "port": "history_render_visits",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {
                "visits": [{"guid": "g1", "date_ms": -500_i64}],
                "renders": {"g1": "Pre-epoch visit"}
            },
            "expected": {"result": [["g1--500", "Pre-epoch visit"]],
                         "legs": ["render_visit:g1"]}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }
}
