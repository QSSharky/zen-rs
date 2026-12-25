// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the filter lambda
// `({ disabledOn = [] }) => !disabledOn.includes(currentOS)` —
// `src/zen/mods/ZenMods.mjs:471` (Q2026 — size 5): the
// destructuring default (None = undefined KEEPS), the EXACT-match
// includes (no substring), the ambient-OS parameter (the
// host-conducted read — the B360 precedent).
// Citation: ZenMods.mjs:471 — the queue row Q2026 (own line,
// exact, no range). Pins from probe b205_probe.js P2 (Node v24
// host-language reimplementation; NOT original-code runs).
// Complexity 5 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::mods::ops::filter;
use rewritten_rust::zen::mods::ops::PreferenceEntry;

/// The entry constructor — disabled_on rides the Option shape.
fn entry(disabled_on: Option<Vec<&str>>) -> PreferenceEntry {
    PreferenceEntry {
        disabled_on: disabled_on.map(|list| list.into_iter().map(String::from).collect()),
    }
}

/// P2-F1: undefined (None) — the destructuring default `= []` fires,
/// [].includes(anything) is false → KEEPS.
#[test]
fn undefined_default_keeps() {
    assert!(filter(&entry(None), "linux"));
}

/// P2-F2: an empty list — includes is false → KEEPS.
#[test]
fn empty_list_keeps() {
    assert!(filter(&entry(Some(vec![])), "linux"));
}

/// P2-F3: the list contains the OS — DROPS.
#[test]
fn contains_drops() {
    assert!(!filter(&entry(Some(vec!["linux"])), "linux"));
}

/// P2-F4: the list does NOT contain the OS — KEEPS.
#[test]
fn not_contains_keeps() {
    assert!(filter(&entry(Some(vec!["win"])), "linux"));
}

/// P2-F5: the includes check is EXACT-match — «linux-extra» does NOT
/// match «linux» (no substring semantics).
#[test]
fn exact_match_not_substring() {
    assert!(filter(&entry(Some(vec!["linux-extra"])), "linux"));
}

/// The contains-check per OS token — each of win/linux/mac drops
/// against its own token only.
#[test]
fn contains_each_os_token() {
    let all = entry(Some(vec!["win", "linux", "mac"]));
    assert!(!filter(&all, "win"));
    assert!(!filter(&all, "linux"));
    assert!(!filter(&all, "mac"));
    assert!(filter(&all, "android"));
}

/// The DIVERGENCE WITNESS (the module-note ledger item 2): a JSON
/// null disabledOn THROWS a TypeError in JS (the default fires on
/// undefined ONLY) → the whole read falls into the Q2025 catch; the
/// port carrier models None = undefined ONLY (None KEEPS — the null
/// deserialization is host-side). The port-side answer for the
/// undefined shape is KEEP (the JS-null answer — catch + [] — is the
/// host-side divergence, RECORDED not fixed).
#[test]
fn undefined_shape_keeps_null_divergence_recorded() {
    assert!(filter(&entry(None), "win"));
    assert!(filter(&entry(None), "linux"));
}
