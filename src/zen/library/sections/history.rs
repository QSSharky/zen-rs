// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

use crate::zen::spaces::color_compositing::js_round;
use regex::Regex;
use std::sync::LazyLock;

pub struct ZenLibraryHistorySection {
    pub id: String,
    pub label: String,
}

impl ZenLibraryHistorySection {
    pub fn new() -> Self {
        Self {
            id: "history".to_string(),
            label: "library-history-section-title".to_string(),
        }
    }

    pub fn render(&self, library: &crate::zen::library::ZenLibrary) -> String {
        format!("<zen-library-history-section data-section=\"{}\" .library=\"{}\"></zen-library-history-section>", self.id, library.id)
    }
}

/// Original `HISTORY_DAYS_OLD`.
pub const HISTORY_DAYS_OLD: i64 = 120;

/// Clean-room `get activeDaysOld()`. Original `ZenLibraryHistorySection.mjs`: `this.activeWhenDays ?? HISTORY_DAYS_OLD`
/// details: FUNCTIONS.md (active_days_old).
#[must_use]
pub fn active_days_old(active_when_days: Option<i64>) -> i64 {
    match active_when_days {
        Some(days) => days,
        None => HISTORY_DAYS_OLD,
    }
}

/// Original `SORT_OPTIONS`.
pub const SORT_OPTIONS: [&str; 4] = ["date", "site", "mostvisited", "lastvisited"];

/// Clean-room `get activeSort()`. Original `ZenLibraryHistorySection.mjs`: `SORT_OPTIONS.find(id => isFilterActive("sort",id)) ?? "date"`
/// details: FUNCTIONS.md (active_sort).
#[must_use]
pub fn active_sort(is_filter_active: impl Fn(&str) -> bool) -> &'static str {
    SORT_OPTIONS
        .iter()
        .copied()
        .find(|id| is_filter_active(id))
        .unwrap_or("date")
}

/// Clean-room `onListScrolledToEnd()` — History subclass override. Original `src/zen/library/sections/ZenLibraryHistorySection.mjs:351-357`
/// details: FUNCTIONS.md (history_on_list_scrolled_to_end).
#[must_use]
pub fn history_on_list_scrolled_to_end(
    exhausted: bool,
    has_places_query: bool,
    limit: usize,
    page_size: usize,
) -> (usize, bool) {
    if exhausted || !has_places_query {
        (limit, false)
    } else {
        (limit.saturating_add(page_size), true)
    }
}

// --- Q1532: showingClosed (ZenLibraryHistorySection.mjs:276) ---

/// Clean-room port of the History section's private getter `get showingClosed()` (Q1532
/// details: archive/FUNCTIONS_modules_B039.md.
#[must_use]
pub fn showing_closed(is_filter_active: impl Fn(&str, &str) -> bool) -> bool {
    is_filter_active("source", "closed")
}

// --- Q1555: formatUrl (ZenLibraryHistorySection.mjs:637) ---

/// Static pattern 1 of `#formatUrl` — `^https?:\/\/(www\.)?`: anchored at
/// the start (JS regexes are not multiline without the `m` flag), so at
/// most one match per input; the Rust `replace` (all matches) therefore
/// coincides with the JS non-global `String.prototype.replace` (first
/// match only). Case-sensitive (no `i` flag in the original). Compiled
/// once.
static SCHEME_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^https?://(www\.)?").expect("statically valid scheme-prefix pattern")
});

/// Static pattern 2 of `#formatUrl` — `/\/$/`: anchored at the end of the
/// input (JS `$` without the `m` flag has no trailing-newline behavior and
/// Rust `$` agrees), so at most one match; strips exactly one trailing
/// slash. Compiled once.
static TRAILING_SLASH_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"/$").expect("statically valid trailing-slash pattern"));

/// Clean-room port of the History section's private `formatUrl(url)` (Q1555, `src/zen/library/sections/ZenLibraryHistorySection.mjs:637-639`)
/// details: archive/FUNCTIONS_modules_B039.md.
#[must_use]
pub fn format_url(url: &str) -> String {
    let without_scheme = SCHEME_PREFIX_RE.replace(url, "");
    TRAILING_SLASH_RE.replace(&without_scheme, "").into_owned()
}

// --- Q1556: visitKey (ZenLibraryHistorySection.mjs:51) ---

/// Carrier for the two members of the unported `visit` shape that
/// `visitKey` reads (`src/zen/library/sections/ZenLibraryHistorySection.mjs:51`):
/// `visit.guid` and `visit.date.getTime()`. The visit object itself is not
/// ported; only the members this position reads are carried (minimal-carrier
/// precedent, `MediaPreviewRoot` B021). `Date.getTime()` is a JS standard
/// (milliseconds since the Unix epoch, signed — pre-epoch dates are
/// negative); the epoch-ms reading is carried verbatim as `i64` —
/// standard-library semantics, not a fabricated project dependency.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VisitKeyParts {
    /// Observed member `guid` (read at `:51`; the string form is the key
    /// contract — the template literal stringifies whatever it holds).
    pub guid: String,
    /// Observed member `date`, read via its `getTime()` — the epoch-ms
    /// number, signed (JS `Date.prototype.getTime` standard).
    pub date_ms: i64,
}

/// Clean-room port: The `visitKey` key function (`src/zen/library/sections/ZenLibraryHistorySection.mjs:51`, Q1584)
/// details: archive/FUNCTIONS_modules_B040.md.
#[must_use]
pub fn visit_key(visit: &VisitKeyParts) -> String {
    format!("{}-{}", visit.guid, visit.date_ms)
}

