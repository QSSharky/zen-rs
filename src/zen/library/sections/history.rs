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

/// Clean-room `get #activeDaysOld()`.
///
/// Original `ZenLibraryHistorySection.mjs`: `this.activeWhenDays ?? HISTORY_DAYS_OLD`.
/// `??` nullish: `None` => `120`; `Some(0)` and `Some(negative)` are preserved; no `||`.
#[must_use]
pub fn active_days_old(active_when_days: Option<i64>) -> i64 {
    match active_when_days {
        Some(days) => days,
        None => HISTORY_DAYS_OLD,
    }
}

/// Original `SORT_OPTIONS`.
pub const SORT_OPTIONS: [&str; 4] = ["date", "site", "mostvisited", "lastvisited"];

/// Clean-room `get #activeSort()`.
///
/// Original `ZenLibraryHistorySection.mjs`: `SORT_OPTIONS.find(id => isFilterActive("sort",id)) ?? "date"`.
/// `is_filter_active` receives original sort id; default `"date"`; no DOM/filter mutation.
#[must_use]
pub fn active_sort(is_filter_active: impl Fn(&str) -> bool) -> &'static str {
    SORT_OPTIONS
        .iter()
        .copied()
        .find(|id| is_filter_active(id))
        .unwrap_or("date")
}

/// Clean-room `onListScrolledToEnd()` — History subclass override.
///
/// Original `src/zen/library/sections/ZenLibraryHistorySection.mjs:351-357`:
/// `if (this.#exhausted || !this.#placesQuery) { return; }` then
/// `this.#limit += PAGE_SIZE; this.#fetch();`. Pagination contract: growth is
/// blocked when results are exhausted or no places query is set; otherwise the
/// limit grows by one `PAGE_SIZE` (imported from
/// `ZenLibrarySearchSection.mjs:10`, value 100) and a fetch is requested.
/// Returns `(new_limit, fetch_requested)`; `#fetch()` (places DB query) and
/// `#exhausted`/`#placesQuery` state stay with the caller — no DOM, no
/// `Places` service. `saturating_add` keeps the function panic-free on
/// extreme `usize` inputs (recorded defensive divergence from JS number
/// growth).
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

/// Clean-room port of the History section's private getter
/// `get #showingClosed()` (Q1532,
/// `src/zen/library/sections/ZenLibraryHistorySection.mjs:275-278`,
/// JSDoc `@returns {boolean} Whether the list is of closed tabs, not of
/// history`).
///
/// Original observation:
/// ```js
/// get #showingClosed() {
///   return this.isFilterActive("source", "closed");
/// }
/// ```
/// A getter over the receiver's `isFilterActive(groupId, optionId)` with
/// both arguments pinned verbatim at this position. The only vendored
/// definition of `isFilterActive` is `ZenLibrarySearchSection.mjs:81-83`
/// (Q1598, not yet ported — it reads `this.activeFilters.has(...)`); the
/// base-class surface the History section calls through is not vendored
/// under `src/` (unknown — recorded, B037 precedent). The predicate stays
/// an explicit `impl Fn(&str, &str) -> bool` seam; the `"source"` and
/// `"closed"` literals are pinned inside this unit's body, exactly where
/// the original binds them (B038 `active_types` kind-literal precedent).
/// The seam's boolean is passed through unmodified — no coercion, no
/// inversion (the JS `return` of the call is exact). Observed consumers:
/// `:218`, `:269`, `:302`, `:333`, `:337`, `:342`, `:459`, `:750`
/// (row-template and visibility decisions). No DOM, no FFI at this
/// position, no panic.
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

