// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B359 (2026-12-19): backs queue Q2299 pruneCache — original
// src/zen/share/ZenShareClient.sys.mjs:262. Ground
// truth: probe b359_probe.js 22/22 (pins P1-P11). The auth-header
// sibling (Q2290) is name-only (the B348 self-citation discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::share::client_ops::{prune_cache, ShareEntry};
use std::cell::RefCell;

fn mk(key: &str, created_at: Option<f64>, expires_at: Option<&str>) -> (String, ShareEntry) {
    (
        key.to_string(),
        ShareEntry {
            created_at,
            expires_at: expires_at.map(|s| s.to_string()),
        },
    )
}

fn keys(shares: &[(String, ShareEntry)]) -> Vec<String> {
    shares.iter().map(|(k, _)| k.clone()).collect()
}

fn parse_num(s: &str) -> Option<f64> {
    s.parse::<f64>().ok()
}

#[test]
fn unit_no_expiry_keeps_all() {
    // P1 — no expiry anywhere: everything survives (the seam
    // NEVER runs — the falsy leg).
    let mut shares = vec![mk("a", Some(5.0), None), mk("b", Some(1.0), None)];
    prune_cache(&mut shares, 100.0, |_| None);
    assert_eq!(keys(&shares), vec!["a", "b"]);
}

#[test]
fn unit_expired_dropped() {
    // P2 — the expired leg: parse < now -> dropped.
    let mut shares = vec![
        mk("live", Some(1.0), Some("200")),
        mk("dead", Some(2.0), Some("50")),
    ];
    prune_cache(&mut shares, 100.0, parse_num);
    assert_eq!(keys(&shares), vec!["live"]);
}

#[test]
fn behavioral_strict_greater() {
    // P3 — the STRICT >: parse == now -> DROPPED (not kept).
    let mut shares = vec![
        mk("eq", Some(1.0), Some("100")),
        mk("gt", Some(2.0), Some("101")),
    ];
    prune_cache(&mut shares, 100.0, parse_num);
    assert_eq!(keys(&shares), vec!["gt"]);
}

#[test]
fn behavioral_empty_expires_kept_seam_free() {
    // P4 — the falsy expiresAt: "" is kept, the seam NEVER runs
    // (the JS !entry.expiresAt truthiness leg).
    let calls = RefCell::new(0usize);
    let mut shares = vec![mk("e", Some(1.0), Some(""))];
    prune_cache(&mut shares, 100.0, |s: &str| {
        *calls.borrow_mut() += 1;
        parse_num(s)
    });
    assert_eq!(keys(&shares), vec!["e"]);
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn unit_invalid_dropped() {
    // P5 — the invalid date (the seam's None = NaN): filtered
    // (NaN > now is false).
    let mut shares = vec![
        mk("bad", Some(1.0), Some("not-a-date")),
        mk("good", Some(2.0), Some("150")),
    ];
    prune_cache(&mut shares, 100.0, parse_num);
    assert_eq!(keys(&shares), vec!["good"]);
}

#[test]
fn behavioral_sort_desc() {
    // P6 — the sort: createdAt DESC, missing -> 0.
    let mut shares = vec![
        mk("mid", Some(10.0), None),
        mk("old", Some(1.0), None),
        mk("no_date", None, None),
        mk("fresh", Some(99.0), None),
    ];
    prune_cache(&mut shares, 0.0, |_| None);
    assert_eq!(keys(&shares), vec!["fresh", "mid", "old", "no_date"]);
}

#[test]
fn edge_cap_200() {
    // P7 — the cap: 205 entries -> the top 200 survive (sorted
    // desc, createdAt 205..6; the oldest 5 dropped).
    let mut shares: Vec<(String, ShareEntry)> = (1..=205)
        .map(|i| mk(&format!("k{i}"), Some(i as f64), None))
        .collect();
    prune_cache(&mut shares, 0.0, |_| None);
    let ks = keys(&shares);
    assert_eq!(ks.len(), 200);
    assert_eq!(ks.first().expect("first"), "k205");
    assert_eq!(ks.last().expect("last"), "k6");
}

#[test]
fn behavioral_in_place_order() {
    // P8 — in-place order: delete-all + re-insert = the final
    // record order is the SORTED survivors (not insertion).
    let mut shares = vec![
        mk("z", Some(1.0), None),
        mk("m", Some(9.0), None),
        mk("a", Some(5.0), None),
    ];
    prune_cache(&mut shares, 0.0, |_| None);
    assert_eq!(keys(&shares), vec!["m", "a", "z"]);
}

#[test]
fn behavioral_stable_ties() {
    // P9 — stability: equal createdAt keep the insertion order
    // (the JS sort is stable; the Rust sort_by is stable).
    let mut shares = vec![mk("first", Some(7.0), None), mk("second", Some(7.0), None)];
    prune_cache(&mut shares, 0.0, |_| None);
    assert_eq!(keys(&shares), vec!["first", "second"]);
}

#[test]
fn edge_empty_record() {
    // P10 — the empty record: nothing rides.
    let mut shares: Vec<(String, ShareEntry)> = vec![];
    prune_cache(&mut shares, 0.0, |_| None);
    assert!(shares.is_empty());
}

#[test]
fn behavioral_seam_once_per_truthy() {
    // P11 — the seam runs ONCE per truthy expiresAt (the falsy
    // entry never parses).
    let calls = RefCell::new(0usize);
    let mut shares = vec![
        mk("a", Some(1.0), Some("150")),
        mk("b", Some(2.0), Some("")),
        mk("c", Some(3.0), Some("250")),
    ];
    prune_cache(&mut shares, 100.0, |s: &str| {
        *calls.borrow_mut() += 1;
        parse_num(s)
    });
    assert_eq!(*calls.borrow(), 2);
    assert_eq!(keys(&shares), vec!["c", "b", "a"]);
}