// --- Q1594: renderVisits (ZenLibraryHistorySection.mjs:732) ---

/// Clean-room port: The private `renderVisits` method (`src/zen/library/sections/ZenLibraryHistorySection.mjs:732`, Q1594)
/// details: archive/FUNCTIONS_modules_B040.md.
#[must_use]
pub fn render_visits(
    visits: &[VisitKeyParts],
    render_visit: impl Fn(&VisitKeyParts) -> String,
) -> Vec<(String, String)> {
    visits
        .iter()
        .map(|visit| (visit_key(visit), render_visit(visit)))
        .collect()
}

// --- Q1598: filterTitleL10nId (ZenLibraryHistorySection.mjs:284) ---

/// Clean-room port: the history-section filter-title l10n id
/// (`get filterTitleL10nId()`, `src/zen/library/sections/ZenLibraryHistorySection.mjs:284-286`,
/// Q1598 — size 3). ZERO-SEAM literal getter: the body IS the
/// literal «library-history-filter-title» — port-owned VERBATIM
/// (probe L1); no host state, no arguments (probe L4); PURE (probe
/// P-L). The canonical name differs from the three-placeholder
/// family (filterTitle vs searchPlaceholder) — the downloads
/// module's same-named `filter_title_l10n_id` port carries a
/// DIFFERENT literal («library-downloads-filter-title»); the two
/// never share a value (probe L3 distinctness family).
#[must_use]
pub fn filter_title_l10n_id() -> String {
    // JS: return "library-history-filter-title";
    "library-history-filter-title".to_string()
}

// --- Q1602: onSearchChanged (ZenLibraryHistorySection.mjs:328) ---

/// Clean-room port: the history-section search-changed handler
/// (`onSearchChanged()`,
/// `src/zen/library/sections/ZenLibraryHistorySection.mjs:328-330`,
/// Q1602 — size 3): `this.#resetAndFetch();` — ONE delegation
/// dispatch per search change, NO return value (probe P3). The
/// `#resetAndFetch` private member is ported IN THIS BATCH
/// (Q1605 — `reset_and_fetch` below); the injection point carries
/// it (the host passes the port or a stub). The override of the
/// base empty hook (Q1661). FAMILY (shape-only — the B169 audit
/// lesson): the B177 `on_download_changed` ONE-dispatch precedent.
pub fn on_search_changed(reset_and_fetch: &dyn Fn()) {
    // JS: this.#resetAndFetch();
    reset_and_fetch();
}

// --- Q1605: resetAndFetch (ZenLibraryHistorySection.mjs:359) ---

/// Carrier for the history-section reset-pair members: `#limit`
/// (`:140`, initialised to `PAGE_SIZE`) and `#exhausted` (`:142`,
/// initialised `false`). The other private members (`#placesQuery`
/// — `:139`, the fetch machinery) belong to other positions — NOT
/// carried here (the B037 member-selection precedent). Pure
/// transition: the incoming slot is NOT mutated — the answer is a
/// NEW state (the B177 D1 precedent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HistoryResetState {
    /// The `#limit` member (`:140`).
    pub limit: usize,
    /// The `#exhausted` member (`:142`).
    pub exhausted: bool,
}

/// Clean-room port: the history-section reset-and-fetch routine
/// (`#resetAndFetch()`,
/// `src/zen/library/sections/ZenLibraryHistorySection.mjs:359-363`,
/// Q1605 — size 5): `this.#limit = PAGE_SIZE;` — TOTAL reset to the
/// page size (probe P4: from ANY limit back to 100 — the ported
/// `search::PAGE_SIZE` constant; the original imports it — `:8`);
/// `this.#exhausted = false;` — TOTAL reset (probe P4: true→false
/// AND false→false — idempotent); then `this.#fetch();` — ONE fetch
/// dispatch, NO return value at this position (probe P4). The
/// `#fetch` member (Q1610 — size 41, its own unit) is injected as
/// the seam. CALLED BY: the search-changed handler (Q1602 above —
/// same batch) and the filters-changed handler (Q1603 — a later
/// unit; recorded, not modelled). The leading-`#` private
/// convention is DROPPED by the port (the B171 `_isOwner`
/// precedent).
#[must_use]
pub fn reset_and_fetch(state: HistoryResetState, fetch: &dyn Fn()) -> HistoryResetState {
    // JS: this.#limit = PAGE_SIZE;
    let mut next = state;
    next.limit = super::search::PAGE_SIZE;
    // JS: this.#exhausted = false;
    next.exhausted = false;
    // JS: this.#fetch();
    fetch();
    next
}

// --- Q1597: searchPlaceholderL10nId (ZenLibraryHistorySection.mjs:280) ---

/// Clean-room port: the history-section search-placeholder l10n id
/// (`get searchPlaceholderL10nId()`,
/// `src/zen/library/sections/ZenLibraryHistorySection.mjs:280-282`,
/// Q1597 — size 3). ZERO-SEAM literal getter: the body IS the
/// literal «library-history-search-placeholder» — port-owned
/// VERBATIM (probe L1); no host state, no arguments (probe L4);
/// PURE. FAMILY: the six-placeholder set (the B168 lesson —
/// pairwise-DISTINCT literals, probe L3): this history one, the
/// downloads Q1531 («places-search-downloads» — the odd literal
/// out), the media Q1630, the search Q1657, the space-routing and
/// the boosts ports — their own binaries; the sections-level glob
/// re-export is NOT touched (the canonical name already lives in
/// the boosts module — the full module path is the reached one,
/// the B169/B173/B174 precedent).
#[must_use]
pub fn search_placeholder_l10n_id() -> String {
    // JS: return "library-history-search-placeholder";
    "library-history-search-placeholder".to_string()
}

