// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `isDarkMode` —
// `src/zen/spaces/ZenGradientGenerator.mjs:346` (Q2402): private-window
// guard first, then `switch (windowSchemeType)` strict equality (case 0 →
// dark, case 1 → light, EMPTY default arm FALLS THROUGH to the media-query
// line). Seam domain is numeric (XPCOM pref `zen.view.window.scheme`,
// default 2): probe pins `-0` matching case 0, `NaN`/`0.5`/`±Inf`/strings/
// `null` taking the seam value. CANON-COLLISION: `is_dark_mode` exists in
// `zen::boosts::editor_ops` (different original) — module-path import
// (B079 `store_path` recipe). Expected values pinned by local Node v24
// host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::theme_values::is_dark_mode;
use rewritten_rust::zen::spaces::{get_toolbar_modified_base, underlay};

#[test]
fn unit_anchors() {
    assert!(is_dark_mode(false, 0.0, true));
    assert!(!is_dark_mode(false, 1.0, false));
    assert!(is_dark_mode(false, 2.0, true));
    assert!(!is_dark_mode(false, 2.0, false));
    assert!(is_dark_mode(true, 0.0, true));
}

#[test]
fn private_window_guard_precedence() {
    // The guard returns BEFORE the switch: case 1 cannot win.
    assert!(is_dark_mode(true, 1.0, false));
    // ...and the fall-through seam cannot win either.
    assert!(is_dark_mode(true, 2.0, false));
    assert!(is_dark_mode(true, f64::NAN, false));
    assert!(is_dark_mode(true, -0.0, false));
}

#[test]
fn switch_arms_and_fallthrough() {
    // case 0 → dark REGARDLESS of the seam.
    assert!(is_dark_mode(false, 0.0, false));
    assert!(is_dark_mode(false, 0.0, true));
    // case 1 → light REGARDLESS of the seam.
    assert!(!is_dark_mode(false, 1.0, true));
    assert!(!is_dark_mode(false, 1.0, false));
    // default arm (empty) FALLS THROUGH: the seam decides (probe: 2).
    assert!(is_dark_mode(false, 2.0, true));
    assert!(!is_dark_mode(false, 2.0, false));
}

#[test]
fn negative_zero_matches_case_zero() {
    // JS `switch` strict equality: `-0 === 0` holds → case 0 (probe).
    assert!(is_dark_mode(false, -0.0, false));
    assert!(is_dark_mode(false, -0.0, true));
}

#[test]
fn edge_nan_infinity_extremes() {
    // NaN matches no case → seam (probe: both directions).
    assert!(is_dark_mode(false, f64::NAN, true));
    assert!(!is_dark_mode(false, f64::NAN, false));
    // 0.5 matches no case → seam (probe).
    assert!(is_dark_mode(false, 0.5, true));
    assert!(!is_dark_mode(false, 0.5, false));
    // ±Infinity → seam (probe).
    assert!(is_dark_mode(false, f64::INFINITY, true));
    assert!(!is_dark_mode(false, f64::NEG_INFINITY, false));
    // NOTE: string/null pref values match no case in JS either (probe),
    // but they lie OUTSIDE the numeric seam domain (f64) — recorded.
}

#[test]
fn purity_determinism() {
    let a = is_dark_mode(false, 2.0, true);
    let b = is_dark_mode(false, 2.0, true);
    assert_eq!(a, b);
    let n1 = is_dark_mode(false, f64::NAN, false);
    let n2 = is_dark_mode(false, f64::NAN, false);
    assert_eq!(n1, n2);
}

#[test]
fn family_wiring() {
    // The cluster's own is_dark_mode feeds underlay and the toolbar base.
    let dark = is_dark_mode(false, 0.0, false);
    let light = is_dark_mode(false, 1.0, false);
    assert_eq!(underlay(dark), [19, 19, 19]);
    assert_eq!(underlay(light), [255, 255, 255]);
    assert_eq!(
        get_toolbar_modified_base(false, dark),
        "rgba(23, 23, 26, 1)"
    );
    assert_eq!(
        get_toolbar_modified_base(false, light),
        "rgba(240, 240, 244, 1)"
    );
    // Private-window arm composes: always dark everywhere in the family.
    let priv_mode = is_dark_mode(true, 1.0, false);
    assert_eq!(underlay(priv_mode), [19, 19, 19]);
}
