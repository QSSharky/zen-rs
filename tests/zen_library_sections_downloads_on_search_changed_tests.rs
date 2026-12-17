// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onSearchChanged()` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:126`
// (Q1534 — size 4): the download-list-section search-changed
// handler — TOTAL limit reset to PAGE_SIZE THEN ONE render-schedule
// dispatch. Citation: ZenLibraryDownloadsSection.mjs:126 — the
// queue row Q1534 (own line, exact, no range). Siblings (name-only
// — the B169 audit lesson): the boosts/space-routing twins
// (Q1513/Q1685), the history delegation (Q1602), the base empty
// hook (Q1661) — their own binaries; the scrolled-to-end sibling
// (early batch — its own port) contrasts semantics.
// Pins from probe b189_probe.js P2/Purity/AS/D1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::downloads::{on_search_changed, DownloadsLimitState};
use rewritten_rust::zen::library::sections::search::PAGE_SIZE;
use std::cell::Cell;

/// The IN-TEST reference literal — pinned EXACTLY (independent of
/// the port's constant; the original `PAGE_SIZE` is 100 —
/// ZenLibrarySearchSection.mjs:10).
const PAGE_SIZE_LITERAL: usize = 100;

/// The IN-TEST reference — an independent model of the observed
/// handler: the limit ALWAYS lands on the page-size literal
/// (unconditional reset), one dispatch.
fn ref_handler(incoming: usize, dispatches: &Cell<usize>) -> usize {
    let _ = incoming; // the reference resets UNCONDITIONALLY
    dispatches.set(dispatches.get() + 1);
    PAGE_SIZE_LITERAL
}

#[test]
fn unit_reset_target_is_page_size_literal() {
    // L1: the port resets TO the ported constant — which equals
    // the exact original literal (100, ZenLibrarySearchSection
    // .mjs:10 — the original downloads imports it, :8).
    assert_eq!(PAGE_SIZE, PAGE_SIZE_LITERAL);
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    let next = on_search_changed(DownloadsLimitState { limit: 7 }, &bump);
    assert_eq!(next.limit, PAGE_SIZE);
    assert_eq!(dispatches.get(), 1);
}

#[test]
fn unit_total_reset_from_incremented() {
    // P2: from an INCREMENTED limit (the scrolled-to-end sibling
    // adds pages) back to the page size — TOTAL reset, NOT
    // increment (probe AS contrast).
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    let next = on_search_changed(DownloadsLimitState { limit: 300 }, &bump);
    assert_eq!(next.limit, PAGE_SIZE_LITERAL);
    assert_eq!(dispatches.get(), 1);
}

#[test]
fn unit_from_init_and_zero_edges() {
    // P2 edges: the init value (:72 — already the page size)
    // stays; zero resets up.
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    assert_eq!(
        on_search_changed(DownloadsLimitState { limit: 100 }, &bump).limit,
        100
    );
    assert_eq!(
        on_search_changed(DownloadsLimitState { limit: 0 }, &bump).limit,
        100
    );
    assert_eq!(dispatches.get(), 2);
}

#[test]
fn unit_one_dispatch_per_call() {
    // P2: EXACTLY ONE render-schedule dispatch per search change.
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    on_search_changed(DownloadsLimitState { limit: 5 }, &bump);
    assert_eq!(dispatches.get(), 1);
}

#[test]
fn unit_reference_equivalence() {
    // The port's (limit, dispatch) pair equals the IN-TEST
    // reference's for a grid of incoming limits.
    for incoming in [0usize, 7, 100, 300, 1000] {
        let port_dispatches = Cell::new(0usize);
        let ref_dispatches = Cell::new(0usize);
        let bump = || port_dispatches.set(port_dispatches.get() + 1);
        let port = on_search_changed(DownloadsLimitState { limit: incoming }, &bump);
        let reference = ref_handler(incoming, &ref_dispatches);
        assert_eq!(port.limit, reference);
        assert_eq!(port_dispatches.get(), ref_dispatches.get());
        assert_eq!(port_dispatches.get(), 1);
    }
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds from a varied incoming limit — the
    // answer is ALWAYS the page-size reset + one dispatch (the
    // port holds no state).
    let dispatches = Cell::new(0usize);
    for i in 0..1000 {
        let bump = || dispatches.set(dispatches.get() + 1);
        let next = on_search_changed(DownloadsLimitState { limit: i }, &bump);
        assert_eq!(next.limit, PAGE_SIZE_LITERAL);
        assert_eq!(dispatches.get(), i as usize + 1);
    }
}

#[test]
fn unit_input_slot_untouched() {
    // D1: the incoming slot is a Copy carrier — the port returns
    // a NEW state; the original value stays UNTOUCHED (probe D1).
    let state = DownloadsLimitState { limit: 300 };
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    let next = on_search_changed(state, &bump);
    assert_eq!(state.limit, 300);
    assert_eq!(next.limit, PAGE_SIZE_LITERAL);
    assert_eq!(dispatches.get(), 1);
}

#[test]
fn unit_family_interleaving_never_crosses() {
    // P-T2: adversarial interleaving with the section's OTHER
    // member (full-path sibling calls — the B174/B175 precedent) —
    // the reset answer and the dispatch count stay independent
    // (no cross-talk).
    use rewritten_rust::zen::library::sections::downloads as sib;
    let dispatches = Cell::new(0usize);
    for i in 0..100 {
        let bump = || dispatches.set(dispatches.get() + 1);
        let next = on_search_changed(sib::DownloadsLimitState { limit: i }, &bump);
        let flip = sib::on_download_batch_starting(sib::DownloadsBatchState {
            in_batch: i % 2 == 0,
        });
        assert_eq!(next.limit, PAGE_SIZE_LITERAL);
        assert!(flip.in_batch);
        assert_eq!(dispatches.get(), i as usize + 1);
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the seam closure receives NOTHING (the
    // zero-argument `&dyn Fn()` shape is the pin: if the port grew
    // a seam argument, the zero-argument closure below would not
    // compile); the state carrier is plain data. No DOM, no FFI
    // beyond the single injected dispatch, no panic.
    let ran = Cell::new(false);
    on_search_changed(DownloadsLimitState { limit: 1 }, &|| ran.set(true));
    assert!(ran.get());
}
