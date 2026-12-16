// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getBrowserBg` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1782` (Q2477): the named arrow
// const (DEFINITION, not a lambda call site) inside the gradient/base
// decision; seam parameters stand in for the closure captures
// (this.canBeTransparent, this.isDarkMode, AppConstants.platform). Probe
// pins (strings VERBATIM): transparent+dark → "rgba(0, 0, 0, 0.4)";
// transparent+light+linux → "rgba(255, 255, 255, 0.4)" (gh-15334);
// transparent+light+other → "transparent" (CASE-SENSITIVE ===: "LINUX" →
// "transparent"); opaque+dark → "#131313"; opaque+light → "#e9e9e9".
// Expected values pinned by local Node v24 host-language probes; NOT
// original-code runs.
use rewritten_rust::zen::spaces::get_browser_bg;

#[test]
fn unit_anchors_transparent_dark() {
    // Probe: transparent + dark — the platform is IRRELEVANT in this
    // branch (checked first).
    assert_eq!(get_browser_bg(true, true, "linux"), "rgba(0, 0, 0, 0.4)");
    assert_eq!(get_browser_bg(true, true, "macosx"), "rgba(0, 0, 0, 0.4)");
    assert_eq!(get_browser_bg(true, true, "winnt"), "rgba(0, 0, 0, 0.4)");
    assert_eq!(get_browser_bg(true, true, ""), "rgba(0, 0, 0, 0.4)");
}

#[test]
fn linux_light_branch_gh15334() {
    // Probe: transparent + light + linux — the gh-15334 branch: Linux has
    // no compositor material (macOS vibrancy / Windows Mica), so the
    // light theme keeps a 40%-white wash instead of full transparency.
    assert_eq!(
        get_browser_bg(true, false, "linux"),
        "rgba(255, 255, 255, 0.4)"
    );
}

#[test]
fn other_platforms_light_are_transparent() {
    // Probe: transparent + light + non-linux → "transparent" — the
    // comparison is `=== "linux"`, CASE-SENSITIVE.
    assert_eq!(get_browser_bg(true, false, "macosx"), "transparent");
    assert_eq!(get_browser_bg(true, false, "winnt"), "transparent");
    assert_eq!(get_browser_bg(true, false, "LINUX"), "transparent");
    assert_eq!(get_browser_bg(true, false, ""), "transparent");
    assert_eq!(get_browser_bg(true, false, "Linux "), "transparent");
}

#[test]
fn opaque_dark_and_light() {
    // Probe: opaque + dark → "#131313"; opaque + light → "#e9e9e9".
    assert_eq!(get_browser_bg(false, true, "linux"), "#131313");
    assert_eq!(get_browser_bg(false, true, "macosx"), "#131313");
    assert_eq!(get_browser_bg(false, false, "linux"), "#e9e9e9");
    assert_eq!(get_browser_bg(false, false, "winnt"), "#e9e9e9");
}

#[test]
fn strings_verbatim_bytes() {
    // The rgba strings carry SPACES after the commas — verbatim bytes
    // (CLI/output-verbatim rule): exact equality, no normalisation.
    assert_eq!(get_browser_bg(true, true, "x"), "rgba(0, 0, 0, 0.4)");
    assert_eq!(
        get_browser_bg(true, false, "linux"),
        "rgba(255, 255, 255, 0.4)"
    );
    // The hex strings are lowercase with '#'.
    assert_eq!(get_browser_bg(false, true, "x"), "#131313");
    assert_eq!(get_browser_bg(false, false, "x"), "#e9e9e9");
    assert_eq!(get_browser_bg(true, false, "x"), "transparent");
}

#[test]
fn total_coverage_of_the_decision_tree() {
    // All 2·2·(linux vs other) combinations render within the probe set.
    let outcomes: Vec<&str> = vec![
        get_browser_bg(true, true, "linux"),
        get_browser_bg(true, true, "other"),
        get_browser_bg(true, false, "linux"),
        get_browser_bg(true, false, "other"),
        get_browser_bg(false, true, "linux"),
        get_browser_bg(false, true, "other"),
        get_browser_bg(false, false, "linux"),
        get_browser_bg(false, false, "other"),
    ];
    let expected = [
        "rgba(0, 0, 0, 0.4)",
        "rgba(0, 0, 0, 0.4)",
        "rgba(255, 255, 255, 0.4)",
        "transparent",
        "#131313",
        "#131313",
        "#e9e9e9",
        "#e9e9e9",
    ];
    assert_eq!(outcomes, expected);
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        assert_eq!(
            get_browser_bg(true, false, "linux"),
            "rgba(255, 255, 255, 0.4)"
        );
        assert_eq!(get_browser_bg(false, false, "winnt"), "#e9e9e9");
        assert_eq!(get_browser_bg(true, true, "macosx"), "rgba(0, 0, 0, 0.4)");
    }
}
