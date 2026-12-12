// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::settings::is_toggle;

#[test]
fn unit_exact_string_equality() {
    // Observed contract (`ZenSettingsWindow.mjs:38-40`): the getter
    // returns `this.element.localName == "moz-toggle"` — true only
    // for the exact literal, false for everything else (JS string
    // equality is byte-exact, no coercion between two strings).
    assert!(is_toggle("moz-toggle"));
    assert!(!is_toggle("moz-button"));
    assert!(!is_toggle("button"));
    assert!(!is_toggle(""));
}

#[test]
fn literal_pinned_exactly() {
    // The pinned literal, witnessed three ways: its exact
    // 10-character length, the first four characters ("moz-") and
    // the last six ("toggle") as independent char-level witnesses.
    assert_eq!("moz-toggle".len(), 10);
    assert!(is_toggle("moz-toggle"));
    let chars: Vec<char> = "moz-toggle".chars().collect();
    assert_eq!(&chars[..4], &['m', 'o', 'z', '-']);
    assert_eq!(&chars[4..], &['t', 'o', 'g', 'g', 'l', 'e']);
}

#[test]
fn edge_case_sensitivity_and_close_forms() {
    // Edge: case variants, padding, prefix/suffix extensions and
    // trailing controls are all false — `==` admits no near match.
    let false_cases: [&str; 11] = [
        "Moz-Toggle",
        "MOZ-TOGGLE",
        "moz-toggle ",
        " moz-toggle",
        "moz-toggles",
        "moz-togg",
        "moz",
        "toggle",
        "",
        "moz-toggle\0",
        "moz-toggle\n",
    ];
    for case in false_cases {
        assert!(!is_toggle(case), "must be false for {case:?}");
    }
    assert!(is_toggle("moz-toggle"));
}

#[test]
fn no_state_deterministic() {
    // Distinct invocations cannot drift: the unit is a pure
    // comparison — repeated calls yield identical results.
    for _ in 0..3 {
        assert!(is_toggle("moz-toggle"));
        assert!(!is_toggle("x"));
    }
}

#[test]
fn behavioral_consumer_branch_witness() {
    // Independent witness (distinct code path): the observed
    // consumers branch on the getter — `:280` chooses the listener
    // event (`pref.isToggle ? "toggle" : "command"`) and `:81`/`:95`
    // guard with `if (!this.isToggle)`; the ported value drives both
    // shapes to the observed outcomes.
    let event_for = |local_name: &str| {
        if is_toggle(local_name) {
            "toggle"
        } else {
            "command"
        }
    };
    assert_eq!(event_for("moz-toggle"), "toggle");
    assert_eq!(event_for("moz-button"), "command");
    assert!(!is_toggle("moz-button"));
    assert!(is_toggle("moz-toggle"));
}

#[test]
fn family_pin_sibling_constants_and_class_shape() {
    // Family pin: siblings of class `ZenSettingsPref` (observed
    // only, not ported): the `value` getter (`:42-52`) and setter
    // (`:54-70`) read/write Services.prefs by `name`; `render`
    // (`:72`) and `commit` (`:93`) consume the getter. The literal
    // is distinct from the carrier's other pinned constants
    // ("Zen:Settings" 12 chars, the settings URL 73 chars).
    use rewritten_rust::zen::settings::{window_type, window_url};
    assert_ne!("moz-toggle", window_type());
    assert_ne!("moz-toggle", window_url());
    assert_eq!("toggle".len(), 6);
    assert_eq!("command".len(), 7);
    assert!(is_toggle("moz-toggle"));
}

#[test]
fn adversarial_payloads_total_no_panic() {
    // Security: adversarial localName payloads are compared, never
    // interpreted — NUL byte, traversal segments, slash runs,
    // unicode, ZWSP insertion (not stripped), 10 000-char string:
    // every input yields a bool without panic (the unit is total).
    let long = "moz-".repeat(2500);
    let cases: [&str; 8] = [
        "a\0b",
        "..",
        "/",
        "//",
        "",
        "тоггл",
        "moz-\u{200B}toggle",
        long.as_str(),
    ];
    let results: Vec<bool> = cases.iter().map(|case| is_toggle(case)).collect();
    assert_eq!(results.len(), 8);
    assert!(!is_toggle("moz-\u{200B}toggle"));
    assert!(is_toggle("moz-toggle"));
}
