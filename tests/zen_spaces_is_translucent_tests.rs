// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `isTranslucent` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1629` (Q2463): private
// `#isTranslucent(forToolbar = false)` — `forToolbar ?
// #allowTransparencyOnSidebar : this.canBeTransparent`. Seams: the
// `zen.theme.acrylic-sidebar` pref (default false, :180) and the resolved
// Q2450 can_be_transparent. Full 2×2×2 truth table.
use rewritten_rust::zen::spaces::is_translucent;

#[test]
fn unit_anchors() {
    // Default toolbar=false: the canBeTransparent seam decides.
    assert!(!is_translucent(false, false, false));
    assert!(is_translucent(false, false, true));
    // Toolbar=true with the sidebar pref off: never translucent.
    assert!(!is_translucent(true, false, true));
    // Toolbar=true with the sidebar pref on: translucent regardless.
    assert!(is_translucent(true, true, false));
}

#[test]
fn toolbar_pref_selects() {
    // for_toolbar=true → the sidebar pref wins BOTH canBeTransparent
    // values (the original reads only #allowTransparencyOnSidebar).
    assert!(!is_translucent(true, false, false));
    assert!(!is_translucent(true, false, true));
    assert!(is_translucent(true, true, false));
    assert!(is_translucent(true, true, true));
}

#[test]
fn non_toolbar_uses_can_be_transparent() {
    // for_toolbar=false → canBeTransparent decides, sidebar IGNORED.
    assert!(!is_translucent(false, false, false));
    assert!(is_translucent(false, false, true));
    assert!(!is_translucent(false, true, false));
    assert!(is_translucent(false, true, true));
}

#[test]
fn independent_reference_exhaustive() {
    // Independent reference over the whole 2×2×2 domain.
    for for_toolbar in [false, true] {
        for sidebar in [false, true] {
            for cbt in [false, true] {
                let expected = if for_toolbar { sidebar } else { cbt };
                assert_eq!(is_translucent(for_toolbar, sidebar, cbt), expected);
            }
        }
    }
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        assert!(!is_translucent(false, false, false));
        assert!(is_translucent(true, true, true));
        assert!(!is_translucent(true, false, true));
    }
}

#[test]
fn family_pref_wiring() {
    // Wiring: the sidebar seam is the zen.theme.acrylic-sidebar pref read
    // at construction (:180, default false); the cbt seam is the Q2450
    // port. Default construction (sidebar=false, cbt=false): nothing is
    // translucent on either surface.
    assert!(!is_translucent(false, false, false));
    assert!(!is_translucent(true, false, false));
    // Enabling EITHER surface flag lights it up independently.
    assert!(is_translucent(false, false, true));
    assert!(is_translucent(true, true, false));
}

#[test]
fn edge_total_domain_stability() {
    // Bool domain is total (no NaN/Inf analogue): all 8 combinations
    // re-evaluate identically.
    for for_toolbar in [false, true] {
        for sidebar in [false, true] {
            for cbt in [false, true] {
                let a = is_translucent(for_toolbar, sidebar, cbt);
                let b = is_translucent(for_toolbar, sidebar, cbt);
                assert_eq!(a, b);
            }
        }
    }
}
