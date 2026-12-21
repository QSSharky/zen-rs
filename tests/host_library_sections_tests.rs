// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Integration-phase LAYER 2 tests — adapter family 4: the
// LIBRARY/SECTIONS seams (src/host/library_sections.rs). The
// adapters SERVE recorded oracle facts (and the dispatch observable)
// as the closures the five section files' ports take; these tests
// witness the wiring END-TO-END: adapter facts -> DONE port ->
// recorded/expected observable. Witness pins: the B189/B190 probe
// pins are recorded in the port doc-comments (the mission canon —
// probes leave their numbers behind): Q1513/Q1685 P1 (ONE dispatch,
// no return), Q1633 P3, Q1534 total-reset + D1, Q1535 L1 body-twin,
// Q1538 P1 (BOTH total flips) + Q1537 AS-contrast, Q1540 D2, Q1542
// P2 (guard: in_batch true -> ZERO), Q1602 P3 delegation, Q1605 P4
// (limit -> PAGE_SIZE from ANY limit, exhausted idempotent, fetch
// ONCE), Q1549 MQ4 (empty query matches EVERYTHING), the format_day
// F-legs (upper-first-char; "" -> ""), tabs_by_day b380 P1-P10
// (insertion order, same-day append).

use rewritten_rust::host::library_sections::{
    file_type_seam, DateFacts, DownloadFacts, DownloadRowFacts, SectionAction, SectionRecorder,
};
use rewritten_rust::zen::library::sections::boosts;
use rewritten_rust::zen::library::sections::downloads::{
    self as downloads_sec, DownloadRow, DownloadsBatchEndState, DownloadsBatchState,
    DownloadsLimitState, LazyDownloadsFileType,
};
use rewritten_rust::zen::library::sections::downloads_lifecycle::matches_query;
use rewritten_rust::zen::library::sections::history;
use rewritten_rust::zen::library::sections::media;
use rewritten_rust::zen::library::sections::search::{MS_PER_DAY, PAGE_SIZE};
use rewritten_rust::zen::library::sections::space_routing;

// --- A. SECTION RECORDER — the lifecycle dispatch seams ------------------

#[test]
fn boosts_on_search_changed_one_dispatch() {
    // Q1513 P1 (boosts.rs:80): `this.requestUpdate();` — ONE
    // render-schedule dispatch per search change, NO return value.
    let rec = SectionRecorder::new();
    boosts::on_search_changed(&rec.request_update_seam());
    assert_eq!(rec.actions(), vec![SectionAction::RequestUpdate]);
}

#[test]
fn space_routing_on_search_changed_twin_one_dispatch() {
    // Q1685 P1 (space_routing.rs:89): the IDENTICAL-SHAPE twin of
    // the boosts handler (probe P1 twin distinctness — its own
    // binary, one dispatch each).
    let rec = SectionRecorder::new();
    space_routing::on_search_changed(&rec.request_update_seam());
    assert_eq!(rec.actions(), vec![SectionAction::RequestUpdate]);
}

#[test]
fn media_on_filters_changed_one_dispatch() {
    // Q1633 P3 (media.rs:122): `this.requestUpdate();` — ONE
    // dispatch per filters change (the SHAPE-TWIN of the boosts
    // search-changed handler — dispatch-only).
    let rec = SectionRecorder::new();
    media::on_filters_changed(&rec.request_update_seam());
    assert_eq!(rec.actions(), vec![SectionAction::RequestUpdate]);
}

#[test]
fn downloads_on_search_changed_total_reset_plus_dispatch() {
    // Q1534 (downloads.rs:330): TOTAL reset to PAGE_SIZE (probe
    // pins) + ONE dispatch; D1 — the incoming slot UNTOUCHED (Copy).
    let rec = SectionRecorder::new();
    let incoming = DownloadsLimitState { limit: 42 };
    let out = downloads_sec::on_search_changed(incoming, &rec.request_update_seam());
    assert_eq!(out.limit, PAGE_SIZE, "TOTAL reset from ANY limit");
    assert_eq!(incoming.limit, 42, "D1 — incoming untouched");
    assert_eq!(rec.actions(), vec![SectionAction::RequestUpdate]);
}