/// Clean-room port of the History section's private `#formatUrl(url)`
/// (Q1555, `src/zen/library/sections/ZenLibraryHistorySection.mjs:637-639`).
///
/// Original observation:
/// ```js
/// #formatUrl(url) {
///   return url.replace(/^https?:\/\/(www\.)?/, "").replace(/\/$/, "");
/// }
/// ```
/// Two chained `String.prototype.replace` calls over the single string
/// parameter, both with non-global literal patterns — projected as the two
/// `LazyLock<Regex>` statics above (the anchoring argument in each doc; no
/// semantics fabricated: anchored patterns yield at most one match, so
/// replace-all coincides with replace-first here). Order preserved: scheme
/// strip (with optional `www.`) first, then exactly one trailing slash.
/// DIVERGENT same-name family (recorded): Q1485
/// (`src/zen/library/sections/ZenLibraryDownloadsSection.mjs:225-236`) —
/// a second `formatUrl` with a different body (URL parse, `newURI`,
/// `formatURIForDisplay`). The canonical name `format_url` covers the
/// queue head (Q1555); the audit flips both rows by canonical-name match
/// (tool semantics — DONE equals name match, equivalence NOT verified;
/// B037 `has_file` precedent); the Downloads sibling is to be ported under
/// the module-prefixed name `downloads_format_url` at its own queue
/// position (pending design, recorded in FINDINGS). Observed consumer:
/// `:692` (row-template link rendering). No DOM, no FFI at this position;
/// both patterns are statically valid, so no panic beyond the init-time
/// expect.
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

/// The `visitKey` key function
/// (`src/zen/library/sections/ZenLibraryHistorySection.mjs:51`, Q1556).
///
/// Original observation:
/// ```js
/// const visitKey = visit => `${visit.guid}-${visit.date.getTime()}`;
/// ```
/// A single-expression template literal: the `guid` member, the literal
/// hyphen separator, then the `date` member's `getTime()` reading.
/// Observed consumer: `:733` (`renderVisits` — `repeat(visits, visitKey,
/// ...)`, the lit keyed-directive key function). Pure string composition
/// of the two carried members — no DOM, no FFI, no panic. The separator
/// is the literal hyphen, verbatim; no escaping and no truncation (the
/// template literal is raw). Revealed by the B040 tool fix (the scanner
/// now matches parenthesis-less arrow consts — FINDINGS B040); it is the
/// key-function dependency of `renderVisits` (Q1594, not yet ported).
#[must_use]
pub fn visit_key(visit: &VisitKeyParts) -> String {
    format!("{}-{}", visit.guid, visit.date_ms)
}

// --- Q1594: renderVisits (ZenLibraryHistorySection.mjs:732) ---

/// The private `#renderVisits` method
/// (`src/zen/library/sections/ZenLibraryHistorySection.mjs:732`, Q1594).
///
/// Original observation:
/// ```js
/// #renderVisits(visits) {
///   return repeat(visits, visitKey, visit => this.#renderVisit(visit));
/// }
/// ```
/// The sole consumer of `visitKey` (Q1556, B040): the lit `repeat`
/// directive walks `visits` in order, computes each item's key with
/// `visitKey`, and renders via `#renderVisit`. The directive itself is
/// DOM (lit) and is not ported; the pure observable logic at this
/// position is the ordered (key, rendered) mapping. The `render_visit`
/// seam is an opaque stand-in for the single-visit renderer (Q1593,
/// pending — DOM/FFI-heavy: html template, `lazy.PlacesUIUtils`,
/// `Services.zen.playHapticFeedback`), returning `String` as the
/// render-output convention — no DOM type fabricated. The visit carrier
/// is `VisitKeyParts` (B040): the members this position observes are
/// exactly those the bound key function reads (`guid`, `date_ms`).
///
/// Consumers: `:767` (array branch of the History `renderItems` —
/// result wrapped in a `zen-library-group` div) and `:778` (Map
/// branch — one call per day group). Empty input ⇒ empty output
/// (`repeat` over an empty iterable). Duplicate visits ⇒ duplicate
/// keys pass through unfiltered (lit reconciliation does not enforce
/// key uniqueness at the pure-logic level — quirk of the original,
/// not fixed). Family ×1 (no sisters — the only such method in the
/// library sections).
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
