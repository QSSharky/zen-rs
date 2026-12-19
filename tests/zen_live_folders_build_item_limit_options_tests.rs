// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B355 (2026-12-19): backs queue Q1889 _buildItemLimitOptions —
// original src/zen/live-folders/providers/RssLiveFolder.sys.mjs:120.
// Ground truth: probe b355_probe.js 52/52 (pins L1-L9). The radio
// builder sibling (Q1888) is cited by its OWN bin; here it is
// name-only (the B348 lesson) except the composition witness L7.
#![forbid(unsafe_code)]

use rewritten_rust::zen::live_folders::{build_item_limit_options, LiveFolderOption};

fn values(opts: &[LiveFolderOption]) -> Vec<i64> {
    opts.iter()
        .map(|o| match o {
            LiveFolderOption::Radio(r) => r.value,
            LiveFolderOption::Separator => -1,
        })
        .collect()
}

fn checked_flags(opts: &[LiveFolderOption]) -> Vec<bool> {
    opts.iter()
        .map(|o| match o {
            LiveFolderOption::Radio(r) => r.checked,
            LiveFolderOption::Separator => false,
        })
        .collect()
}

#[test]
fn unit_entries_order() {
    // L1 — the entries [5,10,25,50] IN ORDER, count 4.
    let opts = build_item_limit_options(None);
    assert_eq!(opts.len(), 4);
    assert_eq!(values(&opts), [5, 10, 25, 50]);
}

#[test]
fn behavioral_l10n_verbatim() {
    // L2 — the l10n id VERBATIM on every entry.
    let opts = build_item_limit_options(None);
    for o in &opts {
        if let LiveFolderOption::Radio(r) = o {
            assert_eq!(r.l10n_id, "zen-live-folder-rss-option-item-limit-num");
        }
    }
}

#[test]
fn behavioral_args_per_entry() {
    // L3 — the args {limit: entry} per entry.
    let opts = build_item_limit_options(None);
    for (i, o) in opts.iter().enumerate() {
        if let LiveFolderOption::Radio(r) = o {
            let expected = [5, 10, 25, 50][i];
            assert_eq!(r.l10n_args.as_ref().unwrap().get("limit"), Some(&expected));
        }
    }
}

#[test]
fn behavioral_checked_per_entry() {
    // L4 — checked per entry: max_items Some(10) → ONLY 10
    // checked.
    let opts = build_item_limit_options(Some(10));
    assert_eq!(checked_flags(&opts), [false, true, false, false]);
}

#[test]
fn edge_all_unchecked_none() {
    // L5 — max_items None → ALL unchecked (the undefined state).
    let opts = build_item_limit_options(None);
    assert_eq!(checked_flags(&opts), [false, false, false, false]);
}

#[test]
fn behavioral_key_verbatim() {
    // L6 — the key "maxItems" VERBATIM on every entry.
    let opts = build_item_limit_options(None);
    for o in &opts {
        if let LiveFolderOption::Radio(r) = o {
            assert_eq!(r.key, "maxItems");
        }
    }
}

#[test]
fn behavioral_composition_equal() {
    // L7 — COMPOSITION: every entry is a radio record with the
    // sibling builder's field shape (value/args/key/type).
    let opts = build_item_limit_options(Some(25));
    for (i, o) in opts.iter().enumerate() {
        match o {
            LiveFolderOption::Radio(r) => {
                let entry = [5, 10, 25, 50][i];
                assert_eq!(r.type_, "radio");
                assert_eq!(r.value, entry);
                assert_eq!(r.key, "maxItems");
                assert_eq!(r.checked, entry == 25);
            }
            LiveFolderOption::Separator => panic!("no separator in the limit list"),
        }
    }
}

#[test]
fn purity_deterministic() {
    // L8 — purity x2.
    assert_eq!(
        build_item_limit_options(Some(5)),
        build_item_limit_options(Some(5))
    );
}

#[test]
fn edge_boundary_last() {
    // L9 — the boundary: max_items Some(50) → the LAST entry
    // checked.
    let opts = build_item_limit_options(Some(50));
    assert_eq!(checked_flags(&opts), [false, false, false, true]);
}