// =====================================================================
// B244 family: the History data/format helpers — Q1611 countVisits,
// Q1617 withoutClosedId, Q1618 withoutUrl, Q1619 formatDay. Shared
// carrier types FIRST (the family reads the same visit/tab members),
// then the four ports. Cluster rationale: HOMOGENEOUS easy core —
// pure container transformations + one seam-carrying formatter; the
// remaining easy rows of ZenLibraryHistorySection.mjs are render-family
// (lit-html — deferred, the 2026-12-18 decision 6) or call-site rows
// (Q1609 sort :449 / Q1592 addEventListener :187 — the FN_RE class,
// the 2026-12-18 decision 2), and Q1620 formatUrl :637 is COVERED by
// the pre-queue port `format_url` (Q1555 — this file, :102; the same
// body: scheme-prefix + trailing-slash regexes).
// =====================================================================

/// Member projection of a visit/tab for the History data helpers —
/// only the members the family READS are carried (minimal-carrier
/// precedent, `VisitKeyParts` B021/B040). The visit object itself is
/// not ported; the container helpers below consume this projection.
/// Built by the host from the JS visit shape (`closedTabs` :371-406
/// pushes `{url, title, image, date, lastAccessed, guid, closedId}`;
/// `fetchMostVisited` :511-541 pushes `{url, title, date, guid}`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VisitParts {
    /// Observed member `url` — read by `withoutUrl`
    /// (`ZenLibraryHistorySection.mjs:614/:617`: `visit.url !== url`).
    pub url: String,
    /// Observed member `closedId` — read by `withoutClosedId`
    /// (`:603`: `tab.closedId !== closedId`). Observed domain: the
    /// SessionStore closed-tab id (an INTEGER — `closedTabs` :392
    /// assigns `closedId: tab.closedId`) or the ABSENT member (JS
    /// `undefined` — the `fetchMostVisited`/`getHistory` visits carry
    /// no `closedId`); `None` models `undefined`. Seam limit
    /// (recorded): JS `null` is a THIRD distinct value under `!==`
    /// (probe W6: null is KEPT against an undefined argument) — no
    /// source in the reachable flow produces it (SessionStore integers
    /// or absence), so the carrier does not model it.
    pub closed_id: Option<i64>,
}

/// Key of a grouped visits container — the two producer shapes:
/// `tabsByDay` (`:412-432`) keys by the day timestamp (a number —
/// `getStartOfDayTimestamp(tab.date)`, :415) and `tabsBySite`
/// (`:433-457`) keys by the site name (a string — :437-441, possibly
/// the EMPTY string for non-http(s) protocols). The helpers write the
/// keys back unchanged (`remaining.set(day, left)` /
/// `remaining.set(key, filtered)`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VisitsKey {
    /// Day timestamp (`tabsByDay` — integer epoch ms).
    Day(i64),
    /// Site name (`tabsBySite` — string, possibly empty).
    Site(String),
}

/// The visits container as the family sees it — the two shapes the
/// producers yield: a flat JS Array (`lastvisited` sort — `closedTabs`
/// :400-402 returns the plain list; the search results — `fetch` :474
/// `searchHistory(...) ?? []`; `fetchMostVisited` :511-541 pushes into
/// an Array) or a JS Map grouped by a day/site key (`tabsByDay` /
/// `tabsBySite`). Insertion order is preserved in the grouped variant
/// (JS Map semantics — the helpers iterate it and rebuild it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VisitsContainer {
    /// JS Array — the flat list of visits.
    Flat(Vec<VisitParts>),
    /// JS Map — the (key, group) pairs in insertion order.
    Grouped(Vec<(VisitsKey, Vec<VisitParts>)>),
}

// --- Q1611: countVisits (ZenLibraryHistorySection.mjs:500) ---

/// Clean-room port: the visits counter (`#countVisits(visits)`,
/// `src/zen/library/sections/ZenLibraryHistorySection.mjs:500-510`,
/// Q1611 — size 10): the number of visits in the container — the flat
/// list length (:501-503, the `Array.isArray` branch) or the SUMMED
/// group lengths (:504-508, `visits.values()` — insertion order is
/// irrelevant to a sum). PURE — no seams. CALLER: `#fetch` :491
/// (`this.#countVisits(visits) < this.#limit` — the exhaustion check;
/// `#limit` starts at `PAGE_SIZE` = 100). The leading-`#` private
/// convention is DROPPED by the port (the B171 precedent).
#[must_use]
pub fn count_visits(visits: &VisitsContainer) -> usize {
    // JS: if (Array.isArray(visits)) { return visits.length; }
    match visits {
        VisitsContainer::Flat(list) => list.len(),
        // JS: let count = 0; for (const groupVisits of visits.values())
        //       { count += groupVisits.length; } return count;
        VisitsContainer::Grouped(groups) => groups
            .iter()
            .map(|(_, group_visits)| group_visits.len())
            .sum(),
    }
}

