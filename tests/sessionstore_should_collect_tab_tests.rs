// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::sessionstore::{should_collect_tab, TabDataParts};

/// Build a carrier over the fields `shouldCollectTab` reads directly
/// (`zenIsEmpty`, `groupId`, `zenSyncId`); the blank-check fields the
/// delegated `isBlankTabData` leg reads come from `entry_urls` and
/// `split_view_id`.
fn tab(
    zen_is_empty: bool,
    group_id: bool,
    zen_sync_id: bool,
    entry_urls: Vec<Option<String>>,
) -> TabDataParts {
    TabDataParts {
        zen_is_empty,
        group_id,
        zen_sync_id,
        split_view_id: false,
        entry_urls,
        zen_is_active_tab: false,
    }
}

fn url(value: &str) -> Option<String> {
    Some(value.to_string())
}

#[test]
fn missing_tab_data_is_not_collected() {
    // Observed contract (`ZenSessionManager.sys.mjs:766`): the `!tabData`
    // leg of the guard (:767) rejects undefined/null tab data — probe
    // `collect:undef` / `collect:null`. The consumer `:822` can feed
    // missing array elements, so the `Option` None leg is part of the
    // port's domain.
    assert!(!should_collect_tab(None));
}

#[test]
fn empty_tab_without_a_group_is_never_collected() {
    // The guard's right side `zenIsEmpty && !groupId` (:767) PRECEDES
    // the gh-12152 line: an empty tab without a group is rejected even
    // when it carries a sync id and even when its entries are real —
    // probe `collect:empty-guard`; the sync-id and real-url variants
    // pin that the guard alone decides.
    assert!(!should_collect_tab(Some(&tab(
        true,
        false,
        true,
        vec![url("about:blank")]
    ))));
    assert!(!should_collect_tab(Some(&tab(
        true,
        false,
        true,
        vec![url("http://x")]
    ))));
}

#[test]
fn empty_tab_with_a_group_follows_sync_and_blank() {
    // With a truthy `groupId` the guard passes and the gh-12152 line
    // decides: sync id wins (:771), otherwise the blank check runs —
    // probe `collect:zenIsEmpty-true-groupId` /
    // `collect:zenIsEmpty-true-groupId-blank-nosync`.
    assert!(should_collect_tab(Some(&tab(
        true,
        true,
        true,
        vec![url("about:blank")]
    ))));
    assert!(!should_collect_tab(Some(&tab(true, true, false, vec![]))));
    assert!(should_collect_tab(Some(&tab(
        true,
        true,
        false,
        vec![url("http://x")]
    ))));
}

#[test]
fn sync_id_short_circuits_the_blank_check() {
    // gh-12152 (:770-771): a truthy `zenSyncId` returns true BEFORE
    // `isBlankTabData` runs — blank entries do not demote a synced
    // tab — probe `collect:notempty-syncid` (also the empty-entries
    // variant, distinct blank legs).
    assert!(should_collect_tab(Some(&tab(
        false,
        false,
        true,
        vec![url("about:blank")]
    ))));
    assert!(should_collect_tab(Some(&tab(false, false, true, vec![]))));
}

#[test]
fn non_empty_without_sync_needs_a_non_blank_tab() {
    // Without a sync id the tab must be non-blank per
    // `isBlankTabData` (:771): a real url collects, a stand-in url and
    // empty entries do not — probe `collect:notempty-nonblank` /
    // `collect:notempty-blank-nosync`.
    assert!(should_collect_tab(Some(&tab(
        false,
        false,
        false,
        vec![url("http://x")]
    ))));
    assert!(!should_collect_tab(Some(&tab(
        false,
        false,
        false,
        vec![url("about:blank")]
    ))));
    assert!(!should_collect_tab(Some(&tab(false, false, false, vec![]))));
}

#[test]
fn group_flag_only_matters_when_the_tab_is_empty() {
    // The guard's left operand gates the whole right side: with
    // `zenIsEmpty` falsy the group flag is irrelevant and the
    // gh-12152 line decides directly — probe
    // `collect:zenIsEmpty-false-groupId-undef`.
    assert!(should_collect_tab(Some(&tab(false, false, true, vec![]))));
    assert!(should_collect_tab(Some(&tab(
        false,
        true,
        false,
        vec![url("http://x")]
    ))));
}

#[test]
fn adversarial_blank_variants_without_sync() {
    // Adversarial (distinct witnesses through the delegated blank
    // leg, all without a sync id): a bare `about:home` stand-in is
    // blank (host default `split_view_id: false`) → not collected;
    // the SAME url inside a two-entry tab is non-blank by the STRICT
    // count leg → collected; a case-misspelled `About:Blank` fails
    // every `==` comparison → non-blank → collected.
    assert!(!should_collect_tab(Some(&tab(
        false,
        false,
        false,
        vec![url("about:home")]
    ))));
    assert!(should_collect_tab(Some(&tab(
        false,
        false,
        false,
        vec![url("about:home"), url("http://x")]
    ))));
    assert!(should_collect_tab(Some(&tab(
        false,
        false,
        false,
        vec![url("About:Blank")]
    ))));
}
