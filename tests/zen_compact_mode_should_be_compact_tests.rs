// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::compact_mode::should_be_compact;

#[test]
fn unit_plain_negation_of_the_injected_value() {
    // Observed contract (`ZenCompactMode.mjs:162-164`):
    // `get shouldBeCompact() { return !gZenVerticalTabsManager.hidesTabsToolbar; }`
    // — the plain negation of the injected host value.
    assert!(!should_be_compact(true));
    assert!(should_be_compact(false));
}

#[test]
fn edge_exhaustive_bool_domain() {
    // The `bool` carrier is exhaustive — both values of the JS operand's
    // observed domain map through the negation.
    assert_eq!(should_be_compact(true), false);
    assert_eq!(should_be_compact(false), true);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent test reference for the `!` observation: a match-based
    // truth table instead of the operator.
    fn reference(hides_tabs_toolbar: bool) -> bool {
        match hides_tabs_toolbar {
            true => false,
            false => true,
        }
    }
    for hides in [true, false] {
        assert_eq!(should_be_compact(hides), reference(hides));
    }
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: the getter reads the injected value only.
    for _ in 0..3 {
        assert!(!should_be_compact(true));
        assert!(should_be_compact(false));
    }
}

#[test]
fn injection_value_is_not_recomputed_here() {
    // The operand `gZenVerticalTabsManager.hidesTabsToolbar` is host state
    // (a getter on the global vertical-tabs manager — NOT a queue position;
    // recorded). This unit takes the computed bool and never touches the
    // manager: any injected value passes through the negation unchanged in
    // shape (true/false in, false/true out).
    let observed = [true, false];
    for hides in observed {
        let got = should_be_compact(hides);
        assert_eq!(got, !hides);
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is a bare `bool` (inert strings are not
    // representable, pinned by the type); no DOM, no FFI, no command
    // execution, no panic. The JS `!` coercion side (a non-bool operand)
    // is pinned by the carrier type — recorded, not fabricated. The
    // consumer side (`set preference`, `:168-170`) is a separate position.
    assert_eq!(should_be_compact(true), false);
    assert_eq!(should_be_compact(false), true);
}