#[test]
fn downloads_on_filters_changed_body_twin() {
    // Q1535 (downloads.rs:365): the EXACT BODY-TWIN of the
    // search-changed handler (probe L1-twin) — same carrier, same
    // total reset, ONE dispatch.
    let rec = SectionRecorder::new();
    let incoming = DownloadsLimitState { limit: 7 };
    let out = downloads_sec::on_filters_changed(incoming, &rec.request_update_seam());
    assert_eq!(out.limit, PAGE_SIZE);
    assert_eq!(incoming.limit, 7, "D1 — incoming untouched");
    assert_eq!(rec.actions(), vec![SectionAction::RequestUpdate]);
}

#[test]
fn downloads_on_download_batch_ended_both_flips_plus_dispatch() {
    // Q1538 P1 (downloads.rs:407): BOTH TOTAL flips (in_batch
    // true->false AND false->false; loaded false->true AND
    // true->true) THEN ONE dispatch; D1 — incoming untouched.
    let rec = SectionRecorder::new();
    let incoming = DownloadsBatchEndState {
        in_batch: true,
        loaded: false,
    };
    let out = downloads_sec::on_download_batch_ended(incoming, &rec.request_update_seam());
    assert!(!out.in_batch && out.loaded, "both TOTAL flips");
    assert!(
        incoming.in_batch && !incoming.loaded,
        "D1 — incoming untouched"
    );
    assert_eq!(rec.actions(), vec![SectionAction::RequestUpdate]);
    let out2 = downloads_sec::on_download_batch_ended(
        DownloadsBatchEndState {
            in_batch: false,
            loaded: true,
        },
        &rec.request_update_seam(),
    );
    assert!(
        !out2.in_batch && out2.loaded,
        "idempotent false->false / true->true"
    );
    assert_eq!(rec.actions().len(), 2, "dispatch fires EVERY call");
}

#[test]
fn schedule_update_guard_suppresses_in_batch() {
    // Q1542 P2 (downloads.rs:440): `if (!this.#inBatch) {
    // this.requestUpdate(); }` — the guard SUPPRESSES the dispatch
    // while a batch is in flight: in_batch true -> ZERO dispatches;
    // false -> ONE. NO return value (the B177 D2 precedent).
    let rec = SectionRecorder::new();
    downloads_sec::schedule_update(
        DownloadsBatchState { in_batch: true },
        &rec.request_update_seam(),
    );
    assert!(rec.actions().is_empty(), "in_batch true -> ZERO dispatches");
    downloads_sec::schedule_update(
        DownloadsBatchState { in_batch: false },
        &rec.request_update_seam(),
    );
    assert_eq!(
        rec.actions(),
        vec![SectionAction::RequestUpdate],
        "false -> ONE"
    );
}

#[test]
fn on_download_changed_chain_witness() {
    // Q1540 D2 (downloads.rs:251) + Q1542 composition: the
    // on_download_changed seam takes the schedule_update THUNK —
    // the host composes schedule_update(state, request_update_seam())
    // (the family-A chain pattern; the thunk is ZERO-ARG — the
    // E0593 |_| vs || lesson).
    let rec = SectionRecorder::new();
    let batch = DownloadsBatchState { in_batch: false };
    downloads_sec::on_download_changed(&|| {
        downloads_sec::schedule_update(batch, &rec.request_update_seam());
    });
    assert_eq!(
        rec.actions(),
        vec![SectionAction::RequestUpdate],
        "not in batch -> the chain reaches the recorder"
    );
    rec.clear();
    let batch2 = DownloadsBatchState { in_batch: true };
    downloads_sec::on_download_changed(&|| {
        downloads_sec::schedule_update(batch2, &rec.request_update_seam());
    });
    assert!(rec.actions().is_empty(), "in batch -> the guard suppresses");
}

#[test]
fn history_on_search_changed_delegation_witness() {
    // Q1602 P3 (history.rs:180) + Q1605 composition: the
    // on_search_changed seam takes the reset_and_fetch THUNK —
    // ONE delegation dispatch; the thunk DISCARDS the returned
    // state (the JS call sites evaluate for effect only — the
    // host keeps the canonical state, RECORDED in family-A doc).
    let rec = SectionRecorder::new();
    let state = history::HistoryResetState {
        limit: 42,
        exhausted: true,
    };
    history::on_search_changed(&|| {
        let _ = history::reset_and_fetch(state, &rec.fetch_seam());
    });
    assert_eq!(
        rec.actions(),
        vec![SectionAction::Fetch],
        "one fetch dispatch"
    );
}

