// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::sessionstore::{is_blank_tab_data, TabDataParts};

/// Build a carrier over the two fields `isBlankTabData` reads
/// (`entries` urls + `splitViewId`); the remaining fields stay at
/// their falsy defaults.
fn tab(entry_urls: Vec<Option<String>>, split_view_id: bool) -> TabDataParts {
    TabDataParts {
        zen_is_empty: false,
        group_id: false,
        zen_sync_id: false,
        split_view_id,
        entry_urls,
        zen_is_active_tab: false,
    }
}

fn url(value: &str) -> Option<String> {
    Some(value.to_string())
}

#[test]
fn empty_entries_is_blank_before_any_url_check() {
    // Observed contract (`ZenSessionManager.sys.mjs:780`): the `!entries.length`
    // leg (:783) returns blank for the empty array BEFORE the url
    // inspection runs — probe `blank:entries-empty`.
    assert!(is_blank_tab_data(&tab(vec![], false)));
}

#[test]
fn missing_or_falsy_entries_is_the_empty_vec() {
    // The `|| []` at :781 maps a missing/falsy `entries` to the empty
    // array, which the `!entries.length` leg then blanks — probe
    // `blank:entries-undef` / `blank:entries-null`. The host delivers
    // the empty vec for both legs.
    assert!(is_blank_tab_data(&tab(vec![], false)));
    assert!(is_blank_tab_data(&tab(vec![], true)));
}

#[test]
fn single_stand_in_urls_are_blank() {
    // `about:blank` and `about:privatebrowsing` (:789/:792) are blank
    // without any split-view condition — probe `blank:about-blank` /
    // `blank:about-privatebrowsing`.
    assert!(is_blank_tab_data(&tab(vec![url("about:blank")], false)));
    assert!(is_blank_tab_data(&tab(
        vec![url("about:privatebrowsing")],
        false
    )));
}

#[test]
fn home_and_newtab_need_a_falsy_split_view() {
    // `about:home` / `about:newtab` (:790-791) are blank ONLY with a
    // falsy `splitViewId` — probe `blank:about-home-nosplit` /
    // `blank:about-newtab-nosplit`.
    assert!(is_blank_tab_data(&tab(vec![url("about:home")], false)));
    assert!(is_blank_tab_data(&tab(vec![url("about:newtab")], false)));
}

#[test]
fn home_and_newtab_with_a_split_view_are_not_blank() {
    // The `&& !splitViewId` guard fails for a truthy split view —
    // probe `blank:about-home-split` (string) / `blank:about-newtab-split`
    // (number, truthiness pre-resolved by the host).
    assert!(!is_blank_tab_data(&tab(vec![url("about:home")], true)));
    assert!(!is_blank_tab_data(&tab(vec![url("about:newtab")], true)));
}

#[test]
fn blank_and_private_browsing_ignore_the_split_view() {
    // `about:blank` / `about:privatebrowsing` have no split-view
    // condition at all (:789/:792) — probe `blank:about-blank-split` /
    // `blank:privatebrowsing-split`.
    assert!(is_blank_tab_data(&tab(vec![url("about:blank")], true)));
    assert!(is_blank_tab_data(&tab(
        vec![url("about:privatebrowsing")],
        true
    )));
}

#[test]
fn two_or_more_entries_are_never_blank() {
    // `entries.length === 1` is STRICT (:784): any other count fails
    // the single-entry leg even when the first url is a stand-in —
    // probe `blank:two-entries`; the three-stand-in case pins the same
    // leg at count 3.
    assert!(!is_blank_tab_data(&tab(
        vec![url("about:blank"), url("http://x")],
        false
    )));
    assert!(!is_blank_tab_data(&tab(
        vec![url("about:blank"), url("about:home"), url("about:newtab"),],
        false,
    )));
}

#[test]
fn missing_url_is_not_blank() {
    // An entry without a string `url` fails every `==` comparison
    // (:786-792), so the single-entry leg returns false — probe
    // `blank:url-undef`. The host maps a missing url to `None`.
    assert!(!is_blank_tab_data(&tab(vec![None], false)));
    // A missing url does not blank a multi-entry tab either.
    assert!(!is_blank_tab_data(&tab(vec![None, url("http://x")], false)));
}

#[test]
fn non_stand_in_urls_are_not_blank() {
    // Real urls and near misses fail all four comparisons — probe
    // `blank:http` / `blank:about-blankk`. The comparisons are
    // case-sensitive string equalities, so the case variants and the
    // empty string miss too (adversarial, distinct witnesses).
    assert!(!is_blank_tab_data(&tab(vec![url("http://x")], false)));
    assert!(!is_blank_tab_data(&tab(vec![url("about:blankk")], false)));
    assert!(!is_blank_tab_data(&tab(vec![url("About:Blank")], false)));
    assert!(!is_blank_tab_data(&tab(vec![url("")], false)));
    assert!(!is_blank_tab_data(&tab(vec![url("about:blank ")], false)));
}

#[test]
fn family_pin_split_view_truthiness_is_the_host_bool() {
    // Family pin (same carrier, the sibling trio reads it too): the
    // split-view leg is a pure truthiness gate — `false` behaves like
    // the original's falsy `0`/`""` (probe `blank:about-home-split0`),
    // `true` like any truthy value. The stand-in url set stays
    // identical across the two flips; only the gate moves.
    let home = vec![url("about:home")];
    assert!(is_blank_tab_data(&tab(home.clone(), false)));
    assert!(!is_blank_tab_data(&tab(home.clone(), true)));
    let newtab = vec![url("about:newtab")];
    assert!(is_blank_tab_data(&tab(newtab.clone(), false)));
    assert!(!is_blank_tab_data(&tab(newtab, true)));
    // The count leg is independent of the gate: two entries stay
    // non-blank on both flip sides.
    let two = vec![url("about:home"), url("about:newtab")];
    assert!(!is_blank_tab_data(&tab(two.clone(), false)));
    assert!(!is_blank_tab_data(&tab(two, true)));
}
