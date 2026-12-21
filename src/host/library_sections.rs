// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Adapter family 4 — LIBRARY/SECTIONS seams (the five section files
//! of the layer-1 catalog closure classes, INTEGRATION.md §2:
//! boosts, downloads, history, media, space_routing — the 17 `&dyn
//! Fn` sites).
//!
//! Same FACT-RESOLVER pattern as family 3 (`spaces`): the adapters
//! SERVE recorded oracle facts (and the dispatch observable) as the
//! closures the ports take as seams; an unknown fact yields the
//! RECORDED default (0 / "" / NaN / None) — a miss is a trace gap the
//! layer-4 oracle comparison catches. The adapters NEVER guess.
//!
//! Seam classes:
//! A. `SectionRecorder` — the dispatch observables: the
//!    `request_update` seam (the MozLitElement-base render-schedule
//!    dispatch — SEVEN call sites: boosts.rs:80 Q1513,
//!    space_routing.rs:89 Q1685, media.rs:122 Q1633,
//!    downloads.rs:332 Q1534 / :366 Q1535 / :410 Q1538 / :440 Q1542)
//!    and the `fetch` seam (history.rs:218 Q1605 — the `#fetch`
//!    member Q1610). The recorded SEQUENCE + count IS the observable
//!    (the B177 D2 / B189 ONE-dispatch pins). CHAIN composition is
//!    witness-side (tests/harness): Q1540 `on_download_changed` takes
//!    the `schedule_update` thunk — the host composes
//!    `schedule_update(state, recorder.request_update_seam())`;
//!    Q1602 `on_search_changed` takes the `reset_and_fetch` thunk —
//!    composed with `reset_and_fetch(state, recorder.fetch_seam())`
//!    (the thunk DISCARDS the returned state — the JS call sites
//!    evaluate the members for effect only; the host keeps the
//!    canonical state, RECORDED).
//! B. `DateFacts` — the date-seam resolvers: `start_of_day`
//!    (the placesQuery.getStartOfDayTimestamp FFI — format_day
//!    history.rs:485 + tabs_by_day :557), `relative_day_format` +
//!    `date_format` (the l10n lazy.format legs — format_day :486-487,
//!    the RELATIVE_DAY_UNIT "day" domain). Unknown inputs: 0 / ""
//!    (RECORDED).
//! C. `DownloadFacts` + `file_type_seam` — the downloads data seams:
//!    the `file_name` leg for the Q1549 `matches_query` port
//!    (downloads_lifecycle.rs:271 — the FnOnce(u64) -> String seam
//!    shape); the Q1550 `file_type` port wiring over the host
//!    fn-pointer deps carrier (downloads.rs:140 — `DownloadRow` is
//!    the EMPTY placeholder unit, the members ride the host); the
//!    per-row `end_time` / `source_url` fact accessors (the
//!    documented host mappings: undefined endTime -> NaN -> the
//!    comparison false -> SKIP leg; a missing url -> None — the
//!    trace gap). The &D-shaped `end_time` / `matches_query`
//!    closures over the OPAQUE trace rows are harness-side member
//!    extraction (RECORDED — compute_visible downloads.rs:591 never
//!    inspects the element; the B350 generic pass-through).

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::BTreeMap;

use crate::zen::library::sections::downloads::{file_type, DownloadRow, LazyDownloadsFileType};

/// The total-order f64 wrapper (the BTreeMap key domain — f64 is
/// NOT Ord; `total_cmp` orders NaN/-0.0 deterministically — the fact
/// tables are exact-input maps, the RECORDED key domain).
#[derive(Debug, Clone)]
struct TotalF64(f64);

impl PartialEq for TotalF64 {
    fn eq(&self, other: &Self) -> bool {
        self.0.total_cmp(&other.0) == Ordering::Equal
    }
}

impl Eq for TotalF64 {}

