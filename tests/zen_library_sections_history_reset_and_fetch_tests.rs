// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#resetAndFetch()` —
// `src/zen/library/sections/ZenLibraryHistorySection.mjs:359`
// (Q1605 — size 5): the history-section reset-and-fetch routine —
// TOTAL limit reset to PAGE_SIZE + TOTAL exhausted reset + ONE
// fetch dispatch. CALLED BY the search-changed handler (Q1602 —
// same batch) and the filters-changed handler (Q1603 — a later
// unit; recorded). Citation: ZenLibraryHistorySection.mjs:359 —
// the queue row Q1605 (own line, exact, no range).
// Pins from probe b189_probe.js P4/IO/Purity/D1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::history::{
    on_search_changed, reset_and_fetch, HistoryResetState,
};
use std::cell::Cell;

/// The IN-TEST reference literal — pinned EXACTLY (independent of
/// the port's constant; the original `PAGE_SIZE` is 100 —
/// ZenLibrarySearchSection.mjs:10).
const PAGE_SIZE_LITERAL: usize = 100;

/// The IN-TEST reference — an independent model of the observed
/// routine: the reset pair lands on the literal pair; one fetch.
fn ref_reset_and_fetch(fetches: &Cell<usize>) -> HistoryResetState {
    fetches.set(fetches.get() + 1);
    HistoryResetState {
        limit: PAGE_SIZE_LITERAL,
        exhausted: false,
    }
}

#[test]
fn unit_reset_target_is_page_size_literal() {
    // L1: the port resets TO the ported constant — which equals
    // the exact original literal (100, ZenLibrarySearchSection
    // .mjs:10 — the original history imports it, :8).
    use rewritten_rust::zen::library::sections::search::PAGE_SIZE;
    assert_eq!(PAGE_SIZE, PAGE_SIZE_LITERAL);
}

#[test]
fn unit_limit_total_reset() {
    // P4: from an INCREMENTED limit back to the page size — TOTAL
    // reset (NOT the scrolled-to-end increment), one fetch.
    let fetches = Cell::new(0usize);
    let bump = || fetches.set(fetches.get() + 1);
    let next = reset_and_fetch(
        HistoryResetState {
            limit: 300,
            exhausted: false,
        },
        &bump,
    );
    assert_eq!(next.limit, PAGE_SIZE_LITERAL);
    assert_eq!(fetches.get(), 1);
}

#[test]
fn unit_exhausted_total_reset() {
    // P4: exhausted true→false — TOTAL reset (the flag gates the
    // scrolled-to-end sibling; the reset always clears it).
    let fetches = Cell::new(0usize);
    let bump = || fetches.set(fetches.get() + 1);
    let next = reset_and_fetch(
        HistoryResetState {
            limit: 0,
            exhausted: true,
        },
        &bump,
    );
    assert_eq!(next.exhausted, false);
    assert_eq!(next.limit, PAGE_SIZE_LITERAL);
    assert_eq!(fetches.get(), 1);
}

#[test]
fn unit_idempotent_edges() {
    // P4 idempotence: already-at-page-size + not-exhausted — the
    // same outcome (probe P4-idempotent).
    let fetches = Cell::new(0usize);
    let bump = || fetches.set(fetches.get() + 1);
    let next = reset_and_fetch(
        HistoryResetState {
            limit: 100,
            exhausted: false,
        },
        &bump,
    );
    assert_eq!(next.limit, PAGE_SIZE_LITERAL);
    assert_eq!(next.exhausted, false);
    assert_eq!(fetches.get(), 1);
}

#[test]
fn unit_fetch_dispatch_once() {
    // P4: EXACTLY ONE fetch dispatch per reset (the `#fetch`
    // member — Q1610, its own unit — is the injected seam).
    let fetches = Cell::new(0usize);
    let bump = || fetches.set(fetches.get() + 1);
    let _ = reset_and_fetch(
        HistoryResetState {
            limit: 7,
            exhausted: true,
        },
        &bump,
    );
    assert_eq!(fetches.get(), 1);
}

