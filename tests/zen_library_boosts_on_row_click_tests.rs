// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B363 (2026-12-20): backs queue Q1516 onRowClick — original
// src/zen/library/sections/ZenLibraryBoostsSection.mjs:100. Ground
// truth: probe b363_probe.js 18/18 (pins R1-R8). The pane
// sibling (Q2244) is name-only (the B348 self-citation
// discipline). The DownloadsSection sister (Q1564) stays
// name-only (the queue-head canonical precedent, B361).
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::sections::boosts::on_row_click;

#[test]
fn behavioral_enabled_leg() {
    // R1 — the enabled leg: edit fires, toggle stays silent
    // (:101-102).
    let edits = std::cell::Cell::new(0u32);
    let toggles = std::cell::Cell::new(0u32);
    on_row_click(
        true,
        "row-1",
        |_| edits.set(edits.get() + 1),
        || toggles.set(toggles.get() + 1),
    );
    assert_eq!((edits.get(), toggles.get()), (1, 0));
}

#[test]
fn behavioral_else_leg() {
    // R2 — the else leg: toggle fires, edit stays silent
    // (:103-104).
    let edits = std::cell::Cell::new(0u32);
    let toggles = std::cell::Cell::new(0u32);
    on_row_click(
        false,
        "row-1",
        |_| edits.set(edits.get() + 1),
        || toggles.set(toggles.get() + 1),
    );
    assert_eq!((edits.get(), toggles.get()), (0, 1));
}

#[test]
fn behavioral_row_identity() {
    // R3 — the row passthrough: edit receives the EXACT row
    // value (identity — no wrapping, no coercion; :102).
    let received = std::cell::Cell::new(0u64);
    on_row_click(true, 7u64, |r| received.set(r), || {});
    assert_eq!(received.get(), 7);
}

#[test]
fn behavioral_single_branch() {
    // R4 — exactly one branch per call (the JS if/else never
    // doubles — :101-105).
    let calls = std::cell::Cell::new(0u32);
    for enabled in [true, false] {
        on_row_click(
            enabled,
            "r",
            |_| calls.set(calls.get() + 1),
            || calls.set(calls.get() + 1),
        );
    }
    assert_eq!(calls.get(), 2);
}

#[test]
fn behavioral_sequence_independence() {
    // R5 — the sequence enabled -> disabled -> enabled stays
    // independent (no shared state between calls).
    let edits = std::cell::Cell::new(0u32);
    let toggles = std::cell::Cell::new(0u32);
    on_row_click(
        true,
        "a",
        |_| edits.set(edits.get() + 1),
        || toggles.set(toggles.get() + 1),
    );
    on_row_click(
        false,
        "b",
        |_| edits.set(edits.get() + 1),
        || toggles.set(toggles.get() + 1),
    );
    on_row_click(
        true,
        "c",
        |_| edits.set(edits.get() + 1),
        || toggles.set(toggles.get() + 1),
    );
    assert_eq!((edits.get(), toggles.get()), (2, 1));
}

#[test]
fn purity_deterministic() {
    // R6 — purity: identical inputs, identical branch counts (x2).
    let run = |enabled: bool| {
        let edits = std::cell::Cell::new(0u32);
        let toggles = std::cell::Cell::new(0u32);
        on_row_click(
            enabled,
            "x",
            |_| edits.set(edits.get() + 1),
            || toggles.set(toggles.get() + 1),
        );
        (edits.get(), toggles.get())
    };
    assert_eq!(run(true), (1, 0));
    assert_eq!(run(true), run(true));
}

#[test]
fn behavioral_toggle_drops_row() {
    // R7 — the toggle leg DROPS the row: the original
    // #toggle(boost) reads NO row (:96-99) — the seam signature
    // FnOnce() carries no argument (compile-time pin).
    let fired = std::cell::Cell::new(false);
    on_row_click(false, "row-9", |_| {}, || fired.set(true));
    assert!(fired.get());
}

#[test]
fn behavioral_row_ungated() {
    // R8 — the row never gates the branch (only enabled does,
    // :101): falsy rows still fire the enabled leg.
    let edits = std::cell::Cell::new(0u32);
    on_row_click(true, "", |_| edits.set(edits.get() + 1), || {});
    on_row_click(true, 0u64, |_| edits.set(edits.get() + 1), || {});
    assert_eq!(edits.get(), 2);
}

#[test]
fn behavioral_generic_types() {
    // Contract-derived (stricter than the probe) — the row seam
    // is GENERIC: &str, u64 and a local struct all ride through
    // unchanged (:102 passes the row verbatim to edit).
    #[derive(Debug, PartialEq)]
    struct Row {
        id: u32,
    }
    let a = std::cell::Cell::new(0u32);
    on_row_click(true, "s", |r: &str| a.set(r.len() as u32), || {});
    let b = std::cell::Cell::new(0u32);
    on_row_click(true, 9u32, |r: u32| b.set(r), || {});
    let c = std::cell::Cell::new(0u32);
    on_row_click(true, Row { id: 5 }, |r: Row| c.set(r.id), || {});
    assert_eq!((a.get(), b.get(), c.get()), (1, 9, 5));
}