impl PartialOrd for TotalF64 {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for TotalF64 {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

// --- A. SECTION RECORDER ------------------------------------------------

/// One recorded section dispatch (the sequence + count ARE the
/// observable — the layer-4 equivalence report compares them against
/// the oracle trace: the B177 D2 / B189 ONE-dispatch pins).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SectionAction {
    /// The `requestUpdate()` render-schedule dispatch (the
    /// MozLitElement-base member — the seven lifecycle call sites).
    RequestUpdate,
    /// The `#fetch()` dispatch (history Q1605 — the `#fetch` member
    /// Q1610, its own unit).
    Fetch,
}

/// The dispatch recorder: every section seam closure pushes its
/// action into the ordered log. RefCell interior mutability — every
/// seam closure stays `Fn` (the seam types) while recording (the B415
/// clock-handle pattern; the family-3 ActionRecorder precedent).
#[derive(Debug, Default)]
pub struct SectionRecorder {
    actions: RefCell<Vec<SectionAction>>,
}

impl SectionRecorder {
    /// An empty recorder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The recorded sequence (a snapshot clone).
    #[must_use]
    pub fn actions(&self) -> Vec<SectionAction> {
        self.actions.borrow().clone()
    }

    /// Clear the log (the next run starts empty).
    pub fn clear(&self) {
        self.actions.borrow_mut().clear();
    }

    fn push(&self, action: SectionAction) {
        self.actions.borrow_mut().push(action);
    }

    /// The `request_update` seam closure (the MozLitElement base —
    /// the seven lifecycle call sites take `&dyn Fn()`).
    #[must_use = "the seam closure"]
    pub fn request_update_seam(&self) -> impl Fn() + '_ {
        || self.push(SectionAction::RequestUpdate)
    }

    /// The `fetch` seam closure (history Q1605 — the `#fetch` member
    /// Q1610 injection point).
    #[must_use = "the seam closure"]
    pub fn fetch_seam(&self) -> impl Fn() + '_ {
        || self.push(SectionAction::Fetch)
    }
}

// --- B. DATE FACTS ------------------------------------------------------

/// The recorded date-seam facts: the `start_of_day` FFI answers
/// (ms -> day-start ms), the l10n `relativeDayFormat.format` answers
/// (the (count, unit) -> string pairs — the "day" unit domain) and
/// the l10n `dateFormat.format` answers (ms -> string).
#[derive(Debug, Clone, Default)]
pub struct DateFacts {
    start_of_day: BTreeMap<i64, i64>,
    relative_day_format: BTreeMap<(TotalF64, String), String>,
    date_format: BTreeMap<i64, String>,
}

impl DateFacts {
    /// An empty fact table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record the oracle `getStartOfDayTimestamp` answer for one ms
    /// input (the re-record REPLACES — the oracle answer per input
    /// is unique).
    pub fn record_start_of_day(&mut self, ms: i64, day_start_ms: i64) {
        self.start_of_day.insert(ms, day_start_ms);
    }

    /// Record the oracle `relativeDayFormat.format` answer for one
    /// (count, unit) pair (the port passes `-days_ago` and the
    /// VERBATIM "day" unit — the RELATIVE_DAY_UNIT domain,
    /// history.rs:444).
    pub fn record_relative_day_format(&mut self, count: f64, unit: &str, formatted: &str) {
        self.relative_day_format
            .insert((TotalF64(count), unit.to_string()), formatted.to_string());
    }

    /// Record the oracle `dateFormat.format` answer for one ms input.
    pub fn record_date_format(&mut self, ms: i64, formatted: &str) {
        self.date_format.insert(ms, formatted.to_string());
    }

    /// The `start_of_day` seam closure (format_day :485 +
    /// tabs_by_day :557). An UNKNOWN ms yields 0 — RECORDED
    /// simplification (the JS FFI would compute; the trace defines
    /// the domain, a miss is a trace gap).
    #[must_use = "the seam closure"]
    pub fn start_of_day_seam(&self) -> impl Fn(i64) -> i64 + '_ {
        |ms| self.start_of_day.get(&ms).copied().unwrap_or(0)
    }

    /// The `relative_day_format` seam closure (format_day :486). An
    /// UNKNOWN (count, unit) pair yields "" — RECORDED (the port's
    /// upper-first-char leg maps "" -> "" — the empty-formatted
    /// path, F-pin).
    #[must_use = "the seam closure"]
    pub fn relative_day_format_seam(&self) -> impl Fn(f64, &str) -> String + '_ {
        |count, unit| {
            self.relative_day_format
                .get(&(TotalF64(count), unit.to_string()))
                .cloned()
                .unwrap_or_default()
        }
    }

    /// The `date_format` seam closure (format_day :487). An UNKNOWN
    /// ms yields "" — RECORDED (same leg as above).
    #[must_use = "the seam closure"]
    pub fn date_format_seam(&self) -> impl Fn(i64) -> String + '_ {
        |ms| self.date_format.get(&ms).cloned().unwrap_or_default()
    }
}

