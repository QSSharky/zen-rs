// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::about::is_rolling_version;

fn reference_is_rolling(version: &str) -> bool {
    // Independent test reference for `version.includes("t")`
    // (ZenAboutDialog static, zen-about.js:65): substring scan via a
    // different mechanism (`find` instead of `contains`), same contract.
    version.find('t').is_some()
}

#[test]
fn unit_rolling_and_stable_versions() {
    // Observed doc-comment example: Twilight display version "1.25t".
    assert!(is_rolling_version("1.25t"));
    // Stable version without the marker.
    assert!(!is_rolling_version("1.25"));
}

#[test]
fn edge_empty_case_and_positions() {
    // JS includes("")-style contract: empty string has no substring -> false.
    assert!(!is_rolling_version(""));
    // Case-sensitive: "T" is not "t".
    assert!(!is_rolling_version("T"));
    assert!(!is_rolling_version("TT"));
    // Single marker anywhere in the string counts.
    assert!(is_rolling_version("t"));
    assert!(is_rolling_version("at"));
    assert!(is_rolling_version("ta"));
    assert!(is_rolling_version("aTtB"));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cases = [
        "", "t", "T", "1.25t", "1.25", "tt", "zt", "tz", "v12.0b", "nightly", "roll", "Twilight",
        "1.25T", "t1.25t",
    ];
    for version in cases {
        assert_eq!(
            is_rolling_version(version),
            reference_is_rolling(version),
            "mismatch for {version:?}"
        );
    }
}

#[test]
fn security_payloads_are_pure_data() {
    // Inert payloads (labels, never executed): the substring scan has no
    // sink — no eval, no DOM, no URL interpretation. `<script>alert(1)</script>`
    // and `javascript:alert(1)` happen to contain 't' (in "script") and are
    // reported true purely as data; `; rm -rf /` contains no 't' -> false.
    // No panic on any input; pure scan over &str.
    assert!(is_rolling_version("<script>alert(1)</script>"));
    assert!(is_rolling_version("javascript:alert(1)"));
    assert!(!is_rolling_version("; rm -rf /"));
    assert!(!is_rolling_version("\u{1F600}")); // astral char, no 't'
    assert!(!is_rolling_version(&"x".repeat(100_000)));
}
