// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `modifiersMatch()` —
// `src/zen/common/actors/ZenContentHandlerChild.sys.mjs:43-54` (Q0698) and
// `actionForEvent()` — the same file `:67-74` (Q0700): the link-activation
// cluster of the child actor. Pins from probe b308_probe.js (45/45 —
// Node v24 host-language reimplementation; NOT original-code runs).
// ACCEL (:37) is host state — the tests pass it as the parameter.
use rewritten_rust::zen::common::{action_for_event, modifiers_match, EventModifiers};
use std::cell::RefCell;

fn ev(ctrl: bool, alt: bool, shift: bool, meta: bool) -> EventModifiers {
    EventModifiers {
        ctrl_key: ctrl,
        alt_key: alt,
        shift_key: shift,
        meta_key: meta,
    }
}

/// The probe's pref table for the Q0700 seam (P11/P13/P15b).
fn table_pref(p: &str, _def: &str) -> String {
    match p {
        "zen.glance.activation-method" => "ctrl".to_string(),
        "zen.splitView.link-activation-method" => "shift".to_string(),
        "zen.little-window.link-activation-method" => "meta".to_string(),
        _ => _def.to_string(),
    }
}

// --- modifiers_match (Q0698): >= 7 tests ------------------------------------

#[test]
fn unit_exact_and_mismatch() {
    // P1: exact match; an event key true OUTSIDE the wanted set fails;
    // a wanted member false in the event fails (both directions).
    assert!(modifiers_match(
        &ev(true, false, true, false),
        "ctrl+shift",
        "ctrl"
    ));
    assert!(!modifiers_match(
        &ev(true, true, true, false),
        "ctrl+shift",
        "ctrl"
    ));
    assert!(!modifiers_match(
        &ev(true, false, false, false),
        "ctrl+shift",
        "ctrl"
    ));
    // P1b: the accel value does not matter when absent from the pref.
    assert!(modifiers_match(
        &ev(true, false, true, false),
        "ctrl+shift",
        "meta"
    ));
}

#[test]
fn unit_single_modifiers() {
    // P2: single-modifier prefs in both truth states.
    assert!(modifiers_match(
        &ev(true, false, false, false),
        "ctrl",
        "ctrl"
    ));
    assert!(!modifiers_match(
        &ev(false, false, false, false),
        "ctrl",
        "ctrl"
    ));
    assert!(modifiers_match(
        &ev(false, false, false, true),
        "meta",
        "ctrl"
    ));
}

#[test]
fn unit_accel_substitution_both_platforms() {
    // P3: "accel" -> the host accel param (macosx "meta" / other "ctrl").
    assert!(modifiers_match(
        &ev(true, false, false, false),
        "accel",
        "ctrl"
    ));
    assert!(!modifiers_match(
        &ev(false, false, false, true),
        "accel",
        "ctrl"
    ));
    assert!(modifiers_match(
        &ev(false, false, false, true),
        "accel",
        "meta"
    ));
    assert!(!modifiers_match(
        &ev(true, false, false, false),
        "accel",
        "meta"
    ));
    // P3e: accel inside a combination.
    assert!(modifiers_match(
        &ev(true, false, true, false),
        "accel+shift",
        "ctrl"
    ));
}

#[test]
fn unit_normalization_trim_lower_accel() {
    // P4/P16: trim + lowercase per token BEFORE the accel substitution.
    assert!(modifiers_match(
        &ev(true, false, false, false),
        "  CTRL ",
        "ctrl"
    ));
    assert!(modifiers_match(
        &ev(false, false, false, true),
        "ACCEL",
        "meta"
    ));
    assert!(modifiers_match(
        &ev(true, false, true, false),
        " Shift +CTRL",
        "ctrl"
    ));
    assert!(modifiers_match(
        &ev(false, false, false, true),
        " META ",
        "ctrl"
    ));
    assert!(modifiers_match(
        &ev(false, false, false, true),
        " accel ",
        "meta"
    ));
}

#[test]
fn unit_set_dedup() {
    // P5: Set semantics — "ctrl+ctrl" collapses to one member.
    assert!(modifiers_match(
        &ev(true, false, false, false),
        "ctrl+ctrl",
        "ctrl"
    ));
    assert!(!modifiers_match(
        &ev(false, false, false, false),
        "ctrl+ctrl",
        "ctrl"
    ));
    assert!(modifiers_match(
        &ev(true, true, false, false),
        "ctrl+ctrl+alt",
        "ctrl"
    ));
}

#[test]
fn unit_dead_guard_empty_pref() {
    // P6: the !wanted.size guard is DEAD — "".split("+") yields ONE empty
    // token (the set has 1 member, never 0); the empty-pref path falls
    // through to validation, where "" fails the MODIFIERS check.
    assert!(!modifiers_match(&ev(true, true, true, true), "", "ctrl"));
}

#[test]
fn unit_invalid_tokens() {
    // P7/P8/P17: any token outside MODIFIERS fails the whole pref —
    // "++", trailing "+", unknown names, a compound host accel value.
    assert!(!modifiers_match(&ev(true, true, true, true), "++", "ctrl"));
    assert!(!modifiers_match(
        &ev(true, false, false, false),
        "ctrl+",
        "ctrl"
    ));
    assert!(!modifiers_match(
        &ev(true, false, false, false),
        "ctrl+foo",
        "ctrl"
    ));
    assert!(!modifiers_match(
        &ev(true, false, false, false),
        "hyper",
        "ctrl"
    ));
    assert!(!modifiers_match(
        &ev(true, false, false, false),
        "accel",
        "turbo"
    ));
    assert!(!modifiers_match(
        &ev(true, true, false, false),
        "accel",
        "ctrl+alt"
    ));
}

