// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `composeModApiUrl` —
// `src/zen/mods/ZenMods.mjs:321` (Q2015 — size 4, the ZenMods
// «mod-theme naming» pair). Citation: ZenMods.mjs:321 — the queue
// row Q2015 (own line, exact — the B348 self-citation discipline:
// NO sibling file:line cites). Pins from probe b349_probe.js CA1–CA7
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::mods::lib::compose_mod_api_url;

fn run_compose_mod_api_url(mod_id: &str) -> String {
    compose_mod_api_url(mod_id)
}

/// The VERBATIM URL template (the B227 pin — pinned EXACTLY here).
const URL_PREFIX: &str = "https://zen-browser.github.io/theme-store/themes/";
const URL_SUFFIX: &str = "/theme.json";

#[test]
fn unit_verbatim_url_simple() {
    // CA1: the simple id — the EXACT verbatim URL.
    assert_eq!(
        run_compose_mod_api_url("my-mod"),
        "https://zen-browser.github.io/theme-store/themes/my-mod/theme.json"
    );
}

#[test]
fn unit_raw_ride_no_encoding() {
    // CA2: the RAW-RIDE quirk — special characters are NOT encoded
    // (space, slash, query, ampersand, equals ride verbatim — NO
    // encodeURIComponent in the original).
    assert_eq!(
        run_compose_mod_api_url("a b/c?x=1&y=2"),
        "https://zen-browser.github.io/theme-store/themes/a b/c?x=1&y=2/theme.json"
    );
}

#[test]
fn unit_empty_id_double_slash() {
    // CA3: the empty id — the DOUBLE SLASH segment (no validation
    // anywhere in the original).
    assert_eq!(
        run_compose_mod_api_url(""),
        "https://zen-browser.github.io/theme-store/themes//theme.json"
    );
}

#[test]
fn unit_cyrillic_raw() {
    // CA4: unicode (the established Cyrillic set) rides raw — no
    // normalization, no escaping.
    assert_eq!(
        run_compose_mod_api_url("Мод-тест"),
        "https://zen-browser.github.io/theme-store/themes/Мод-тест/theme.json"
    );
}

#[test]
fn unit_prefix_suffix_pin() {
    // CA5: the shape is fixed on both ends (the template constants).
    let url = run_compose_mod_api_url("k");
    assert!(url.starts_with(URL_PREFIX));
    assert!(url.ends_with(URL_SUFFIX));
}

#[test]
fn unit_theme_word_three_times() {
    // CA6: the word "theme" appears THREE times (theme-store segment
    // + themes segment + theme.json file — the original comment:
    // keeping theme is intentional, CI constraint).
    assert_eq!(run_compose_mod_api_url("k").matches("theme").count(), 3);
}

#[test]
fn unit_id_case_preserved() {
    // The id case rides as-is (no toLowerCase in the original —
    // the template interpolates verbatim).
    assert_eq!(
        run_compose_mod_api_url("MyMod"),
        format!("{URL_PREFIX}MyMod{URL_SUFFIX}")
    );
}

#[test]
fn purity_1000_deterministic() {
    // CA7: x1000 — deterministic.
    for i in 0..1000 {
        assert_eq!(
            run_compose_mod_api_url(&format!("id{i}")),
            format!("{URL_PREFIX}id{i}{URL_SUFFIX}"),
            "nondeterministic at i={i}"
        );
    }
}
