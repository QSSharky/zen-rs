// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::sessionstore::{is_better_tab_data, TabDataParts};

/// Build a carrier over the fields `isBetterTabData` reads (through
/// the delegated blank check and the active-tab leg); the remaining
/// fields stay at their falsy defaults.
fn tab(entry_urls: Vec<Option<String>>, zen_is_active_tab: bool) -> TabDataParts {
    TabDataParts {
        zen_is_empty: false,
        group_id: false,
        zen_sync_id: false,
        split_view_id: false,
        entry_urls,
        zen_is_active_tab,
    }
}

fn url(value: &str) -> Option<String> {
    Some(value.to_string())
}

fn blank() -> TabDataParts {
    tab(vec![], false)
}

fn real() -> TabDataParts {
    tab(vec![url("http://x")], false)
}

#[test]
fn non_blank_candidate_beats_blank_kept() {
    // Observed contract (`ZenSessionManager.sys.mjs:805`): a blankness
    // mismatch returns `!candidateIsBlank` (:809) — the non-blank
    // candidate takes its place — probe
    // `better:candidate-nonblank-kept-blank`.
    assert!(is_better_tab_data(&real(), &blank()));
}

#[test]
fn blank_candidate_loses_to_non_blank_kept() {
    // The same mismatch arm in the other direction — probe
    // `better:candidate-blank-kept-nonblank`.
    assert!(!is_better_tab_data(&blank(), &real()));
}

#[test]
fn mismatch_dominates_the_active_flag() {
    // gh-14004 (:806-809): the mismatch arm runs BEFORE the active-tab
    // leg — an active blank candidate still loses to a non-blank kept
    // copy, and an inactive non-blank candidate still wins over a
    // blank kept copy (adversarial flag flips on both sides).
    assert!(!is_better_tab_data(&tab(vec![], true), &real()));
    assert!(is_better_tab_data(
        &tab(vec![url("http://x")], false),
        &blank()
    ));
}

#[test]
fn equal_blankness_uses_the_candidate_active_flag() {
    // With equal blankness the decision reduces to `!!candidate
    // ._zenIsActiveTab` (:811) — probe `better:both-blank-active` /
    // `better:both-blank-inactive`; the non-blank pair pins the same
    // leg on the other blankness side.
    assert!(is_better_tab_data(&tab(vec![], true), &blank()));
    assert!(!is_better_tab_data(&tab(vec![], false), &blank()));
    assert!(is_better_tab_data(
        &tab(vec![url("http://x")], true),
        &tab(vec![url("http://y")], false)
    ));
    assert!(!is_better_tab_data(
        &tab(vec![url("http://x")], false),
        &tab(vec![url("http://y")], false)
    ));
}

#[test]
fn kept_active_flag_is_irrelevant() {
    // The kept copy's own `_zenIsActiveTab` is never read (:811 reads
    // only the candidate) — a kept "active" copy loses to an inactive
    // non-blank candidate (adversarial, distinct witness).
    assert!(!is_better_tab_data(
        &tab(vec![url("http://x")], false),
        &tab(vec![url("http://y")], true)
    ));
    // Symmetrically on the blank side.
    assert!(!is_better_tab_data(&tab(vec![], false), &tab(vec![], true)));
}

#[test]
fn blankness_is_judged_through_the_stand_in_urls() {
    // The mismatch arm consumes `isBlankTabData` on BOTH copies
    // (:807-808): a split-view `about:home` is non-blank, so it beats
    // a bare `about:blank` kept copy — and the pair flipped the other
    // way round loses (probe-family witness through the real url set).
    let split_home = TabDataParts {
        split_view_id: true,
        entry_urls: vec![Some("about:home".to_string())],
        ..tab(vec![], false)
    };
    assert!(is_better_tab_data(&split_home, &blank()));
    assert!(!is_better_tab_data(&blank(), &split_home));
}

#[test]
fn symmetric_blank_pair_without_active_is_not_better() {
    // Family pin (equal blankness, inactive candidate): `!!undefined`
    // is false, the candidate does NOT take its place — probe
    // `better:both-blank-inactive`. The decision is stable across
    // repeated invocations (pure predicate, no carrier mutation).
    let candidate = blank();
    let kept = blank();
    assert!(!is_better_tab_data(&candidate, &kept));
    assert!(!is_better_tab_data(&candidate, &kept));
    assert!(is_better_tab_data(&real(), &kept));
}
