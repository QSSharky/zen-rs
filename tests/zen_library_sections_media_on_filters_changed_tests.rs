// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onFiltersChanged()` —
// `src/zen/library/sections/ZenLibraryMediaSection.mjs:128`
// (Q1633 — size 3): the media-section filters-changed handler — ONE
// render-schedule dispatch per filters change (`requestUpdate` —
// MozLitElement base, host-side seam), NO return value. Citation:
// ZenLibraryMediaSection.mjs:128 — the queue row Q1633 (own line,
// exact, no range). SHAPE-TWIN of the boosts search-changed handler
// (Q1513 — dispatch-only). FAMILY: the on_filters_changed collision
// set — the base empty hook (Q1662 — search.rs), the downloads
// limit-reset variant (Q1535 — B190), the history complex override
// (Q1603 — recorded). Pins from probe b191_probe.js P3/Purity (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::media::on_filters_changed;
use std::cell::Cell;

/// The IN-TEST reference — an independent dispatch-counter model.
fn ref_handler(dispatches: &Cell<usize>) {
    dispatches.set(dispatches.get() + 1);
}

#[test]
fn unit_one_dispatch_per_call() {
    // P3: EXACTLY ONE render-schedule dispatch per call.
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    on_filters_changed(&bump);
    assert_eq!(dispatches.get(), 1);
}

#[test]
fn unit_no_return_value() {
    // D2 (the B177 precedent): the JS expression evaluates to
    // undefined — the port returns `()` (the type-level pin).
    let r: () = on_filters_changed(&|| {});
    let _ = r;
}

#[test]
fn unit_dispatch_tracks_calls() {
    // Per-call, NOT per-section — the count tracks every call.
    let dispatches = Cell::new(0usize);
    for _ in 0..100 {
        let bump = || dispatches.set(dispatches.get() + 1);
        on_filters_changed(&bump);
    }
    assert_eq!(dispatches.get(), 100);
}

#[test]
fn unit_reference_equivalence() {
    // The port's dispatch count equals the IN-TEST reference's.
    let port = Cell::new(0usize);
    let reference = Cell::new(0usize);
    for _ in 0..50 {
        let bump = || port.set(port.get() + 1);
        on_filters_changed(&bump);
        ref_handler(&reference);
    }
    assert_eq!(port.get(), reference.get());
    assert_eq!(port.get(), 50);
}

#[test]
fn unit_family_shape_twin_boosts() {
    // SHAPE-TWIN (Q1513 — the boosts search-changed handler,
    // full-path sibling — the B174/B175 precedent): the dispatch-
    // only shape behaves identically (same dispatch count, both
    // directions).
    let media = Cell::new(0usize);
    let boosts = Cell::new(0usize);
    for _ in 0..10 {
        let bump_a = || media.set(media.get() + 1);
        let bump_b = || boosts.set(boosts.get() + 1);
        on_filters_changed(&bump_a);
        rewritten_rust::zen::library::sections::boosts::on_search_changed(&bump_b);
    }
    assert_eq!(media.get(), boosts.get());
    assert_eq!(media.get(), 10);
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the count tracks calls exactly (the
    // port holds no state, no ordering dependence).
    let dispatches = Cell::new(0usize);
    for i in 0..1000 {
        let bump = || dispatches.set(dispatches.get() + 1);
        on_filters_changed(&bump);
        assert_eq!(dispatches.get(), i as usize + 1);
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port takes ONLY the seam closure — no data
    // path exists; the closure receives NOTHING (the `&dyn Fn()`
    // shape is the pin). No DOM, no FFI beyond the single injected
    // dispatch, no panic.
    let ran = Cell::new(false);
    on_filters_changed(&|| ran.set(true));
    assert!(ran.get());
}
