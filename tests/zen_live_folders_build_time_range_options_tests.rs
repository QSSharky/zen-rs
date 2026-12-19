// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B355 (2026-12-19): backs queue Q1891 _buildTimeRangeOptions —
// original src/zen/live-folders/providers/RssLiveFolder.sys.mjs:132
// (COMPLEX s=33 — per-branch tests: branch_hours/branch_days).
// Ground truth: probe b355_probe.js 52/52 (pins T1-T11). The
// radio builder sibling (Q1888) is name-only (the B348 lesson).
#![forbid(unsafe_code)]

use rewritten_rust::zen::live_folders::{build_time_range_options, LiveFolderOption};

const HOUR_MS: i64 = 3600000;
const DAY_MS: i64 = 86400000;

fn radio_at(opts: &[LiveFolderOption], idx: usize) -> &LiveFolderOption {
    opts.get(idx).expect("index in range")
}

#[test]
fn unit_count_seven() {
    // T1 — the count: all-time + separator + 5 entries = 7.
    assert_eq!(build_time_range_options(None).len(), 7);
}

#[test]
fn unit_all_time_first() {
    // T2 — the ALL-TIME entry FIRST: value 0, the id verbatim,
    // NO args, key timeRange, checked false on None.
    match radio_at(&build_time_range_options(None), 0) {
        LiveFolderOption::Radio(r) => {
            assert_eq!(r.type_, "radio");
            assert_eq!(r.key, "timeRange");
            assert_eq!(r.value, 0);
            assert_eq!(r.l10n_id, "zen-live-folder-time-range-all-time");
            assert_eq!(r.l10n_args, None);
            assert!(!r.checked);
        }
        LiveFolderOption::Separator => panic!("expected radio at 0"),
    }
}

#[test]
fn unit_separator_index_one() {
    // T3 — the SEPARATOR at index 1.
    assert!(matches!(
        radio_at(&build_time_range_options(None), 1),
        LiveFolderOption::Separator
    ));
}

#[test]
fn unit_entry_ms_values() {
    // T4 — the entry ms values: 1h/6h/12h/24h/3d.
    let opts = build_time_range_options(None);
    let ms: Vec<i64> = opts[2..]
        .iter()
        .map(|o| match o {
            LiveFolderOption::Radio(r) => r.value,
            LiveFolderOption::Separator => -1,
        })
        .collect();
    assert_eq!(
        ms,
        [HOUR_MS, 6 * HOUR_MS, 12 * HOUR_MS, 24 * HOUR_MS, 3 * DAY_MS]
    );
}

#[test]
fn branch_hours() {
    // T5 + branch_hours — the HOURS branch: 1h → the hours id +
    // {hours: 1} args (per-branch unit, complexity >20 rule).
    match radio_at(&build_time_range_options(None), 2) {
        LiveFolderOption::Radio(r) => {
            assert_eq!(r.l10n_id, "zen-live-folder-time-range-hours");
            assert_eq!(r.l10n_args.as_ref().unwrap().get("hours"), Some(&1));
            assert!(r.l10n_args.as_ref().unwrap().get("days").is_none());
        }
        LiveFolderOption::Separator => panic!("expected radio at 2"),
    }
}

#[test]
fn branch_days() {
    // T6 + branch_days — the DAYS branch: 3d → the days id +
    // {days: 3} args (the isDays = "days" in entry leg).
    match radio_at(&build_time_range_options(None), 6) {
        LiveFolderOption::Radio(r) => {
            assert_eq!(r.l10n_id, "zen-live-folder-time-range-days");
            assert_eq!(r.l10n_args.as_ref().unwrap().get("days"), Some(&3));
            assert!(r.l10n_args.as_ref().unwrap().get("hours").is_none());
        }
        LiveFolderOption::Separator => panic!("expected radio at 6"),
    }
}

#[test]
fn behavioral_checked_per_entry() {
    // T7 — checked per entry: time_range Some(6h ms) → ONLY 6h.
    let opts = build_time_range_options(Some(6 * HOUR_MS));
    let flags: Vec<bool> = opts[2..]
        .iter()
        .map(|o| match o {
            LiveFolderOption::Radio(r) => r.checked,
            LiveFolderOption::Separator => false,
        })
        .collect();
    assert_eq!(flags, [false, true, false, false, false]);
}

#[test]
fn unit_day_arithmetic() {
    // T8 — the arithmetic: DAY_MS = 24*HOUR_MS; 3d = 3*DAY_MS
    // (the VERBATIM constants).
    assert_eq!(DAY_MS, 24 * HOUR_MS);
    assert_eq!(3 * DAY_MS, 259200000);
}

#[test]
fn purity_deterministic() {
    // T9 — purity x2.
    assert_eq!(
        build_time_range_options(Some(0)),
        build_time_range_options(Some(0))
    );
}

#[test]
fn edge_all_time_checked_zero() {
    // T10 — the all-time checked edge: time_range Some(0) → the
    // all-time entry CHECKED (0 === 0 strict).
    match radio_at(&build_time_range_options(Some(0)), 0) {
        LiveFolderOption::Radio(r) => assert!(r.checked),
        LiveFolderOption::Separator => panic!("expected radio at 0"),
    }
}

#[test]
fn behavioral_entries_strictly_increasing() {
    // T11 — the entries order: 1h < 6h < 12h < 24h < 3d (the list
    // order is the display order).
    let opts = build_time_range_options(None);
    let ms: Vec<i64> = opts[2..]
        .iter()
        .map(|o| match o {
            LiveFolderOption::Radio(r) => r.value,
            LiveFolderOption::Separator => -1,
        })
        .collect();
    for w in ms.windows(2) {
        assert!(w[0] < w[1]);
    }
}

#[test]
fn behavioral_hours_branch_all() {
    // branch_hours exhaustive — the 1h/6h/12h/24h entries ALL
    // carry the hours id + hours args (the per-branch sweep).
    let opts = build_time_range_options(None);
    for idx in [2, 3, 4, 5] {
        match radio_at(&opts, idx) {
            LiveFolderOption::Radio(r) => {
                assert_eq!(r.l10n_id, "zen-live-folder-time-range-hours");
                assert!(r.l10n_args.as_ref().unwrap().contains_key("hours"));
            }
            LiveFolderOption::Separator => panic!("expected radio"),
        }
    }
}

#[test]
fn behavioral_days_branch_exclusive() {
    // branch_days exclusive — ONLY the 3d entry carries the days
    // id (the per-branch exclusivity).
    let opts = build_time_range_options(None);
    let days_count = opts[2..]
        .iter()
        .filter(|o| {
            matches!(o, LiveFolderOption::Radio(r)
                if r.l10n_id == "zen-live-folder-time-range-days")
        })
        .count();
    assert_eq!(days_count, 1);
}
