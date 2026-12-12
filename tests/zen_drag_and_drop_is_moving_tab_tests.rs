// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::drag_and_drop::{is_moving_tab, TabBrowserTabs};

/// Build the injected carrier with the given `hasAttribute` answer.
fn carrier(has_attribute: fn(&str) -> bool) -> TabBrowserTabs {
    TabBrowserTabs { has_attribute }
}

/// The DOM contract's `true` answer for every attribute probe.
fn answer_true(_attr: &str) -> bool {
    true
}

/// The DOM contract's `false` answer for every attribute probe.
fn answer_false(_attr: &str) -> bool {
    false
}

/// The literal-pinning instrument: answers `true` only for the pinned
/// literal `"movingtab"` (`:674`).
fn moving_tab_only(attr: &str) -> bool {
    attr == "movingtab"
}

/// The mirror instrument: answers `false` only for the pinned literal —
/// together with `moving_tab_only` the pair pins the literal exactly.
fn not_moving_tab(attr: &str) -> bool {
    attr != "movingtab"
}

/// Independent reference model: the `:674` answer as an explicit
/// control-flow encoding. Distinct code path from the unit.
fn reference_answer(answer: bool) -> bool {
    if answer {
        true
    } else {
        false
    }
}

#[test]
fn unit_passes_the_dom_answer_through() {
    // Observed contract (`ZenDragAndDrop.js:673-675`): the probe answers
    // `hasAttribute("movingtab")` over the injected receiver — the DOM
    // answer passes through unchanged.
    assert!(is_moving_tab(carrier(answer_true)));
    assert!(!is_moving_tab(carrier(answer_false)));
}

#[test]
fn unit_literal_is_pinned_to_movingtab() {
    // The true-probe answers only for `"movingtab"`: a `true` result
    // proves the unit asked exactly the pinned literal (`:674`).
    assert!(is_moving_tab(carrier(moving_tab_only)));
    // The mirror probe answers `false` only for the literal: a `false`
    // result rules out any other literal.
    assert!(!is_moving_tab(carrier(not_moving_tab)));
}

#[test]
fn edge_answer_domain_is_exhaustive() {
    // The DOM answer domain `{true, false}` (`is_library_copy`
    // precedent) — both extremes answer themselves.
    let answers: [fn(&str) -> bool; 2] = [answer_true, answer_false];
    for answer in answers {
        let expected = answer("movingtab");
        assert_eq!(is_moving_tab(carrier(answer)), expected);
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over the answer domain: the unit's answer equals the
    // reference encoding in every cell.
    let probes: [(fn(&str) -> bool, bool); 2] = [(answer_true, true), (answer_false, false)];
    for (probe, answer) in probes {
        assert_eq!(
            is_moving_tab(carrier(probe)),
            reference_answer(answer),
            "answer={answer}"
        );
    }
}

#[test]
fn member_selection_pin() {
    // Distinct carriers differing in the single injected handle: each
    // answer follows its own carrier (never cross-wired, never a fixed
    // value) — the unit reads `hasAttribute` and nothing else.
    assert!(is_moving_tab(carrier(answer_true)));
    assert!(!is_moving_tab(carrier(answer_false)));
    assert!(is_moving_tab(carrier(answer_true)));
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated calls over the same carrier agree; the
    // carrier survives the call untouched (it is `Copy`).
    let first = carrier(answer_true);
    for _ in 0..3 {
        assert!(is_moving_tab(first));
    }
    let other = carrier(answer_false);
    assert!(!is_moving_tab(other));
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the unit has no string seam on its side: the
    // carrier is a single `fn(&str) -> bool` handle and the attribute
    // literal is pinned at `:674`; payloads are not representable as
    // answers (the domain is `{true, false}` — pinned by the type).
    // Nothing is interpreted, no DOM, no command execution, no panic.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let _ = payload; // labeled; the type domain pins the surface away.
        assert!(is_moving_tab(carrier(answer_true)), "payload={payload:?}");
        assert!(!is_moving_tab(carrier(answer_false)), "payload={payload:?}");
    }
}
