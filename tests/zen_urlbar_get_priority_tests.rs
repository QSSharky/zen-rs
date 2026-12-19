// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getPriority()` —
// `src/zen/urlbar/ZenUBActionsProvider.sys.mjs:443`
// (Q3093 — size 3, the urlbar global-actions family quartet).
// Citation: ZenUBActionsProvider.sys.mjs:443 — the queue row Q3093
// (own line, exact). The i64 shape rides the urlbar-module numeric
// convention (results_learner.rs:135 — the priority db
// HashMap<String, i64>). Pins from probe b348_probe.js GP1–GP7
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::urlbar::get_priority;

fn run_get_priority() -> i64 {
    get_priority()
}

#[test]
fn unit_returns_zero() {
    // GP1/GP2: the value is EXACTLY zero (the strict identity pin).
    assert_eq!(run_get_priority(), 0);
}

#[test]
fn unit_purity_repeated() {
    // GP6: purity — repeated calls stay zero.
    assert_eq!(run_get_priority(), 0);
    assert_eq!(run_get_priority(), 0);
    assert_eq!(run_get_priority(), 0);
}

#[test]
fn unit_contrast_not_one() {
    // GP5: boundary-contrast — NOT 1 (the zero is the WHOLE story).
    assert_ne!(run_get_priority(), 1);
}

#[test]
fn unit_contrast_not_negative() {
    // The zero is NOT negative (the signed-value pin).
    assert!(run_get_priority() >= 0);
}

#[test]
fn unit_string_form() {
    // The display form is "0" (the number, NOT a string-typed
    // port — the typeof-number pin GP3 in Rust shape).
    assert_eq!(format!("{}", run_get_priority()), "0");
}

#[test]
fn unit_no_side_effects() {
    // The getter is stateless — calls between unrelated work
    // answer the same zero (the host may interleave freely).
    let _between = vec![1u8, 2, 3];
    assert_eq!(run_get_priority(), 0);
    let _between2: Vec<i64> = (0..5).collect();
    assert_eq!(run_get_priority(), 0);
}

#[test]
fn purity_1000_deterministic() {
    // GP7: x1000 — deterministic.
    for i in 0..1000 {
        assert_eq!(run_get_priority(), 0, "nondeterministic at i={i}");
    }
}
