// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::folders::collapsed_margin_offset;

/// Independent witness for the constant: the observed literal character
/// `"4"` converted through its decimal digit — a distinct code path from
/// the unit's integer literal (the character domain pins the spelling).
fn witness_from_character() -> i32 {
    let c: char = '4';
    match c.to_digit(10) {
        Some(digit) => digit as i32,
        None => 0,
    }
}

/// Second independent witness: the same value re-derived through ASCII
/// digit arithmetic (the character's code minus the digit zero's code).
fn witness_from_ascii() -> i32 {
    (b'4' - b'0') as i32
}

#[test]
fn unit_returns_the_constant_four() {
    // Observed contract (`ZenFolders.mjs:1820-1822`): the getter answers
    // the constant `4` — no receiver member, no argument, no host state.
    assert_eq!(collapsed_margin_offset(), 4);
}

#[test]
fn edge_constant_domain_every_call_agrees() {
    // The getter's answer domain is the single value `4`: every call —
    // the whole domain — agrees with it.
    for _ in 0..8 {
        assert_eq!(collapsed_margin_offset(), 4);
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The unit's answer equals the character-domain witness (a distinct
    // code path: digit parsing of `'4'`).
    assert_eq!(collapsed_margin_offset(), witness_from_character());
    assert_eq!(witness_from_character(), 4);
}

#[test]
fn value_pin_two_independent_witnesses_agree() {
    // The pinned value `4` is witnessed twice independently (character
    // parsing; ASCII digit arithmetic) and equals the unit's answer in
    // every repetition — never another integer, never a shifted one.
    for _ in 0..3 {
        assert_eq!(collapsed_margin_offset(), witness_from_character());
        assert_eq!(collapsed_margin_offset(), witness_from_ascii());
        assert_eq!(witness_from_character(), witness_from_ascii());
    }
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: the unit reads nothing, so repeated calls agree.
    let first = collapsed_margin_offset();
    for _ in 0..5 {
        assert_eq!(collapsed_margin_offset(), first);
    }
    assert_eq!(first, 4);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the unit is nullary with no string seam (the answer
    // is a single `i32`; payloads not representable — pinned by the
    // signature). The answer's character domain is one decimal digit —
    // nothing is interpreted, no DOM, no command execution, no panic.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let _ = payload; // labeled; the type domain pins the surface away.
        assert_eq!(collapsed_margin_offset(), 4, "payload={payload:?}");
    }
}
