// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#clearSessionData()` —
// `src/zen/urlbar/ZenUrlbarController.mjs:182-186` (Q3125 — size 4, easy):
// the controller's private two-assignment clear (`this.prevUrlbarLabel =
// null;` / `this.lastSearch = "";`). The B348 port recorded the CALL-SITE
// seam only (urlbar_close.rs:109 `clear_session_data_called` + module-doc
// "queue Q3125 NOT_STARTED"); this batch ports the SEMANTICS the seam
// points at. Carrier `UrlbarSessionData` models ONLY the two fields the
// function touches — the rest of the controller state is host-side
// (X4 pins the boundary). Pins from probe b269_probe.js X1-X5 (Node
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::urlbar::urlbar_close::{clear_session_data, UrlbarSessionData};

fn data(label: Option<&str>, search: &str) -> UrlbarSessionData {
    UrlbarSessionData {
        prev_urlbar_label: label.map(str::to_string),
        last_search: search.to_string(),
    }
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_x1_label_and_search_cleared() {
    // X1: the two assignments — Some(label) -> None, "query" -> "".
    let mut d = data(Some("label"), "query");
    clear_session_data(&mut d);
    assert_eq!(d.prev_urlbar_label, None);
    assert_eq!(d.last_search, String::new());
}

#[test]
fn unit_x2_already_empty_unchanged() {
    // X2: None/"" in -> None/"" out — the assignments are UNCONDITIONAL
    // (idempotent; no guard leg in the oracle).
    let mut d = data(None, "");
    clear_session_data(&mut d);
    assert_eq!(d.prev_urlbar_label, None);
    assert_eq!(d.last_search, String::new());
}

#[test]
fn edge_x3_empty_label_becomes_none() {
    // X3 (QUIRK PIN): Some("") is NOT None — the assignment OVERWRITES
    // any prior value with null regardless (no falsy-check leg).
    let mut d = data(Some(""), "x");
    clear_session_data(&mut d);
    assert_eq!(d.prev_urlbar_label, None);
    assert_eq!(d.last_search, String::new());
}

#[test]
fn unit_x4_scope_is_exactly_two_fields() {
    // X4: the function touches ONLY prevUrlbarLabel/lastSearch — the
    // carrier models exactly those two; everything else on the JS
    // controller (the `other: 1` golden leg) is host-side and OUT of
    // scope (recorded boundary, not a missed leg).
    let mut d = data(Some("l"), "q");
    clear_session_data(&mut d);
    assert_eq!(d.prev_urlbar_label, None);
    assert_eq!(d.last_search, String::new());
}

#[test]
fn edge_x5_null_label_stays_null() {
    // X5: None stays None (null assigned over null); the non-empty
    // search still clears.
    let mut d = data(None, "keep");
    clear_session_data(&mut d);
    assert_eq!(d.prev_urlbar_label, None);
    assert_eq!(d.last_search, String::new());
}

#[test]
fn unit_x6_long_values_cleared_without_cap() {
    // X6: no length cap / transformation leg — long values are
    // overwritten verbatim-to-null/empty like any other.
    let long_label = "l".repeat(500);
    let long_search = "s".repeat(500);
    let mut d = data(Some(&long_label), &long_search);
    clear_session_data(&mut d);
    assert_eq!(d.prev_urlbar_label, None);
    assert_eq!(d.last_search, String::new());
}

#[test]
fn edge_x7_repeated_clear_stays_cleared() {
    // X7: calling twice — the second call sees the cleared state and
    // re-assigns the same values (no accumulation, no drift).
    let mut d = data(Some("label"), "query");
    clear_session_data(&mut d);
    clear_session_data(&mut d);
    assert_eq!(d.prev_urlbar_label, None);
    assert_eq!(d.last_search, String::new());
}