// --- Q1617: withoutClosedId (ZenLibraryHistorySection.mjs:601) ---

/// Clean-room port: the closed-id remover (`#withoutClosedId(container,
/// closedId)`, `src/zen/library/sections/ZenLibraryHistorySection.mjs:601-611`,
/// Q1617 — size 10): the Map container with every group's tabs whose
/// `closedId` is STRICTLY equal to the argument dropped (:603,
/// `tab.closedId !== closedId`); groups left EMPTY are dropped (:604,
/// `if (left.length)` — the JS truthiness: 0 → FALSY → skip). PURE —
/// no seams. The result is ALWAYS the Map shape (`new Map()`, :602).
/// CALLER: `#forgetVisit` :594 — the closed-tab branch, after the
/// `visit.closedId !== undefined` guard (:592). QUIRK (recorded, NOT
/// fixed — probe W5): the function has NO `Array.isArray` branch
/// (unlike its sibling `withoutUrl` :613) — an Array container would
/// make the `for (const [day, tabs] of container)` destructuring
/// throw a TypeError (the elements are plain objects — not iterable);
/// the reachable flow only reaches it with a Map container (closed
/// mode + site/default sort — `closedTabs` :398-404), so the port's
/// input domain IS the grouped shape (the raw pairs — the caller
/// extracts them from `VisitsContainer::Grouped`). The leading-`#`
/// private convention is DROPPED by the port (the B171 precedent).
#[must_use]
pub fn without_closed_id(
    groups: &[(VisitsKey, Vec<VisitParts>)],
    closed_id: Option<i64>,
) -> Vec<(VisitsKey, Vec<VisitParts>)> {
    // JS: const remaining = new Map();
    let mut remaining: Vec<(VisitsKey, Vec<VisitParts>)> = Vec::new();
    // JS: for (const [day, tabs] of container) {
    for (day, tabs) in groups {
        // JS: const left = tabs.filter(tab => tab.closedId !== closedId);
        let left: Vec<VisitParts> = tabs
            .iter()
            .filter(|tab| tab.closed_id != closed_id)
            .cloned()
            .collect();
        // JS: if (left.length) { remaining.set(day, left); }
        if !left.is_empty() {
            remaining.push((day.clone(), left));
        }
    }
    // JS: return remaining;
    remaining
}

// --- Q1618: withoutUrl (ZenLibraryHistorySection.mjs:612) ---

/// Clean-room port: the url remover (`#withoutUrl(container, url)`,
/// `src/zen/library/sections/ZenLibraryHistorySection.mjs:612-625`,
/// Q1618 — size 13): the container with every visit whose `url` is
/// STRICTLY equal to the argument dropped (:614 flat / :617 grouped,
/// `visit.url !== url`); in the grouped shape the EMPTIED groups are
/// dropped (:618, `if (filtered.length)` — 0 → FALSY → skip). The
/// result KEEPS the input shape: Array → Array (`filter` returns an
/// Array, :614 — probe U5), Map → Map (`new Map()`, :619 — probe U6).
/// PURE — no seams. CALLER: `#forgetVisit` :598 — the non-closed
/// branch. Contrast the sibling `withoutClosedId` (Map-only domain —
/// the recorded quirk). The leading-`#` private convention is DROPPED
/// by the port (the B171 precedent).
#[must_use]
pub fn without_url(container: &VisitsContainer, url: &str) -> VisitsContainer {
    // JS: if (Array.isArray(container)) {
    //       return container.filter(visit => visit.url !== url);
    //     }
    match container {
        VisitsContainer::Flat(list) => VisitsContainer::Flat(
            list.iter()
                .filter(|visit| visit.url != url)
                .cloned()
                .collect(),
        ),
        // JS: const remaining = new Map();
        //     for (const [key, groupVisits] of container) { ... }
        VisitsContainer::Grouped(groups) => {
            let mut remaining: Vec<(VisitsKey, Vec<VisitParts>)> = Vec::new();
            for (key, group_visits) in groups {
                // JS: const filtered = groupVisits.filter(visit => visit.url !== url);
                let filtered: Vec<VisitParts> = group_visits
                    .iter()
                    .filter(|visit| visit.url != url)
                    .cloned()
                    .collect();
                // JS: if (filtered.length) { remaining.set(key, filtered); }
                if !filtered.is_empty() {
                    remaining.push((key.clone(), filtered));
                }
            }
            // JS: return remaining;
            VisitsContainer::Grouped(remaining)
        }
    }
}

// --- Q1619: formatDay (ZenLibraryHistorySection.mjs:626) ---

/// The VERBATIM unit argument of the relative-day format call
/// (`lazy.relativeDayFormat.format(-daysAgo, "day")` — :631): the
/// literal «day» is port-owned and passes through the seam as the
/// argument (the test pins it in the leg — the verbatim-literal
/// convention).
const RELATIVE_DAY_UNIT: &str = "day";

