// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B361 (2026-12-19): backs queue Q2175 commit — original
// src/zen/settings/ZenSettingsWindow.mjs:93. Ground truth:
// probe b361_probe.js 21/21 (pins M1-M10). The swipe sibling
// (Q2794) is name-only (the B348 self-citation discipline).
// COLLISION NOTE (rule 17): the queue name `commit` occurs x5
// (this row heads the queue); the four ZenWelcome sisters
// stay NOT_STARTED — their DOM bodies never confirm against
// this pure selector.
#![forbid(unsafe_code)]

use rewritten_rust::zen::settings::window_ops::{commit, CommittedValue};

#[test]
fn unit_non_toggle_text() {
    // M1 — non-toggle: the element value rides as text.
    assert_eq!(
        commit(false, "42", false, false, "", None),
        CommittedValue::Text("42".to_string())
    );
}

#[test]
fn unit_toggle_pressed_pref_on() {
    // M2 — toggle + prefOn + pressed: the prefOn text.
    assert_eq!(
        commit(true, "", true, true, "on", Some("off")),
        CommittedValue::Text("on".to_string())
    );
}

#[test]
fn unit_toggle_idle_pref_off() {
    // M3 — toggle + prefOn + idle: the prefOff text.
    assert_eq!(
        commit(true, "", true, false, "on", Some("off")),
        CommittedValue::Text("off".to_string())
    );
}

#[test]
fn behavioral_missing_pref_off_undefined() {
    // M4 — THE QUIRK: idle + prefOn present + prefOff
    // MISSING -> the JS assigns undefined; the port answers
    // the Undefined variant (the None seam — NOT fixed).
    assert_eq!(
        commit(true, "", true, false, "on", None),
        CommittedValue::Undefined
    );
}

#[test]
fn unit_flag_true() {
    // M5 — plain toggle + pressed: the boolean flag true.
    assert_eq!(
        commit(true, "", false, true, "", None),
        CommittedValue::Flag(true)
    );
}

#[test]
fn unit_flag_false() {
    // M6 — plain toggle + idle: the boolean flag false.
    assert_eq!(
        commit(true, "", false, false, "", None),
        CommittedValue::Flag(false)
    );
}

#[test]
fn edge_empty_element_value() {
    // M7 — the empty element value: Text("") — a REAL value
    // (the empty string rides as text, not as absence).
    assert_eq!(
        commit(false, "", false, false, "", None),
        CommittedValue::Text("".to_string())
    );
}

#[test]
fn behavioral_empty_pref_on_is_text() {
    // M8 — THE QUIRK: an EMPTY prefOn (pressed) is Text("") —
    // the empty string and the missing key are DISTINCT legs
    // (the undefined leg needs the MISSING prefOff, M4).
    assert_eq!(
        commit(true, "", true, true, "", Some("off")),
        CommittedValue::Text("".to_string())
    );
}

#[test]
fn purity_deterministic() {
    // M9 — purity: identical inputs, identical outputs (x2).
    let run = || commit(true, "", true, false, "on", Some("off"));
    let expected = CommittedValue::Text("off".to_string());
    assert_eq!(run(), expected);
    assert_eq!(run(), run());
}

#[test]
fn behavioral_branch_independence() {
    // M10 — branch independence: the sequence non-toggle ->
    // toggle -> non-toggle stays stable (no shared state).
    let a = commit(false, "1", false, false, "", None);
    let b = commit(true, "", true, true, "on", Some("off"));
    let c = commit(false, "1", false, false, "", None);
    assert_eq!(a, CommittedValue::Text("1".to_string()));
    assert_eq!(b, CommittedValue::Text("on".to_string()));
    assert_eq!(c, a);
}