#[test]
fn unit_all_four_order_irrelevant() {
    // P9: all four modifiers; the pref token order is irrelevant (Set).
    assert!(modifiers_match(
        &ev(true, true, true, true),
        "ctrl+alt+shift+meta",
        "ctrl"
    ));
    assert!(!modifiers_match(
        &ev(true, true, true, false),
        "ctrl+alt+shift+meta",
        "ctrl"
    ));
    assert!(modifiers_match(
        &ev(true, true, true, true),
        "meta+shift+alt+ctrl",
        "ctrl"
    ));
}

#[test]
fn unit_exact_match_both_directions() {
    // P10: an event key true outside wanted fails; a wanted member false
    // in the event fails.
    assert!(!modifiers_match(
        &ev(true, true, false, false),
        "ctrl",
        "ctrl"
    ));
    assert!(!modifiers_match(
        &ev(true, false, false, false),
        "ctrl+alt",
        "ctrl"
    ));
}

#[test]
fn unit_purity_x1000() {
    // P15a: the predicate is PURE — 1000 identical invocations.
    for _ in 0..1000 {
        assert!(modifiers_match(
            &ev(true, false, true, false),
            "ctrl+shift",
            "ctrl"
        ));
    }
}

// --- action_for_event (Q0700): >= 7 tests -----------------------------------

#[test]
fn unit_first_match_shortcircuit() {
    // P11a/b: the FIRST matching table entry wins and the get-pref seam
    // is called exactly once (find short-circuits).
    let calls = RefCell::new(0usize);
    let seam = |p: &str, d: &str| {
        *calls.borrow_mut() += 1;
        table_pref(p, d)
    };
    let r = action_for_event(&ev(true, false, false, false), "ctrl", seam);
    assert_eq!(
        r,
        Some((
            "ZenContentHandler:OpenGlance",
            "zen.glance.activation-method"
        ))
    );
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn unit_second_match_two_calls() {
    // P11c/d: glance misses (ctrl wanted, shift-only event) — split hits
    // on the second call.
    let calls = RefCell::new(0usize);
    let seam = |p: &str, d: &str| {
        *calls.borrow_mut() += 1;
        table_pref(p, d)
    };
    let r = action_for_event(&ev(false, false, true, false), "ctrl", seam);
    assert_eq!(
        r,
        Some((
            "ZenContentHandler:OpenSplit",
            "zen.splitView.link-activation-method"
        ))
    );
    assert_eq!(*calls.borrow(), 2);
}

#[test]
fn unit_no_match_three_calls_none() {
    // P12: every pref resolves to "" (the verbatim getStringPref default)
    // — nothing matches: None after exactly 3 seam calls.
    let calls = RefCell::new(0usize);
    let seam = |p: &str, d: &str| {
        *calls.borrow_mut() += 1;
        d.to_string()
    };
    let r = action_for_event(&ev(true, true, true, true), "ctrl", seam);
    assert_eq!(r, None);
    assert_eq!(*calls.borrow(), 3);
}

#[test]
fn unit_table_order_first_wins() {
    // P13: all three prefs say "ctrl" — the TABLE order decides
    // (glance before split before little-window).
    let seam = |_p: &str, _d: &str| "ctrl".to_string();
    let r = action_for_event(&ev(true, false, false, false), "ctrl", seam);
    assert_eq!(
        r,
        Some((
            "ZenContentHandler:OpenGlance",
            "zen.glance.activation-method"
        ))
    );
}

#[test]
fn unit_default_empty_path() {
    // P14: the seam honours the "" default — the empty pref fails
    // validation inside modifiers_match (dead-guard path) -> None.
    let seam = |_p: &str, d: &str| d.to_string();
    let r = action_for_event(&ev(true, false, false, false), "ctrl", seam);
    assert_eq!(r, None);
}

#[test]
fn unit_little_window_third() {
    // The third table entry via its own pref ("meta" event): the seam
    // sees 3 calls (glance/split miss, little hits).
    let calls = RefCell::new(0usize);
    let seam = |p: &str, d: &str| {
        *calls.borrow_mut() += 1;
        table_pref(p, d)
    };
    let r = action_for_event(&ev(false, false, false, true), "ctrl", seam);
    assert_eq!(
        r,
        Some((
            "ZenContentHandler:OpenLittleWindow",
            "zen.little-window.link-activation-method"
        ))
    );
    assert_eq!(*calls.borrow(), 3);
}

#[test]
fn unit_purity_action_x1000() {
    // P15b: the lookup is PURE — 1000 identical invocations, same record.
    // The event carries EXACTLY the wanted set (the table glance pref is
    // "ctrl" — the both-directions exactness of Q0698 applies here too).
    let seam = |p: &str, d: &str| table_pref(p, d);
    for _ in 0..1000 {
        let r = action_for_event(&ev(true, false, false, false), "ctrl", seam);
        assert_eq!(
            r,
            Some((
                "ZenContentHandler:OpenGlance",
                "zen.glance.activation-method"
            ))
        );
    }
}