#[test]
fn reset_and_fetch_total_reset_idempotent_fetch_once() {
    // Q1605 P4 (history.rs:218): limit TOTAL reset to PAGE_SIZE
    // from ANY limit; exhausted TOTAL reset (true->false AND
    // false->false — idempotent); ONE fetch dispatch per call;
    // D1 — the incoming slot UNTOUCHED.
    let rec = SectionRecorder::new();
    let incoming = history::HistoryResetState {
        limit: 42,
        exhausted: true,
    };
    let out = history::reset_and_fetch(incoming, &rec.fetch_seam());
    assert_eq!(out.limit, PAGE_SIZE, "TOTAL reset from ANY limit");
    assert!(!out.exhausted, "true -> false");
    assert_eq!(incoming.limit, 42, "D1 — incoming untouched");
    assert_eq!(rec.actions(), vec![SectionAction::Fetch]);
    let out2 = history::reset_and_fetch(
        history::HistoryResetState {
            limit: 7,
            exhausted: false,
        },
        &rec.fetch_seam(),
    );
    assert!(!out2.exhausted, "false -> false idempotent");
    assert_eq!(rec.actions().len(), 2, "fetch fires EVERY call");
}

// --- B. DATE FACTS -------------------------------------------------------

const NOW_MS: i64 = 1_000_000_000_000;
const DAY_START_MS: i64 = NOW_MS; // the recorded start_of_day(NOW_MS)

fn date_facts_3days() -> DateFacts {
    let mut facts = DateFacts::new();
    facts.record_start_of_day(NOW_MS, DAY_START_MS);
    facts
}

#[test]
fn date_facts_unknown_legs_recorded_defaults() {
    // The FACT-RESOLVER defaults: unknown start_of_day -> 0;
    // unknown l10n formats -> "" (RECORDED — a miss is a trace gap).
    let facts = DateFacts::new();
    assert_eq!(facts.start_of_day_seam()(NOW_MS), 0);
    assert_eq!(facts.relative_day_format_seam()(-3.0, "day"), "");
    assert_eq!(facts.date_format_seam()(NOW_MS), "");
}

#[test]
fn format_day_relative_path_upper_first() {
    // format_day (history.rs:482): days_ago = 3 <= 6 -> the
    // relativeDayFormat leg with the NEGATED count and the VERBATIM
    // "day" unit (RELATIVE_DAY_UNIT :444); the upper-first-char leg
    // (the F-pins — to_uppercase on the first char).
    let mut facts = date_facts_3days();
    let day = DAY_START_MS - 3 * MS_PER_DAY as i64;
    facts.record_relative_day_format(-3.0, "day", "three days ago");
    let out = history::format_day(
        day,
        NOW_MS,
        &facts.start_of_day_seam(),
        &facts.relative_day_format_seam(),
        &facts.date_format_seam(),
    );
    assert_eq!(out, "Three days ago");
}

#[test]
fn format_day_absolute_path_upper_first() {
    // days_ago = 10 > 6 -> the dateFormat leg (the ms input
    // VERBATIM); the upper-first-char leg.
    let mut facts = date_facts_3days();
    let day = DAY_START_MS - 10 * MS_PER_DAY as i64;
    facts.record_date_format(day, "january 5");
    let out = history::format_day(
        day,
        NOW_MS,
        &facts.start_of_day_seam(),
        &facts.relative_day_format_seam(),
        &facts.date_format_seam(),
    );
    assert_eq!(out, "January 5");
}

#[test]
fn format_day_empty_formatted_empty() {
    // The "" leg: the unrecorded relative format -> "" -> the
    // charAt(0) None path -> "" (the port's empty-formatted pin).
    let facts = date_facts_3days(); // start_of_day recorded; the l10n NOT
    let day = DAY_START_MS - 3 * MS_PER_DAY as i64;
    let out = history::format_day(
        day,
        NOW_MS,
        &facts.start_of_day_seam(),
        &facts.relative_day_format_seam(),
        &facts.date_format_seam(),
    );
    assert_eq!(out, "");
}

