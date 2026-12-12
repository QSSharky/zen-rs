// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::sections::{
    downloads_on_list_scrolled_to_end, history_on_list_scrolled_to_end, on_list_scrolled_to_end,
    SectionHookDisposition, PAGE_SIZE,
};

fn reference_downloads_scrolled(
    visible_count: usize,
    limit: usize,
    page_size: usize,
) -> (usize, bool) {
    // Independent test reference for ZenLibraryDownloadsSection.mjs:136-142:
    // strict `<` guard on visible vs limit, then limit += PAGE_SIZE and
    // requestUpdate(). Branch structure re-derived from the observation.
    if visible_count < limit {
        (limit, false)
    } else {
        (limit + page_size, true)
    }
}

fn reference_history_scrolled(
    exhausted: bool,
    has_places_query: bool,
    limit: usize,
    page_size: usize,
) -> (usize, bool) {
    // Independent test reference for ZenLibraryHistorySection.mjs:351-357:
    // blocked when exhausted OR no places query; else limit += PAGE_SIZE and
    // fetch requested.
    if exhausted || !has_places_query {
        (limit, false)
    } else {
        (limit + page_size, true)
    }
}

#[test]
fn unit_base_hook_and_page_size() {
    // Base-class empty hook (ZenLibrarySearchSection.mjs:79).
    assert_eq!(
        on_list_scrolled_to_end(),
        SectionHookDisposition::NoBaseBehavior
    );
    // PAGE_SIZE observed at ZenLibrarySearchSection.mjs:10.
    assert_eq!(PAGE_SIZE, 100);
}

#[test]
fn unit_downloads_growth_and_guard() {
    // Guard: visible below limit -> no growth, no update request.
    assert_eq!(
        downloads_on_list_scrolled_to_end(10, 100, 100),
        (100, false)
    );
    // Boundary: visible == limit -> grows (strict `<` in original).
    assert_eq!(
        downloads_on_list_scrolled_to_end(100, 100, 100),
        (200, true)
    );
    // Above limit also grows.
    assert_eq!(
        downloads_on_list_scrolled_to_end(150, 100, 100),
        (200, true)
    );
    // Empty list, limit 0: 0 < 0 is false -> grows to one page.
    assert_eq!(
        downloads_on_list_scrolled_to_end(0, 0, PAGE_SIZE),
        (PAGE_SIZE, true)
    );
}

#[test]
fn unit_history_guards_exhausted_and_query() {
    // Blocked when exhausted.
    assert_eq!(
        history_on_list_scrolled_to_end(true, true, 100, 100),
        (100, false)
    );
    // Blocked when no places query.
    assert_eq!(
        history_on_list_scrolled_to_end(false, false, 100, 100),
        (100, false)
    );
    // Blocked by both guards.
    assert_eq!(
        history_on_list_scrolled_to_end(true, false, 50, 100),
        (50, false)
    );
    // Active: grows by one page and requests fetch.
    assert_eq!(
        history_on_list_scrolled_to_end(false, true, 100, 100),
        (200, true)
    );
}

#[test]
fn edge_zero_page_size_and_saturating_limit() {
    // page_size = 0: limit unchanged but the update/fetch flag stays true
    // (original calls requestUpdate()/`#fetch()` unconditionally after the guard).
    assert_eq!(downloads_on_list_scrolled_to_end(100, 100, 0), (100, true));
    assert_eq!(
        history_on_list_scrolled_to_end(false, true, 100, 0),
        (100, true)
    );
    // Saturating growth: panic-free at usize::MAX (recorded defensive
    // divergence from JS unbounded number growth).
    assert_eq!(
        downloads_on_list_scrolled_to_end(usize::MAX, usize::MAX, PAGE_SIZE),
        (usize::MAX, true)
    );
    assert_eq!(
        history_on_list_scrolled_to_end(false, true, usize::MAX, PAGE_SIZE),
        (usize::MAX, true)
    );
}

#[test]
fn behavioral_equivalence_matches_independent_references() {
    for visible in [0usize, 5, 99, 100, 101, 250] {
        for limit in [0usize, 1, 50, 100, 200] {
            assert_eq!(
                downloads_on_list_scrolled_to_end(visible, limit, PAGE_SIZE),
                reference_downloads_scrolled(visible, limit, PAGE_SIZE),
                "downloads mismatch ({visible}, {limit})"
            );
            assert_eq!(
                history_on_list_scrolled_to_end(false, true, limit, PAGE_SIZE),
                reference_history_scrolled(false, true, limit, PAGE_SIZE),
                "history mismatch ({limit})"
            );
        }
    }
    for exhausted in [true, false] {
        for query in [true, false] {
            for limit in [0usize, 100, 199] {
                assert_eq!(
                    history_on_list_scrolled_to_end(exhausted, query, limit, PAGE_SIZE),
                    reference_history_scrolled(exhausted, query, limit, PAGE_SIZE),
                    "history mismatch ({exhausted}, {query}, {limit})"
                );
            }
        }
    }
}

#[test]
fn security_usize_only_domain_no_dom_no_panic() {
    // usize/bool-only domain: `<script>alert(1)</script>`, `javascript:alert(1)`,
    // `; rm -rf /` are not representable as inputs (type-level guarantee);
    // requestUpdate()/`#fetch()` modeled as flags only — no DOM, no lit-html,
    // no Places DB, no state mutation; hostile extremes stay panic-free.
    assert_eq!(downloads_on_list_scrolled_to_end(0, 0, 0), (0, true));
    assert_eq!(
        history_on_list_scrolled_to_end(false, true, 0, 0),
        (0, true)
    );
    assert_eq!(
        downloads_on_list_scrolled_to_end(usize::MAX, 0, usize::MAX),
        (usize::MAX, true)
    );
    assert_eq!(
        on_list_scrolled_to_end(),
        SectionHookDisposition::NoBaseBehavior
    );
}