// --- C. DOWNLOAD FACTS --------------------------------------------------

/// One recorded download-row fact set (the per-row members the
/// compute_visible legs read — the host-side member-extraction
/// domain, downloads.rs:545-552).
#[derive(Debug, Clone, PartialEq)]
pub struct DownloadRowFacts {
    /// The `#fileName(download)` member answer (the Q1545/Q1482
    /// leg of `matches_query`).
    pub file_name: String,
    /// The `download.endTime` member (the host maps the undefined
    /// endTime -> NaN — the documented SKIP leg).
    pub end_time: f64,
    /// The `download.source.url` member (the second `matches_query`
    /// leg).
    pub source_url: String,
}

/// The recorded per-download facts (uuid-identity keyed) + the Q1550
/// `file_type` port wiring. The compute_visible &D-shaped seams over
/// the OPAQUE trace rows are harness-side member extraction
/// (RECORDED — the module doc); these accessors serve the port-shaped
/// legs and the documented host mappings.
#[derive(Debug, Clone, Default)]
pub struct DownloadFacts {
    rows: BTreeMap<u64, DownloadRowFacts>,
}

impl DownloadFacts {
    /// An empty fact table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record one download row (the identity keys the lookup).
    pub fn record_download(&mut self, identity: u64, facts: DownloadRowFacts) {
        self.rows.insert(identity, facts);
    }

    /// The `file_name` leg seam for the Q1549 `matches_query` port
    /// (downloads_lifecycle.rs:271 — the `impl FnOnce(u64) -> String`
    /// parameter shape). An UNKNOWN identity yields "" — RECORDED
    /// simplification (the empty name leg: `contains` on "" matches
    /// only the empty query — the MQ4 domain; a miss is a trace gap).
    #[must_use = "the seam closure"]
    pub fn file_name_seam(&self) -> impl Fn(u64) -> String + '_ {
        |id| {
            self.rows
                .get(&id)
                .map(|f| f.file_name.clone())
                .unwrap_or_default()
        }
    }

    /// The `endTime` fact accessor (the host member-extraction
    /// domain). An UNKNOWN identity yields NaN — the DOCUMENTED host
    /// mapping (downloads.rs:565-568: the undefined endTime -> NaN
    /// -> the `!(end >= cutoff)` comparison false -> SKIP leg).
    #[must_use]
    pub fn end_time_of(&self, identity: u64) -> f64 {
        self.rows.get(&identity).map_or(f64::NAN, |f| f.end_time)
    }

    /// The `source.url` fact accessor. An UNKNOWN identity yields
    /// None — the trace gap (the harness maps the leg; RECORDED).
    #[must_use]
    pub fn source_url_of(&self, identity: u64) -> Option<&str> {
        self.rows.get(&identity).map(|f| f.source_url.as_str())
    }
}

/// The Q1550 `file_type` port wiring (downloads.rs:140) for the
/// `DownloadRow` placeholder unit: the DONE port over the host
/// fn-pointer deps carrier (`LazyDownloadsFileType` — the
/// `#fileName` Q1482 + `fileGroupOf` Q1387 delegates, the host
/// member extraction). A free function (the deps carrier is Copy —
/// no facts-table borrow).
#[must_use = "the seam closure"]
pub fn file_type_seam(deps: LazyDownloadsFileType) -> impl Fn(&DownloadRow) -> Option<String> {
    move |download: &DownloadRow| file_type(deps, download)
}
