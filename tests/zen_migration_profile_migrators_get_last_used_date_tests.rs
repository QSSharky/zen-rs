// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::migration::get_last_used_date;

// Probe b261_probe.js 28/28 (pins D1-D7) — Node ground truth: the
// Math.max over the date list. The stat/path legs are host-side
// (B133): the port receives the resolved timestamps only.

#[test]
fn unit_no_mtime_returns_base() {
    // :111-119 — the base-only leg: super.getLastUsedDate() is the
    // single date, so the max IS the base (probe D1 golden 1000).
    assert_eq!(get_last_used_date(1000, None), 1000);
}

#[test]
fn unit_older_mtime_returns_base() {
    // :116-119 — the sidebar mtime OLDER than the base: the max
    // keeps the base (probe D2 golden 1000).
    assert_eq!(get_last_used_date(1000, Some(500)), 1000);
}

#[test]
fn unit_newer_mtime_returns_mtime() {
    // :116-119 — the sidebar mtime NEWER than the base: the max
    // takes the mtime (probe D3 golden 2000).
    assert_eq!(get_last_used_date(1000, Some(2000)), 2000);
}

#[test]
fn unit_equal_mtime_returns_same_value() {
    // :119 — equal timestamps: Math.max answers the same value
    // (probe D4 golden 1000).
    assert_eq!(get_last_used_date(1000, Some(1000)), 1000);
}

#[test]
fn unit_negative_base_pre_epoch() {
    // :119 — a pre-epoch base (negative ms) loses to a positive
    // mtime: the max is signed (probe D5 golden 0).
    assert_eq!(get_last_used_date(-5000, Some(0)), 0);
}

#[test]
fn unit_large_ms_values() {
    // :119 — large safe-integer ms values compare exactly (probe D6
    // golden: 1e15 vs 1e15+1 -> 1e15+1; i64 covers the Date range).
    assert_eq!(
        get_last_used_date(1_000_000_000_000_000, Some(1_000_000_000_000_001)),
        1_000_000_000_000_001
    );
}

#[test]
fn unit_pure_two_calls_identical() {
    // The port is PURE (no ambient state rides it): two identical
    // calls answer identically (probe D7).
    assert_eq!(
        get_last_used_date(777, Some(321)),
        get_last_used_date(777, Some(321))
    );
    assert_eq!(get_last_used_date(777, Some(321)), 777);
}
