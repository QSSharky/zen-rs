// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::get_svgurl;

fn reference_get_svgurl(icon: &str) -> String {
    // Independent test reference for `getSVGURL(icon)`
    // (ZenEmojiPicker.mjs:301-303): fixed prefix + interpolated icon,
    // re-derived via explicit push_str concatenation instead of format! —
    // a different code shape from the implementation.
    let mut s = String::new();
    s.push_str("chrome://browser/skin/zen-icons/selectable/");
    s.push_str(icon);
    s
}

#[test]
fn unit_prefix_constant_and_interpolation() {
    // Observed domain: the fixed `chrome://` prefix template and the icon
    // argument interpolated verbatim (no sanitization in the original).
    assert_eq!(
        get_svgurl("star"),
        "chrome://browser/skin/zen-icons/selectable/star"
    );
    assert_eq!(
        get_svgurl("circle.svg"),
        "chrome://browser/skin/zen-icons/selectable/circle.svg"
    );
}

#[test]
fn edge_empty_icon_and_purity() {
    // Empty icon: prefix only (the original interpolates verbatim).
    assert_eq!(
        get_svgurl(""),
        "chrome://browser/skin/zen-icons/selectable/"
    );
    // Pure function: repeated calls are identical, no hidden state.
    let first = get_svgurl("bolt");
    let second = get_svgurl("bolt");
    assert_eq!(first, second);
    assert_eq!(first, "chrome://browser/skin/zen-icons/selectable/bolt");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let long = "x".repeat(200);
    let icons = [
        "star",
        "circle.svg",
        "",
        "a",
        "icon-with-dashes_and_underscores.svg",
        "Unicode ✨ icon",
        "emoji-1f600",
        long.as_str(),
    ];
    for icon in icons {
        assert_eq!(
            get_svgurl(icon),
            reference_get_svgurl(icon),
            "mismatch for {icon:?}"
        );
    }
}

#[test]
fn security_icon_strings_are_plain_data() {
    // Inert payloads (labels, never executed): the unit is a pure string
    // builder — hostile inputs flow out as data only. No navigation, no
    // fetch, no DOM assignment inside (the `chrome://` scheme is a fixed
    // literal prefix, not derived from input). No panic on any input.
    assert_eq!(
        get_svgurl("<script>alert(1)</script>"),
        "chrome://browser/skin/zen-icons/selectable/<script>alert(1)</script>"
    );
    assert_eq!(
        get_svgurl("javascript:alert(1)"),
        "chrome://browser/skin/zen-icons/selectable/javascript:alert(1)"
    );
    assert_eq!(
        get_svgurl("; rm -rf /"),
        "chrome://browser/skin/zen-icons/selectable/; rm -rf /"
    );
}