/// Clean-room port: the day-label formatter (`#formatDay(day)`,
/// `src/zen/library/sections/ZenLibraryHistorySection.mjs:626-636`,
/// Q1619 — size 10): the relative «days ago» label for recent days
/// or the absolute date label for older ones, first letter
/// upper-cased. THREE SEAMS (ORDERED — probe F12: the timestamp seam
/// fires FIRST, then EXACTLY ONE format leg): (1)
/// `placesQuery.getStartOfDayTimestamp(new Date())` (:627 — the clock
/// is an INPUT: the original reads `new Date()` at call time — the
/// B110/Q1552 `now_ms` precedent; the seam receives the epoch-ms i64,
/// the host re-forms the Date); (2) `relativeDayFormat.format(
/// -daysAgo, "day")` (:631 — the `daysAgo <= 6` branch — probe F3
/// boundary 6 relative / F4 7 absolute); (3) `dateFormat.format(day)`
/// (:632). The `Math.round` (:627-628) reuses the house `js_round`
/// (B086/B110 — half-toward-+∞: probe F6 1.5→2 / F7 -1.5→-1; the
/// `floor(x + 0.5)` form diverges from `Math.round` ONLY at doubles
/// just below a half-integer — probe F11: 0.49999999999999994 →
/// helper 1 vs JS 0 — UNREACHABLE here: an integer-ms difference
/// divided by MS_PER_DAY cannot land there, probe sweep: 16004
/// reachable quotients, 0 divergences, ties clean). The NEGATION
/// `-daysAgo` (:631) is f64 so the -0/+0 distinction survives (probe
/// F1: today → leg -0; F8: round(-0.5) = -0 → leg +0); the relative
/// seam therefore carries f64. The capitalize tail (:633) mirrors
/// `charAt(0).toLocaleUpperCase() + slice(1)` over UTF-16 code units:
/// an ASTRAL first character passes through UNCHANGED (JS charAt(0)
/// yields the lone HIGH surrogate — no case mapping — and slice(1)
/// re-joins the pair; probe F9: Deseret U+10428x and emoji U+1F600happy
/// both identity), a BMP first character takes the Unicode uppercase
/// (special casings included — probe F9: «U+00DFeta»→«SSeta»,
/// U+FB01-ligature→«FIle»; `char::to_uppercase` mirrors them). Seam limits
/// (recorded): `toLocaleUpperCase` is locale-sensitive (the tr/az
/// «i» family) — the port uses the default-locale mapping; the
/// date-format outputs are ASCII/Cyrillic → identical results.
/// MS_PER_DAY is the ported `search::MS_PER_DAY` constant (f64 —
/// the original imports it, :7). The leading-`#` private convention
/// is DROPPED by the port (the B171 precedent).
#[must_use]
pub fn format_day(
    day: i64,
    now_ms: i64,
    start_of_day: &dyn Fn(i64) -> i64,
    relative_day_format: &dyn Fn(f64, &str) -> String,
    date_format: &dyn Fn(i64) -> String,
) -> String {
    // JS: const daysAgo = Math.round(
    //       (this.#placesQuery.getStartOfDayTimestamp(new Date()) - day) / MS_PER_DAY);
    let days_ago = js_round((start_of_day(now_ms) as f64 - day as f64) / super::search::MS_PER_DAY);
    // JS: const formatted = daysAgo <= 6
    //       ? lazy.relativeDayFormat.format(-daysAgo, "day")
    //       : lazy.dateFormat.format(day);
    let formatted = if days_ago <= 6.0 {
        relative_day_format(-days_ago, RELATIVE_DAY_UNIT)
    } else {
        date_format(day)
    };
    // JS: return formatted.charAt(0).toLocaleUpperCase() + formatted.slice(1);
    match formatted.chars().next() {
        // JS: "" — charAt(0) is "" → "" + slice(1) "" → "".
        None => String::new(),
        Some(first) => {
            let mut upper = String::new();
            if (first as u32) > 0xFFFF {
                // Astral: the lone HIGH surrogate has no case mapping →
                // identity (probe F9 — Deseret/emoji unchanged).
                upper.push(first);
            } else {
                // BMP: the Unicode uppercase mapping (special casings
                // included — probe F9: U+00DF→SS, U+FB01-ligature→FI).
                upper.extend(first.to_uppercase());
            }
            // JS: + formatted.slice(1) — the remainder from code unit 1;
            // skipping the whole first character re-joins the astral pair
            // identically (valid UTF-8 never yields lone surrogates —
            // the seam limit, recorded above).
            upper.push_str(&formatted[first.len_utf8()..]);
            upper
        }
    }
}

// --- B380: Q1607 tabsByDay (ZenLibraryHistorySection.mjs:412) ---

