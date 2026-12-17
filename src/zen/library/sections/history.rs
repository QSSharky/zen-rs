// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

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

/// Clean-room port: The `visitKey` key function (`src/zen/library/sections/ZenLibraryHistorySection.mjs:51`, Q1556)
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
