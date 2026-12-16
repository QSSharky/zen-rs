// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getToolbarModifiedBase` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1483` (Q2447): the CSS string
// `rgba(r, g, b, opacity)` from the Q2446 raw array via template
// literals. JS Number→String quirk (probe): integer-valued doubles render
// WITHOUT a fraction — `1` → `"1"`, NOT `"1.0"`; Rust `f64` Display
// matches for the whole value set (23/26/240/244/1/0.6). Expected values
// pinned by local Node v24 host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::get_toolbar_modified_base;

#[test]
fn unit_anchors() {
    // Probe: base(false, true) = "rgba(23, 23, 26, 1)".
    assert_eq!(
        get_toolbar_modified_base(false, true),
        "rgba(23, 23, 26, 1)"
    );
    // Probe: base(false, false) = "rgba(240, 240, 244, 1)".
    assert_eq!(
        get_toolbar_modified_base(false, false),
        "rgba(240, 240, 244, 1)"
    );
}

#[test]
fn opacity_arms() {
    // Probe: base(true, true) = "rgba(23, 23, 26, 0.6)".
    assert_eq!(
        get_toolbar_modified_base(true, true),
        "rgba(23, 23, 26, 0.6)"
    );
    // Probe: base(true, false) = "rgba(240, 240, 244, 0.6)".
    assert_eq!(
        get_toolbar_modified_base(true, false),
        "rgba(240, 240, 244, 0.6)"
    );
}

#[test]
fn number_to_string_quirk() {
    // THE quirk: opacity 1 renders as "1" (JS Number→String), not
    // "1.0"; the 0.6 arm renders the shortest round-trip "0.6".
    let dark = get_toolbar_modified_base(false, true);
    assert!(dark.ends_with(", 1)"));
    assert!(!dark.contains("1.0"));
    let translucent = get_toolbar_modified_base(true, true);
    assert!(translucent.ends_with(", 0.6)"));
    // The RGB integers never carry fractions either.
    assert!(dark.starts_with("rgba(23, 23, 26,"));
}

#[test]
fn all_combinations_totality() {
    // Two booleans → four strings total, all pinned (probe).
    let expected = [
        "rgba(23, 23, 26, 0.6)",
        "rgba(240, 240, 244, 0.6)",
        "rgba(23, 23, 26, 1)",
        "rgba(240, 240, 244, 1)",
    ];
    let mut seen = Vec::new();
    for allow in [false, true] {
        for dark in [false, true] {
            seen.push(get_toolbar_modified_base(allow, dark));
        }
    }
    seen.sort();
    let mut want = expected;
    want.sort();
    assert_eq!(seen, want);
}

#[test]
fn purity_determinism() {
    let a = get_toolbar_modified_base(true, false);
    let b = get_toolbar_modified_base(true, false);
    assert_eq!(a, b);
    assert_eq!(a.len(), b.len());
}

#[test]
fn edge_format_structure() {
    // Structure pins: the prefix "rgba(" and the comma-space separators
    // are verbatim from the template literal.
    let s = get_toolbar_modified_base(false, true);
    assert!(s.starts_with("rgba("));
    assert!(s.ends_with(')'));
    assert_eq!(s.matches(", ").count(), 3);
    // No whitespace surprises: exactly one space after each comma.
    assert!(!s.contains("  "));
}

#[test]
fn family_wiring_raw_channels() {
    // The string carries exactly the Q2446 raw channels (probe pins both
    // levels independently).
    use rewritten_rust::zen::spaces::get_toolbar_modified_base_raw;
    let raw = get_toolbar_modified_base_raw(true, true);
    let s = get_toolbar_modified_base(true, true);
    let expected = format!("rgba({}, {}, {}, {})", raw[0], raw[1], raw[2], raw[3]);
    assert_eq!(s, expected);
    assert_eq!(s, "rgba(23, 23, 26, 0.6)");
}