/// Clean-room port: the closed-tab day grouping
/// (`#tabsByDay(tabs)`, `src/zen/library/sections/ZenLibraryHistorySection.mjs:412-424`,
/// Q1607 — size 13): for every tab, `day = getStartOfDayTimestamp(tab.date)`
/// (:415 — the ONE seam); an EXISTING day key APPENDS the tab (:417-418 —
/// the `sameDay.push` leg), a NEW key creates a one-element group (:420 —
/// the `byDay.set` leg); the answer is the Map's entries (:423).
/// INSERTION ORDER is the observable: keys appear in FIRST-ENCOUNTER
/// order (NOT sorted — probe P5/P6; the JS Map semantics the B244
/// `VisitsContainer::Grouped` doc already records at :310-311); the
/// port mirrors it with a Vec + linear find (exact for the small day
/// domain; a hash map would diverge on key order). CARRIER: `(identity,
/// date_ms)` pairs — the B244 `VisitParts` carries url+closed_id but NOT
/// date, and the B188 struct-untouched rule forbids extending it, so the
/// port takes its OWN minimal carrier (identity = the tab handle the
/// host owns; date_ms = `tab.closedAt` epoch-ms — the caller :390 builds
/// `date: new Date(tab.closedAt)`, the host re-forms the Date — the
/// `format_day` seam precedent, i64 domain). QUIRKS (recorded, NOT
/// fixed): (1) the seam domain is i64 — JS SameValueZero key equality
/// (-0/+0 collapse) and NaN keys are host-side concerns UNREACHABLE
/// here (integer day timestamps); (2) group VALUES keep INPUT order
/// (stable push — NOT sorted by date; the caller :396 sorts tabs
/// newest-first UPSTREAM); (3) the seam fires ONCE PER TAB (no
/// memoization — probe P7); (4) the leading-`#` private convention is
/// DROPPED by the port (the B171 precedent). POOL-SATURATION #3 batch:
/// B380 step-0 triage of the five unverified clean-reason families
/// (21 entries) rejected ALL on bodies — tabsByDay is the only
/// remaining body-verified clean candidate. Probe b380_probe.js 10/10
/// ALL PASS (pins P1-P10). CALLER: :404 (`default:` sort leg —
/// `return this.#tabsByDay(tabs)`).
#[must_use]
pub fn tabs_by_day(tabs: &[(u64, i64)], start_of_day: &dyn Fn(i64) -> i64) -> Vec<(i64, Vec<u64>)> {
    // JS :413 — const byDay = new Map();
    let mut by_day: Vec<(i64, Vec<u64>)> = Vec::new();
    // JS :414 — for (const tab of tabs) {
    for &(identity, date) in tabs {
        // JS :415 — const day = this.#placesQuery.getStartOfDayTimestamp(tab.date);
        let day = start_of_day(date);
        // JS :416-421 — const sameDay = byDay.get(day); if (sameDay) {
        // sameDay.push(tab); } else { byDay.set(day, [tab]); } — the Vec
        // linear find mirrors the Map get; the order is the observable.
        match by_day.iter_mut().find(|(d, _)| *d == day) {
            Some((_, group)) => group.push(identity),
            None => by_day.push((day, vec![identity])),
        }
    }
    // JS :423 — return byDay; — the entries in INSERTION order (the
    // Vec already holds them in first-encounter key order).
    by_day
}

// --- B346: the render template trio (decision 6 — QUESTIONS.md:205) ---
//
// Solution 6: the lit-html template = data-contract — the render port
// builds the port-owned descriptor (tag/attrs/children), the HOST wires
// lit-html. The descriptor type `RenderNode` is the B343 anchor
// (downloads.rs:1079 — the FIRST tag/attrs/children descriptor in the
// repo), REUSED here (the sibling-module reference — the B344 style: the
// family shares one descriptor shape). WHITESPACE RULE (the B343
// precedent, generalized): template whitespace text nodes — around the
// root element and BETWEEN interpolations (the single « » of
// `${header} ${visits}`) — are NOT modelled; the children carry the
// interpolation nodes only (probe b346 IT9 pins the rule). The trio
// composes the render chain: render_items (Q1626) drives render_empty
// (Q1625) + render_group_header (Q1624) + the DONE render_visits family.

use crate::zen::library::sections::downloads::RenderNode;

/// The visits state as the RENDER CHAIN sees it — the render projection
/// of the same JS state the data helpers' [`VisitsContainer`] carries.
/// The element type is [`VisitKeyParts`] (the B040 render-chain carrier —
/// guid + date ms, what `visit_key`/`render_visits` READ) and NOT
/// [`VisitParts`]: the two minimal projections carry DIFFERENT members of
/// the same JS visit object (the minimal-carrier precedent — B021/B040),
/// and `VisitParts` (url + closedId) cannot feed the render legs (no
/// guid/date — no conversion). Built by the host from the JS state shape
/// (`visits: { state: true }` — an Array from the flat producers
/// (`closedTabs`/`fetch`/`fetchMostVisited`) or a Map from the grouped
/// producers (`tabsByDay`/`tabsBySite`); insertion order is preserved in
/// the grouped variant — the JS Map semantics the helpers rely on).
/// Seam limit (recorded): the JS `undefined`/`null` state rides as the
/// port's `Option::None` input (the falsy guard of render_items).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenderVisits {
    /// JS Array — the flat list of visits.
    Flat(Vec<VisitKeyParts>),
    /// JS Map — the (key, group) pairs in insertion order.
    Grouped(Vec<(VisitsKey, Vec<VisitKeyParts>)>),
}

/// The render_items result content — the THREE shapes the JS method
/// yields: `null` (the port's `Option::None`), ONE html-template result
/// (`One` — the empty-guard leg and the flat leg), or the repeat ARRAY
/// (`Many` — one div per group). lit renders `One` and `Many` alike (a
/// child list); the distinction is PRESERVED as data (the code-path
/// shapes differ — the host may inspect them; the B344 Option-wrapped
/// result precedent).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenderItemsContent {
    /// One template result (the null-guard sibling — an empty-state or
    /// flat-group div).
    One(RenderNode),
    /// The repeat array — one template result per Map group (insertion
    /// order).
    Many(Vec<RenderNode>),
}

// --- Q1624: renderGroupHeader (ZenLibraryHistorySection.mjs:736) ---