#[test]
fn unit_reference_equivalence() {
    // The port's (limit, exhausted, fetches) triple equals the
    // IN-TEST reference's for a grid of incoming states.
    for (limit, exhausted) in [
        (0usize, true),
        (7, false),
        (100, true),
        (300, false),
        (1000, true),
    ] {
        let port_fetches = Cell::new(0usize);
        let ref_fetches = Cell::new(0usize);
        let bump = || port_fetches.set(port_fetches.get() + 1);
        let port = reset_and_fetch(HistoryResetState { limit, exhausted }, &bump);
        let reference = ref_reset_and_fetch(&ref_fetches);
        assert_eq!(port, reference);
        assert_eq!(port_fetches.get(), ref_fetches.get());
    }
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds from a varied incoming state — the
    // answer is ALWAYS the literal pair + one fetch (the port
    // holds no state).
    let fetches = Cell::new(0usize);
    for i in 0..1000 {
        let bump = || fetches.set(fetches.get() + 1);
        let next = reset_and_fetch(
            HistoryResetState {
                limit: i,
                exhausted: i % 2 == 0,
            },
            &bump,
        );
        assert_eq!(next.limit, PAGE_SIZE_LITERAL);
        assert_eq!(next.exhausted, false);
        assert_eq!(fetches.get(), i as usize + 1);
    }
}

#[test]
fn unit_input_slot_untouched() {
    // D1: the incoming slot is a Copy carrier — the port returns
    // a NEW state; the original values stay UNTOUCHED (probe D1).
    let state = HistoryResetState {
        limit: 300,
        exhausted: true,
    };
    let fetches = Cell::new(0usize);
    let bump = || fetches.set(fetches.get() + 1);
    let next = reset_and_fetch(state, &bump);
    assert_eq!(state.limit, 300);
    assert_eq!(state.exhausted, true);
    assert_eq!(next.limit, PAGE_SIZE_LITERAL);
    assert_eq!(next.exhausted, false);
    assert_eq!(fetches.get(), 1);
}

#[test]
fn unit_integration_with_search_changed() {
    // IO (probe): the FULL chain from the search-changed handler
    // (Q1602 — same batch) through the reset routine into the
    // fetch stub.
    let state = Cell::new(HistoryResetState {
        limit: 250,
        exhausted: true,
    });
    let fetches = Cell::new(0usize);
    let delegate = || {
        let current = state.get();
        state.set(reset_and_fetch(current, &|| {
            fetches.set(fetches.get() + 1);
        }));
    };
    on_search_changed(&delegate);
    assert_eq!(state.get().limit, 100);
    assert_eq!(state.get().exhausted, false);
    assert_eq!(fetches.get(), 1);
}

#[test]
fn unit_family_interleaving_never_crosses() {
    // P-T2: adversarial interleaving with the section's OTHER
    // member (the early-batch scrolled-to-end sibling — full-path
    // call, the B174/B175 precedent) — the reset answers and the
    // fetch count stay independent (no cross-talk).
    use rewritten_rust::zen::library::sections::history as sib;
    let fetches = Cell::new(0usize);
    for i in 0..100 {
        let bump = || fetches.set(fetches.get() + 1);
        let next = reset_and_fetch(
            sib::HistoryResetState {
                limit: i,
                exhausted: i % 2 == 0,
            },
            &bump,
        );
        assert_eq!(next.limit, PAGE_SIZE_LITERAL);
        assert_eq!(next.exhausted, false);
        // the sibling: early-batch scrolled-to-end semantics —
        // exhausted-or-no-query keeps, else saturating-add.
        let sibling = sib::history_on_list_scrolled_to_end(i % 2 == 0, true, i, 100);
        let expected = if i % 2 == 0 {
            (i, false)
        } else {
            (i.saturating_add(100), true)
        };
        assert_eq!(sibling, expected);
        assert_eq!(fetches.get(), i as usize + 1);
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
    let _ = reset_and_fetch(
        HistoryResetState {
            limit: 1,
            exhausted: false,
        },
        &|| ran.set(true),
    );
    assert!(ran.get());
}
