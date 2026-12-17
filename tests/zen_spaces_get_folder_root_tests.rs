// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getFolderRoot(tab)` (inner function
// of organizeTabsToWorkspaceSections) —
// `src/zen/spaces/ZenSpaceManager.mjs:510` (Q2657): the folder-group
// chain walk with the tab fallback. Pins from probe b119_probe.js
// P1 (Node v24 host-language reimplementation with recording
// harness; NOT original-code runs).
use rewritten_rust::zen::spaces::get_folder_root;

fn reference_folder_root(tab: u64, chain: &[(u64, Option<u64>)]) -> u64 {
    // Independent test reference for
    // `let root = tab?.group; while (root?.group) { root = root?.group; }
    //  return root || tab;` (ZenSpaceManager.mjs:511-516): index-scan
    // walk over the precomputed chain table instead of the closure
    // loop.
    let group_of = |id: u64| -> Option<u64> {
        for &(node, parent) in chain {
            if node == id {
                return parent;
            }
        }
        None
    };
    let mut root = group_of(tab);
    loop {
        match root {
            Some(current) => match group_of(current) {
                Some(next) => root = Some(next),
                None => break,
            },
            None => break,
        }
    }
    match root {
        Some(r) => r,
        None => tab,
    }
}

fn chain() -> Vec<(u64, Option<u64>)> {
    // 1→2→3→(none): the probe P1 fixture.
    vec![(1, Some(2)), (2, Some(3)), (3, None)]
}

#[test]
fn unit_deep_chain_walks_to_top() {
    // P1a: 1→2→3 — the walk climbs to the topmost groupless node (3).
    let c = chain();
    assert_eq!(
        get_folder_root(1, |t| {
            c.iter().find(|&&(n, _)| n == t).and_then(|&(_, p)| p)
        }),
        3
    );
    assert_eq!(reference_folder_root(1, &c), 3);
}

#[test]
fn unit_no_group_returns_tab() {
    // P1b: the tab has NO group — root stays undefined; `root || tab`
    // returns the tab itself (3).
    let c = chain();
    assert_eq!(
        get_folder_root(3, |t| {
            c.iter().find(|&&(n, _)| n == t).and_then(|&(_, p)| p)
        }),
        3
    );
    assert_eq!(reference_folder_root(3, &c), 3);
}

#[test]
fn unit_mid_chain_stops_at_last() {
    // P1c: 1→2, and 2 has no group — the loop stops at 2 (the last
    // node WITH a group consumed; the walk ends at the groupless one).
    let c = vec![(1, Some(2)), (2, None)];
    assert_eq!(
        get_folder_root(1, |t| {
            c.iter().find(|&&(n, _)| n == t).and_then(|&(_, p)| p)
        }),
        2
    );
}

#[test]
fn unit_single_hop() {
    // P1d: 9→8 — one hop, 8 groupless → 8.
    let c = vec![(9, Some(8)), (8, None)];
    assert_eq!(
        get_folder_root(9, |t| {
            c.iter().find(|&&(n, _)| n == t).and_then(|&(_, p)| p)
        }),
        8
    );
}

#[test]
fn unit_reference_matches_across_domain() {
    // The port and the independent reference agree across the whole
    // probed domain (deep, mid, leaf, absent).
    let c = chain();
    for tab in [1_u64, 2, 3, 99] {
        assert_eq!(
            get_folder_root(tab, |t| {
                c.iter().find(|&&(n, _)| n == t).and_then(|&(_, p)| p)
            }),
            reference_folder_root(tab, &c),
            "tab={tab}"
        );
    }
}

#[test]
fn family_consumer_organize_tabs() {
    // P7a: getFolderRoot is organizeTabsToWorkspaceSections' inner
    // function (Q2656) — the root feeds the folder set; the witness:
    // two tabs of the SAME chain collapse to the SAME root.
    let c = chain();
    let go = |t: u64| c.iter().find(|&&(n, _)| n == t).and_then(|&(_, p)| p);
    let root_a = get_folder_root(1, go);
    let root_b = get_folder_root(2, go);
    assert_eq!(root_a, root_b); // both climb to 3
    assert_eq!(root_a, 3);
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results (the walk is pure for
    // a pure chain; no hidden state).
    let c = chain();
    for _ in 0..1000 {
        assert_eq!(
            get_folder_root(1, |t| {
                c.iter().find(|&&(n, _)| n == t).and_then(|&(_, p)| p)
            }),
            3
        );
    }
}

#[test]
fn security_no_surface() {
    // The domain is u64 handles + a pure chain seam: hostile handles
    // are inert data — an absent node reads as groupless (the tab
    // fallback). (A CYCLIC chain would loop forever in the ORIGINAL
    // too — the port is faithful, not defensive; the quirk is
    // recorded, not fixed.)
    let c = vec![(u64::MAX, None)];
    assert_eq!(
        get_folder_root(u64::MAX, |t| {
            c.iter().find(|&&(n, _)| n == t).and_then(|&(_, p)| p)
        }),
        u64::MAX
    );
    assert_eq!(get_folder_root(0, |_| None), 0);
}
