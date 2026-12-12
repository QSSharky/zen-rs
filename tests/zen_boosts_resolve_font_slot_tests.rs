// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::resolve_font_slot;

/// Independent reference for `resolveFontSlot(slot, installed)`
/// (ZenBoostsEditor.mjs:431-439): iterator-find over the observed
/// generic labels (:440-448) + installed list, with an `at(-1)`
/// fallback — a different code shape from the unit's early-return loop.
fn reference_resolve_font_slot<'a>(slot: &'a [&'a str], installed: &[&str]) -> Option<&'a str> {
    const LABELS: [&str; 6] = [
        "system-ui",
        "sans-serif",
        "serif",
        "monospace",
        "cursive",
        "fantasy",
    ];
    slot.iter()
        .copied()
        .find(|candidate| LABELS.contains(candidate) || installed.contains(candidate))
        .or_else(|| slot.last().copied())
}

#[test]
fn unit_installed_candidate_wins_first() {
    // Observed (:431-439): the first candidate that is generic OR
    // installed wins; "Segoe UI" is installed and precedes "sans-serif".
    let slot = ["Helvetica Neue", "Segoe UI", "sans-serif"];
    let installed = ["Segoe UI"];
    assert_eq!(
        resolve_font_slot(&slot, &installed).as_deref(),
        Some("Segoe UI")
    );
}

#[test]
fn unit_generic_label_match() {
    // Generic family labels match via the GENERIC_FONT_LABELS keys
    // (:440-448) even with an empty installed list; earlier non-matching
    // candidates are skipped.
    let slot = ["Avenir", "Nunito", "Century Gothic", "sans-serif"];
    assert_eq!(resolve_font_slot(&slot, &[]).as_deref(), Some("sans-serif"));
}

#[test]
fn edge_no_match_falls_back_to_last() {
    // Observed `?? slot.at(-1)`: no candidate matches → the slot's last
    // entry (the commonFonts doc :352-356 says each slot ends with a
    // generic family, but the fallback itself is unconditional).
    let slot = ["Futura", "Jost", "Trebuchet MS"];
    assert_eq!(
        resolve_font_slot(&slot, &[]).as_deref(),
        Some("Trebuchet MS")
    );
}

#[test]
fn edge_empty_slot_is_none() {
    // Observed: find → undefined and at(-1) on an empty array →
    // undefined, so the original returns undefined; modeled as None.
    // (The observed call sites :463/:1682 pass non-empty entries.)
    assert_eq!(resolve_font_slot(&[], &[]), None);
    assert_eq!(resolve_font_slot(&[], &["serif"]), None);
}

#[test]
fn behavioral_matches_independent_reference() {
    let slots: Vec<Vec<&str>> = vec![
        vec!["system-ui"],
        vec![
            "Helvetica Neue",
            "Segoe UI",
            "Noto Sans",
            "Liberation Sans",
            "sans-serif",
        ],
        vec![
            "Avenir",
            "Nunito",
            "Century Gothic",
            "URW Gothic",
            "sans-serif",
        ],
        vec![
            "Futura",
            "Jost",
            "Century Gothic",
            "Trebuchet MS",
            "sans-serif",
        ],
        vec![],
        vec!["Unknown Face"],
    ];
    let installed_sets: Vec<Vec<&str>> = vec![
        vec![],
        vec!["Noto Sans"],
        vec!["serif", "Jost"],
        vec!["Unknown Face", "fantasy"],
    ];
    for slot in &slots {
        for installed in &installed_sets {
            assert_eq!(
                resolve_font_slot(slot, installed).as_deref(),
                reference_resolve_font_slot(slot, installed),
                "slot={slot:?} installed={installed:?}"
            );
        }
    }
}

#[test]
fn security_inert_payload_font_names_are_plain_data() {
    // Labeled inert payloads: the unit performs no DOM/CSS/font work —
    // payload strings flow through as inert data (lookup results only).
    let slot = [
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "; rm -rf /",
    ];
    // No generic/installed match → at(-1) fallback, inert data.
    assert_eq!(resolve_font_slot(&slot, &[]).as_deref(), Some("; rm -rf /"));
    // Installed match wins in order, still inert data.
    let installed = ["javascript:alert(1)"];
    assert_eq!(
        resolve_font_slot(&slot, &installed).as_deref(),
        Some("javascript:alert(1)")
    );
    // No match at all → last entry as data.
    let slot2 = ["<script>alert(1)</script>", "; rm -rf /"];
    assert_eq!(
        resolve_font_slot(&slot2, &["nomatch"]).as_deref(),
        Some("; rm -rf /")
    );
}