/// Clean-room port: the group-header template (`#renderGroupHeader(key)`,
/// `src/zen/library/sections/ZenLibraryHistorySection.mjs:736-743`,
/// Q1624 — size 8): the h3 header of a grouped visits container — THREE
/// legs by the key TYPE then TRUTHINESS. Leg (1) — `typeof key ===
/// "number"` (:737 — the TYPE dispatch fires FIRST: 0 and NaN are typeof
/// number → the formatDay leg, NOT the falsy leg — probe GH4/GH7): the
/// day label via the formatDay seam. Leg (2) — the TRUTHY string (:740-741
/// — the JS truthiness: the non-empty site name rides verbatim as the
/// Text — probe GH2). Leg (3) — the FALSY key (:742 — `""` is FALSY
/// (B236) → the l10n «other» header, attr VERBATIM, no children — probe
/// GH3). ONE SEAM (pre-bound — the B343 `status_text` precedent): the
/// `format_day` leg — the host binds the DONE `format_day` (Q1619) with
/// its four seams (the port never sees the places-query/clock internals).
/// CARRIER: [`VisitsKey`] (Day/Site — the B244 producer shapes); the
/// JS `undefined`/`null` keys are UNREACHABLE from the producers (the
/// Map keys are number|string — the seam limit recorded, probe GH6 pins
/// the JS semantics anyway). The leading-`#` private convention is
/// DROPPED by the port (the B171 precedent). PURE — the key is read by
/// reference; the seam result rides verbatim.
#[must_use]
pub fn render_group_header(key: &VisitsKey, format_day: impl FnOnce(i64) -> String) -> RenderNode {
    match key {
        // JS: if (typeof key === "number") {
        //       return html`<h3>${this.#formatDay(key)}</h3>`;
        //     }
        VisitsKey::Day(day) => RenderNode::Element {
            tag: "h3",
            attrs: vec![],
            children: vec![RenderNode::Text(format_day(*day))],
        },
        // JS: return key
        //       ? html`<h3>${key}</h3>`
        VisitsKey::Site(site) if !site.is_empty() => RenderNode::Element {
            tag: "h3",
            attrs: vec![],
            children: vec![RenderNode::Text(site.clone())],
        },
        // JS: : html`<h3 data-l10n-id="library-history-site-other"></h3>`;
        // (the falsy leg — "" is FALSY, B236; the l10n id VERBATIM)
        VisitsKey::Site(_) => RenderNode::Element {
            tag: "h3",
            attrs: vec![("data-l10n-id", "library-history-site-other".to_string())],
            children: vec![],
        },
    }
}

// --- Q1625: renderEmpty (ZenLibraryHistorySection.mjs:745) ---

/// Clean-room port: the empty-state template (`#renderEmpty()`,
/// `src/zen/library/sections/ZenLibraryHistorySection.mjs:745-756`,
/// Q1625 — size 12): the div.zen-library-empty placeholder whose
/// data-l10n-id is chosen by the showingClosed getter VALUE —
/// «library-history-closed-empty» (closed mode) vs «library-history-
/// empty» (plain) — both literals VERBATIM (the B227/B308 precedent).
/// HOST-EXTRACT: the `showing_closed` bool — the getter (DONE Q1596 —
/// `showing_closed(is_filter_active)`) is composed host-side; the port
/// receives the value (the B344 `has_groups` precedent — the getter
/// reads ride as extracted params). The attrs ride in TEMPLATE order
/// (class, then data-l10n-id — probe EM4); the div is void in the
/// template (children empty — probe EM5). The surrounding template
/// whitespace is NOT modelled (the B343 whitespace rule). The leading-`#`
/// private convention is DROPPED by the port (the B171 precedent). PURE
/// — no seams, no state.
#[must_use]
pub fn render_empty(showing_closed: bool) -> RenderNode {
    // JS: data-l10n-id=${
    //       this.#showingClosed
    //         ? "library-history-closed-empty"
    //         : "library-history-empty"
    //     }
    let l10n_id = if showing_closed {
        "library-history-closed-empty"
    } else {
        "library-history-empty"
    };
    RenderNode::Element {
        tag: "div",
        attrs: vec![
            ("class", "zen-library-empty".to_string()),
            ("data-l10n-id", l10n_id.to_string()),
        ],
        children: vec![],
    }
}

// --- Q1626: renderItems (ZenLibraryHistorySection.mjs:758) ---

