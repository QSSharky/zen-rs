// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::folders::folder_animation_duration;

fn reference_animation_duration(dont_animate_folder: bool) -> f64 {
    // Independent test reference for `this._dontAnimateFolder ? 0 : 0.18`
    // (ZenFolders.mjs:1710-1712): an explicit match over the injected
    // truthiness instead of the if/else body.
    match dont_animate_folder {
        true => 0.0,
        false => 0.18,
    }
}

#[test]
fn unit_false_yields_018_true_yields_zero() {
    // Observed contract (`:1710-1712`): the ternary over
    // `_dontAnimateFolder` — falsy → `0.18`, truthy → `0`.
    assert_eq!(folder_animation_duration(false), 0.18);
    assert_eq!(folder_animation_duration(true), 0.0);
}

#[test]
fn edge_falsy_side_is_the_observed_default() {
    // `_dontAnimateFolder` has no assignment site in `src/` (recorded: the
    // producer side is unobserved — the field is `undefined` there, hence
    // falsy). The injected falsy side is therefore the observed default
    // branch; the truthy side (`0.0`) exists in the body but has no
    // observed producer. The carrier folds `undefined`/`null`/falsy into
    // one side (B013 fold precedent).
    assert_eq!(folder_animation_duration(false), 0.18);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Both sides of the injected truthiness domain through the
    // match-based reference.
    for &dont in &[false, true] {
        assert_eq!(
            folder_animation_duration(dont),
            reference_animation_duration(dont),
            "dont={dont}"
        );
    }
}

#[test]
fn literal_fidelity_pins_the_exact_double_and_the_sibling() {
    // The decimal literal `0.18` is the nearest f64 (identical to the JS
    // `Number` parse — both correctly rounded); pinned bit-exactly. The
    // sibling `#folderRevealDuration` (`:1714-1716`) uses `0.2` — the two
    // durations are distinct on the falsy side (literal-based pin, no
    // cross-file import).
    assert_eq!(
        folder_animation_duration(false).to_bits(),
        (0.18f64).to_bits()
    );
    assert_eq!(
        folder_animation_duration(true).to_bits(),
        (0.0f64).to_bits()
    );
    assert_ne!(
        folder_animation_duration(false).to_bits(),
        (0.2f64).to_bits()
    );
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated calls agree on both sides.
    for _ in 0..3 {
        assert_eq!(folder_animation_duration(false), 0.18);
        assert_eq!(folder_animation_duration(true), 0.0);
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is a total `bool` (the injected
    // truthiness of `_dontAnimateFolder`); inert strings are not
    // representable, no parsing, no coercion. No DOM, no FFI, no command
    // execution, no panic. The eight consumers (`:1782`, `:2000`, `:2063`,
    // `:2088`, `:2214`, `:2274`, `:2315`, `:2349`) are separate positions.
    assert_eq!(
        folder_animation_duration(false).to_bits(),
        (0.18f64).to_bits()
    );
}
