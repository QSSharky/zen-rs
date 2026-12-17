// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onFiltersChanged()` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:131`
// (Q1535 — size 4): the download-list-section filters-changed
// handler — `#limit` TOTAL reset to PAGE_SIZE + ONE render-schedule
// dispatch (`requestUpdate` — MozLitElement base, host-side seam).
// Citation: ZenLibraryDownloadsSection.mjs:131 — the queue row Q1535
// (own line, exact, no range). EXACT BODY-TWIN of the
// search-changed handler (Q1534 — zen_library_sections_downloads_on_
// search_changed_tests.rs; probe L1-twin). Siblings (name-only — the
// B169 audit lesson): the base empty hook (Q1662 —
// zen_library_on_filters_changed_tests.rs), the media dispatch-only
// twin (Q1633) and the history complex override (Q1603) — their own
// binaries. Pins from probe b190_probe.js L1/L1-twin/Purity (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::downloads::{on_filters_changed, DownloadsLimitState};
use std::cell::Cell;

/// The IN-TEST reference — an independent reset-and-dispatch model
/// (the literal 100 is written HERE, not imported — the B035
/// independent-reference convention).
fn ref_handler(limit: usize, dispatches: &Cell<usize>) -> usize {
    dispatches.set(dispatches.get() + 1);
    let _ = limit;
    100
}

#[test]
fn unit_limit_total_reset() {
    // L1: from ANY limit — including an incremented one — back to
    // 100 (TOTAL reset, NOT an increment).
    for from in [0usize, 1, 50, 100, 250, 999999] {
        let dispatches = Cell::new(0usize);
        let bump = || dispatches.set(dispatches.get() + 1);
        let out = on_filters_changed(DownloadsLimitState { limit: from }, &bump);
        assert_eq!(out.limit, 100, "reset from {from}");
        assert_eq!(dispatches.get(), 1, "one dispatch from {from}");
    }
}

#[test]
fn unit_one_dispatch_per_call() {
    // L1: EXACTLY ONE render-schedule dispatch per call.
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    on_filters_changed(DownloadsLimitState { limit: 250 }, &bump);
    assert_eq!(dispatches.get(), 1);
}

#[test]
fn unit_reference_equivalence() {
    // The port's limit + dispatch count equal the IN-TEST
    // reference's.
    let port = Cell::new(0usize);
    let reference = Cell::new(0usize);
    for limit in [0usize, 250, 1000] {
        let bump = || port.set(port.get() + 1);
        let out = on_filters_changed(DownloadsLimitState { limit }, &bump);
        let expected = ref_handler(limit, &reference);
        assert_eq!(out.limit, expected);
    }
    assert_eq!(port.get(), reference.get());
    assert_eq!(port.get(), 3);
}

#[test]
fn unit_input_untouched_d1() {
    // D1 (probe P1): the incoming slot is NOT mutated — the answer
    // is a NEW state (the B177 precedent).
    let input = DownloadsLimitState { limit: 250 };
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    let out = on_filters_changed(input, &bump);
    assert_eq!(input.limit, 250, "input untouched");
    assert_eq!(out.limit, 100, "answer is new");
}

#[test]
fn unit_literal_page_size() {
    // The reset target is the literal 100 (search::PAGE_SIZE — the
    // original imports it, :8; the B189 constant pin).
    assert_eq!(
        rewritten_rust::zen::library::sections::search::PAGE_SIZE,
        100
    );
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    let out = on_filters_changed(DownloadsLimitState { limit: 0 }, &bump);
    assert_eq!(out.limit, 100);
}

#[test]
fn unit_family_twin_search_changed_identical() {
    // L1-twin (probe): the EXACT BODY-TWIN (Q1534 on_search_changed
    // — full-path sibling, the B174/B175 precedent) behaves
    // identically from the same input.
    for from in [0usize, 250] {
        let d_a = Cell::new(0usize);
        let d_b = Cell::new(0usize);
        let bump_a = || d_a.set(d_a.get() + 1);
        let bump_b = || d_b.set(d_b.get() + 1);
        let a = on_filters_changed(DownloadsLimitState { limit: from }, &bump_a);
        let b = rewritten_rust::zen::library::sections::downloads::on_search_changed(
            DownloadsLimitState { limit: from },
            &bump_b,
        );
        assert_eq!(a.limit, b.limit, "twin limit from {from}");
        assert_eq!(d_a.get(), d_b.get(), "twin dispatch from {from}");
    }
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the reset and the dispatch count are
    // exact every round (the port holds no state).
    let dispatches = Cell::new(0usize);
    for i in 0..1000 {
        let bump = || dispatches.set(dispatches.get() + 1);
        let out = on_filters_changed(DownloadsLimitState { limit: 250 }, &bump);
        assert_eq!(out.limit, 100);
        assert_eq!(dispatches.get(), i as usize + 1);
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the seam closure receives NOTHING (the `&dyn Fn()`
    // shape is the pin: a data argument would not compile). No DOM,
    // no FFI beyond the single injected dispatch, no panic.
    let ran = Cell::new(false);
    on_filters_changed(DownloadsLimitState { limit: 0 }, &|| ran.set(true));
    assert!(ran.get());
}
