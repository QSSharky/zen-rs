// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B363 (2026-12-20): backs queue Q2244 onPaneShown — original
// src/zen/settings/sections/ZenSettingsLinks.mjs:45. Ground
// truth: probe b363_probe.js 18/18 (pins P1-P8). The row-click
// sibling (Q1516) is name-only (the B348 self-citation
// discipline). The ShortcutsSection sister (Q2260) stays
// name-only (the queue-head canonical precedent, B361).
#![forbid(unsafe_code)]

use rewritten_rust::zen::settings::links_ops::on_pane_shown;

#[test]
fn unit_match_fires() {
    // P1 — the matching id "links" fires the update (:46-47).
    let updates = std::cell::Cell::new(0u32);
    on_pane_shown("links", || updates.set(updates.get() + 1));
    assert_eq!(updates.get(), 1);
}

#[test]
fn unit_other_silent() {
    // P2 — the other id: silent (:46 — the == guard).
    let updates = std::cell::Cell::new(0u32);
    on_pane_shown("shortcuts", || updates.set(updates.get() + 1));
    assert_eq!(updates.get(), 0);
}

#[test]
fn edge_empty_silent() {
    // P3 — the empty pane: silent.
    let updates = std::cell::Cell::new(0u32);
    on_pane_shown("", || updates.set(updates.get() + 1));
    assert_eq!(updates.get(), 0);
}

#[test]
fn behavioral_case_sensitive() {
    // P4 — CASE sensitivity: "Links"/"LINKS" stay silent (the
    // == comparison on strings is case-SENSITIVE).
    let updates = std::cell::Cell::new(0u32);
    on_pane_shown("Links", || updates.set(updates.get() + 1));
    on_pane_shown("LINKS", || updates.set(updates.get() + 1));
    assert_eq!(updates.get(), 0);
}

#[test]
fn behavioral_no_trim() {
    // P5 — NO trim: whitespace-padded ids stay silent.
    let updates = std::cell::Cell::new(0u32);
    on_pane_shown(" links", || updates.set(updates.get() + 1));
    on_pane_shown("links ", || updates.set(updates.get() + 1));
    on_pane_shown("\nlinks", || updates.set(updates.get() + 1));
    assert_eq!(updates.get(), 0);
}

#[test]
fn behavioral_exact_equality() {
    // P6 — NO contains: superstring/subsegment ids stay silent
    // (EXACT equality, :46).
    let updates = std::cell::Cell::new(0u32);
    on_pane_shown("links-panel", || updates.set(updates.get() + 1));
    on_pane_shown("mylinks", || updates.set(updates.get() + 1));
    on_pane_shown("lin", || updates.set(updates.get() + 1));
    assert_eq!(updates.get(), 0);
}

#[test]
fn behavioral_single_call() {
    // P7 — exactly ONE call per matching invocation (the seam
    // never doubles within one call).
    let updates = std::cell::Cell::new(0u32);
    on_pane_shown("links", || updates.set(updates.get() + 1));
    assert_eq!(updates.get(), 1);
}

#[test]
fn behavioral_sequence_stateless() {
    // P8 — the sequence links -> other -> links: each call
    // decides on its own pane (no state).
    let updates = std::cell::Cell::new(0u32);
    on_pane_shown("links", || updates.set(updates.get() + 1));
    on_pane_shown("history", || updates.set(updates.get() + 1));
    on_pane_shown("links", || updates.set(updates.get() + 1));
    assert_eq!(updates.get(), 2);
}

#[test]
fn behavioral_repeated_match_linear() {
    // Contract-derived (stricter than the probe) — repeated
    // matches are LINEAR: three consecutive "links" calls
    // answer three updates (no dedup, no state collapse).
    let updates = std::cell::Cell::new(0u32);
    for _ in 0..3 {
        on_pane_shown("links", || updates.set(updates.get() + 1));
    }
    assert_eq!(updates.get(), 3);
}
