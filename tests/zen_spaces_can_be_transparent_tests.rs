// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `canBeTransparent` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1501` (Q2450): the getter
// `isMica || mediaQuery('(-moz-platform: macos) or ((-moz-platform: linux)
// and -moz-pref("zen.widget.linux.transparency"))').matches`. Seams: isMica
// (Q2449 getter, #mediaQuery DOM) and the media-query match resolve to the
// two bool seams. Boolean truth table — no float domain.
use rewritten_rust::zen::spaces::can_be_transparent;

#[test]
fn unit_anchors() {
    // Neither platform flag: not transparent.
    assert!(!can_be_transparent(false, false));
    // Mica alone.
    assert!(can_be_transparent(true, false));
    // macOS/linux-transparency alone.
    assert!(can_be_transparent(false, true));
}

#[test]
fn truth_table_exhaustive() {
    // The full 2×2 domain — `||` semantics, no other inputs exist.
    assert!(!can_be_transparent(false, false));
    assert!(can_be_transparent(false, true));
    assert!(can_be_transparent(true, false));
    assert!(can_be_transparent(true, true));
}

#[test]
fn short_circuit_semantics() {
    // `isMica = true` yields true REGARDLESS of the second seam (the
    // original's `||` short-circuits before the media query).
    assert!(can_be_transparent(true, false));
    assert!(can_be_transparent(true, true));
}

#[test]
fn independent_reference_de_morgan() {
    // Independent reference: NOT(a || b) == !a && !b over the whole domain.
    for a in [false, true] {
        for b in [false, true] {
            assert_eq!(can_be_transparent(a, b), a || b);
            assert_eq!(!can_be_transparent(a, b), !a && !b);
        }
    }
}

#[test]
fn purity_determinism() {
    let combos: [(bool, bool); 4] = [(false, false), (false, true), (true, false), (true, true)];
    for (a, b) in combos {
        let x = can_be_transparent(a, b);
        let y = can_be_transparent(a, b);
        assert_eq!(x, y);
    }
}

#[test]
fn family_media_query_seam_wiring() {
    // Seam wiring: the second seam models
    // `(-moz-platform: macos) or ((-moz-platform: linux) and
    // -moz-pref("zen.widget.linux.transparency"))` — true on macOS, or on
    // Linux with the zen.widget.linux.transparency pref; the first seam is
    // the Q2449 isMica getter.
    assert!(!can_be_transparent(false, false)); // no mica, no platform match
    assert!(can_be_transparent(true, false)); // mica only
    assert!(can_be_transparent(false, true)); // platform match only
    assert!(can_be_transparent(true, true)); // both
}

#[test]
fn edge_total_domain_stability() {
    // Bool has no NaN/Inf analogue: the domain is total; repeated
    // evaluation is bit-stable (no hidden state).
    for _ in 0..3 {
        assert!(!can_be_transparent(false, false));
        assert!(can_be_transparent(true, false));
    }
}