/// Clean-room port: the items template (`renderItems()`,
/// `src/zen/library/sections/ZenLibraryHistorySection.mjs:758-782`,
/// Q1626 — size 25, SYNC, PUBLIC): the section's item list — the guard
/// chain over the visits state + the two template shapes. Guard (1) —
/// `!this.visits` (:759 — the falsy state → `null` → the port's
/// `Option::None`; probe IT1/IT2). Guard (2) — the Array shape
/// (:762 — `Array.isArray`): empty list → renderEmpty (:763-764 — the
/// length truthiness, B236); else ONE div.zen-library-group carrying the
/// flattened renderVisits result (:766-768 — probe IT3/IT4). Guard (3) —
/// the Map shape: `!this.visits.size` (:770 — QUIRK: the Map .size
/// counts ENTRIES — a Map with ONE EMPTY group is NOT empty, the repeat
/// branch runs and the group div carries the header + ZERO visits —
/// probe IT8); else the repeat (:773-781 — ONE div.zen-library-group per
/// group, INSERTION order — probe IT6/IT7: children = [header, ...visits]
/// — the « » whitespace between the interpolations is NOT modelled, the
/// B343 rule — probe IT9). THREE SEAMS (the in-family legs — the B243/
/// B343 recorded-call precedent; the host wires the DONE family):
/// `render_empty` (FnOnce — at most ONE call per invocation),
/// `render_group_header` + `render_visits` (Fn — the repeat legs fire
/// PER GROUP — the leg receives each group list EXACTLY, probe IT10, and
/// fires in insertion order, probe IT11). The `render_visits` leg
/// mirrors `this.#renderVisits(list)` — the DONE `render_visits` (Q1623)
/// carries the B040-era String modelling; the decision-6 wiring yields
/// the RenderNode children (the seam is the call-shape contract). The
/// repeat keys (`([key]) => key` — :775) ride host-side (the lit diffing
/// — never in the DOM); the port passes the key to the header leg. The
/// leading-`#` private convention is DROPPED by the port (the B171
/// precedent — the method itself is PUBLIC in the original).
#[must_use]
pub fn render_items(
    visits: Option<&RenderVisits>,
    render_empty: impl FnOnce() -> RenderNode,
    render_group_header: impl Fn(&VisitsKey) -> RenderNode,
    render_visits: impl Fn(&[VisitKeyParts]) -> Vec<RenderNode>,
) -> Option<RenderItemsContent> {
    // JS: if (!this.visits) { return null; }
    let visits = visits?;
    // JS: if (Array.isArray(this.visits)) {
    match visits {
        RenderVisits::Flat(list) => {
            // JS: if (!this.visits.length) { return this.#renderEmpty(); }
            if list.is_empty() {
                return Some(RenderItemsContent::One(render_empty()));
            }
            // JS: return html`
            //       <div class="zen-library-group">${this.#renderVisits(this.visits)}</div>`;
            // (the surrounding whitespace NOT modelled — the B343 rule)
            Some(RenderItemsContent::One(RenderNode::Element {
                tag: "div",
                attrs: vec![("class", "zen-library-group".to_string())],
                children: render_visits(list),
            }))
        }
        // JS: (the Map shape — !Array.isArray falls through to :770)
        RenderVisits::Grouped(groups) => {
            // JS: if (!this.visits.size) { return this.#renderEmpty(); }
            // QUIRK: .size counts ENTRIES, not visits — a one-entry Map
            // with an EMPTY group is NOT empty (probe IT8).
            if groups.is_empty() {
                return Some(RenderItemsContent::One(render_empty()));
            }
            // JS: return repeat(
            //       this.visits.entries(),
            //       ([key]) => key,
            //       ([key, groupVisits]) => html`
            //         <div class="zen-library-group">
            //           ${this.#renderGroupHeader(key)} ${this.#renderVisits(groupVisits)}
            //         </div>`);
            // (the « » between the interpolations NOT modelled — probe IT9;
            // the repeat key rides host-side — the lit diffing)
            Some(RenderItemsContent::Many(
                groups
                    .iter()
                    .map(|(key, group_visits)| {
                        let mut children = vec![render_group_header(key)];
                        children.extend(render_visits(group_visits));
                        RenderNode::Element {
                            tag: "div",
                            attrs: vec![("class", "zen-library-group".to_string())],
                            children,
                        }
                    })
                    .collect(),
            ))
        }
    }
}

// --- B244: the ZenLibraryHistorySection tabLabel port (Q1587 —
//     src/zen/library/sections/ZenLibraryHistorySection.mjs:119).

/// The original `CLOSED_TABS_PREF` (`:48`) — VERBATIM dotted key
/// (port-owned; the hidden_tabs/conflicts_enabled precedent).
pub const CLOSED_TABS_PREF: &str = "zen.library.history.closed-tabs";

/// Clean-room port: the history tab label (`tabLabel()`,
/// `src/zen/library/sections/ZenLibraryHistorySection.mjs:119-123`,
/// Q1587 — size 5; static getter → plain fn convention — the
/// conflicts_enabled precedent, shortcuts.rs:264 seam-only shape):
/// JS :120-122 — `Services.prefs.getBoolPref(CLOSED_TABS_PREF,
/// false) ? "library-archive-section-title" : this.label`. The seam
/// is `get_bool_pref: impl FnOnce(&str, bool) -> bool` (the EXACT
/// conflicts_enabled form); the VERBATIM literals ride the PORT:
/// the dotted key (:48 const) + the DEFAULT `false` (NOT true —
/// the conflicts_enabled precedent reads default true; probe P1.4
/// discriminates); the else-branch is `this.label` — the static
/// class label (:118) = "library-history-section-title" — baked in
/// as the port-owned literal (the value is a static class
/// constant, probe P1.2/P1.7). `Services` is a bare chrome global
/// (FFI-side — the ui_migration module-header precedent). The
/// canonical name `tab_label`: the ZenLibrarySection TRAIT
/// zen_library.rs:56 declares `fn tab_label(&self) ->
/// Option<String>` — a trait METHOD is NOT a module-level glob
/// item, so the free function below does NOT collide (checked at
/// design — the B242 glob-shadow lesson applied UP-FRONT). Probe
/// b244_probe.js P1.1-P1.7.
#[must_use]
pub fn tab_label(get_bool_pref: impl FnOnce(&str, bool) -> bool) -> &'static str {
    // JS :120-122 — Services.prefs.getBoolPref(CLOSED_TABS_PREF, false)
    //     ? "library-archive-section-title" : this.label
    if get_bool_pref(CLOSED_TABS_PREF, false) {
        "library-archive-section-title"
    } else {
        // JS this.label — the static label (:118).
        "library-history-section-title"
    }
}
