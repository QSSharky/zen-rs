// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B355 (2026-12-19): backs queue Q1893 options — original
// src/zen/live-folders/providers/RssLiveFolder.sys.mjs:166.
// Ground truth: probe b355_probe.js 52/52 (pins O1-O8). The port
// is NOT flat-exported (the live_folder stub `options` collision —
// the on_tab_ungrouped precedent): the import rides the module
// path. The builder siblings (Q1889/Q1891) are name-only (the
// B348 lesson) except the composition witnesses.
#![forbid(unsafe_code)]

use rewritten_rust::zen::live_folders::rss_provider::options;
use rewritten_rust::zen::live_folders::{
    build_item_limit_options, build_time_range_options, LiveFolderOption, SettingsOption,
};

#[test]
fn unit_three_entries() {
    // O1 — the 3-entry list.
    assert_eq!(options(None, None).len(), 3);
}

#[test]
fn unit_feedurl_shape() {
    // O2 — the feedURL entry: {l10nId, key} ONLY (no options leg).
    let opts = options(None, None);
    assert_eq!(opts[0].l10n_id, "zen-live-folder-rss-option-feed-url");
    assert_eq!(opts[0].key, "feedURL");
    assert_eq!(opts[0].options, None);
}

#[test]
fn behavioral_item_limit_nested() {
    // O3 — the item-limit entry: key + nested = the limit builder.
    let opts = options(Some(10), None);
    assert_eq!(opts[1].key, "maxItems");
    assert_eq!(opts[1].options, Some(build_item_limit_options(Some(10))));
}

#[test]
fn behavioral_time_range_nested() {
    // O4 — the time-range entry: key + nested = the time builder.
    let opts = options(None, Some(0));
    assert_eq!(opts[2].key, "timeRange");
    assert_eq!(opts[2].options, Some(build_time_range_options(Some(0))));
}

#[test]
fn behavioral_ids_verbatim() {
    // O5 — the ids VERBATIM (all three).
    let opts = options(None, None);
    let ids: Vec<&str> = opts.iter().map(|o| o.l10n_id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "zen-live-folder-rss-option-feed-url",
            "zen-live-folder-rss-option-item-limit",
            "zen-live-folder-rss-option-time-range",
        ]
    );
}

#[test]
fn behavioral_keys() {
    // O6 — the keys: feedURL / maxItems / timeRange.
    let opts = options(None, None);
    let keys: Vec<&str> = opts.iter().map(|o| o.key.as_str()).collect();
    assert_eq!(keys, ["feedURL", "maxItems", "timeRange"]);
}

#[test]
fn purity_deterministic() {
    // O7 — purity x2.
    assert_eq!(
        options(Some(5), Some(3600000)),
        options(Some(5), Some(3600000))
    );
}

#[test]
fn edge_feedurl_no_options_leg() {
    // O8 — the feedURL entry NEVER carries an options leg (the
    // shape is disjoint from the group entries).
    let opts: &[SettingsOption] = &options(None, None);
    assert_eq!(opts[0].options, None);
    assert!(matches!(opts[0], SettingsOption { options: None, .. }));
    // The group entries DO carry their nested legs (disjointness).
    assert!(opts[1].options.is_some());
    assert!(opts[2].options.is_some());
    // The nested lists are LiveFolderOption (radio/separator).
    let nested: &Vec<LiveFolderOption> = opts[1].options.as_ref().expect("nested");
    assert!(nested
        .iter()
        .all(|o| matches!(o, LiveFolderOption::Radio(_))));
}