#[test]
fn tabs_by_day_insertion_order_grouping() {
    // tabs_by_day (history.rs:557 — b380 P1-P10): the ONE
    // start_of_day seam per tab; an EXISTING day key APPENDS; the
    // entries in INSERTION order (first-encounter key order);
    // empty -> empty.
    let mut facts = DateFacts::new();
    facts.record_start_of_day(111, 1000);
    facts.record_start_of_day(222, 2000);
    facts.record_start_of_day(333, 1000); // the SAME day as 111
    let tabs = vec![(1u64, 111i64), (2, 222), (3, 333)];
    let out = history::tabs_by_day(&tabs, &facts.start_of_day_seam());
    assert_eq!(out, vec![(1000, vec![1u64, 3]), (2000, vec![2u64])]);
    assert!(history::tabs_by_day(&[], &facts.start_of_day_seam()).is_empty());
}

// --- C. DOWNLOAD FACTS ---------------------------------------------------

fn row_facts(name: &str, end: f64, url: &str) -> DownloadRowFacts {
    DownloadRowFacts {
        file_name: name.to_string(),
        end_time: end,
        source_url: url.to_string(),
    }
}

fn sample_facts() -> DownloadFacts {
    let mut facts = DownloadFacts::new();
    facts.record_download(
        7,
        row_facts("Report.pdf", 5.0, "https://example.com/report"),
    );
    facts
}

#[test]
fn download_facts_file_name_seam_known_unknown() {
    // The Q1549 file_name leg seam (FnOnce(u64) -> String shape):
    // known -> the recorded name; unknown -> "" (RECORDED — the
    // empty name leg; MQ4: the empty query matches EVERYTHING).
    let facts = sample_facts();
    assert_eq!(facts.file_name_seam()(7), "Report.pdf");
    assert_eq!(facts.file_name_seam()(8), "", "unknown -> '' (trace gap)");
}

#[test]
fn download_facts_end_time_known_miss_nan() {
    // The DOCUMENTED host mapping (downloads.rs:565-568): the
    // undefined endTime -> NaN -> the `!(end >= cutoff)` comparison
    // false -> SKIP leg.
    let facts = sample_facts();
    assert_eq!(facts.end_time_of(7), 5.0);
    assert!(facts.end_time_of(8).is_nan(), "miss -> NaN");
}

#[test]
fn download_facts_source_url_known_miss() {
    let facts = sample_facts();
    assert_eq!(facts.source_url_of(7), Some("https://example.com/report"));
    assert_eq!(facts.source_url_of(8), None, "miss -> None (trace gap)");
}

fn witness_file_name_zip(_: &DownloadRow) -> String {
    "archive.zip".to_string()
}

fn witness_file_name_txt(_: &DownloadRow) -> String {
    "readme.txt".to_string()
}

fn witness_file_group(name: &str) -> Option<String> {
    if name.ends_with(".zip") {
        Some("archive".to_string())
    } else {
        None
    }
}

#[test]
fn file_type_seam_witness_deps_both_legs() {
    // The Q1550 file_type port wiring (downloads.rs:140): the DONE
    // port over the host fn-pointer deps carrier (#fileName Q1482 +
    // fileGroupOf Q1387 delegates). The Some leg + the None leg
    // (the includes(undefined) = false domain — CV4).
    let deps = LazyDownloadsFileType {
        file_name: witness_file_name_zip,
        file_group_of: witness_file_group,
    };
    let seam = file_type_seam(deps);
    assert_eq!(seam(&DownloadRow), Some("archive".to_string()));
    let deps_txt = LazyDownloadsFileType {
        file_name: witness_file_name_txt,
        file_group_of: witness_file_group,
    };
    let seam_txt = file_type_seam(deps_txt);
    assert_eq!(seam_txt(&DownloadRow), None, "the None leg (CV4)");
}

#[test]
fn matches_query_wiring_with_file_name_seam() {
    // The Q1549 matches_query port (downloads_lifecycle.rs:271)
    // wired over the adapter file_name seam + the recorded url leg:
    // the name leg HITS (case-insensitive both sides — MQ5); the
    // miss row falls through the OR (the url leg misses too).
    let facts = sample_facts();
    #[derive(Clone)]
    struct Row {
        id: u64,
        url: String,
    }
    let rows = [
        Row {
            id: 7,
            url: "https://example.com/report".to_string(),
        },
        Row {
            id: 8,
            url: "https://example.com/other".to_string(),
        },
    ];
    let hit = matches_query(rows[0].id, "REPORT", facts.file_name_seam(), &rows[0].url);
    assert!(hit, "the name leg hits (MQ5 — case-insensitive)");
    let miss = matches_query(rows[1].id, "report", facts.file_name_seam(), &rows[1].url);
    assert!(!miss, "both legs miss -> false");
}
