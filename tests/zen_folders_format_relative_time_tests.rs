// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// P4 RETRO folders: per-branch tests for the clean-room
// `formatRelativeTime` port (queue Q1110, original
// `ZenFolders.mjs:6-30`). The port coexists with the UNTOUCHED
// incorrect host implementation in `folders_manager.rs` (P4 decision
// 2026-12-16, welcome lockWindowSize precedent). Baseline categories
// plus one test per bucket/guard branch and the IEEE quirks (NaN /
// Infinity / future timestamps) the original reproduces.

use rewritten_rust::zen::folders::format_relative_time;

/// Fixed "now" so the differences stay exact below 2^53.
const NOW: f64 = 1_700_000_000_000.0;

fn at(diff_ms: f64) -> String {
    format_relative_time(NOW, NOW - diff_ms)
}

#[test]
fn unit_just_now_under_a_minute() {
    // sec < 60 bucket: 0 ms, 999 ms, 59_999 ms.
    for diff in [0.0, 999.0, 59_999.0] {
        assert_eq!(at(diff), "Just now", "diff {diff}");
    }
}

#[test]
fn unit_minute_bucket_with_plurals() {
    assert_eq!(at(60_000.0), "1 minute ago");
    assert_eq!(at(119_999.0), "1 minute ago");
    assert_eq!(at(179_999.0), "2 minutes ago");
    assert_eq!(at(3_599_999.0), "59 minutes ago");
}

#[test]
fn unit_hour_bucket() {
    assert_eq!(at(3_600_000.0), "1 hour ago");
    assert_eq!(at(86_399_999.0), "23 hours ago");
}

#[test]
fn unit_day_bucket() {
    assert_eq!(at(86_400_000.0), "1 day ago");
    assert_eq!(at(2_591_999_999.0), "29 days ago");
}

#[test]
fn unit_month_bucket_has_no_upper_bound() {
    // day 30 → month 1; day 58 → still 1 month; 364 days → 12 months.
    assert_eq!(at(2_592_000_000.0), "1 month ago");
    assert_eq!(at(5_097_599_999.0), "1 month ago");
    assert_eq!(at(31_535_999_999.0), "12 months ago");
}

#[test]
fn contract_thresholds_are_exact_boundaries() {
    // The guard is `< 60`/`< 24`/`< 30` on the FLOORED value: the
    // boundary milliseconds belong to the NEXT bucket.
    assert_eq!(at(59_999.0), "Just now");
    assert_eq!(at(60_000.0), "1 minute ago");
    assert_eq!(at(3_599_999.0), "59 minutes ago");
    assert_eq!(at(3_600_000.0), "1 hour ago");
    assert_eq!(at(86_399_999.0), "23 hours ago");
    assert_eq!(at(86_400_000.0), "1 day ago");
    assert_eq!(at(2_591_999_999.0), "29 days ago");
    assert_eq!(at(2_592_000_000.0), "1 month ago");
}

#[test]
fn contract_strings_verbatim() {
    // "Just now" keeps the capital J and has no "ago"; the unit
    // strings are lowercase with the " ago" suffix.
    assert_eq!(at(0.0), "Just now");
    assert!(at(120_000.0).ends_with(" ago"));
    assert!(at(120_000.0).contains("minute"));
}

#[test]
fn edge_future_timestamp_is_just_now() {
    // A timestamp AFTER now makes the difference negative: the
    // seconds guard catches it (floor keeps it negative).
    for diff in [-1.0, -999.0, -60_000.0, -3_600_000.0] {
        assert_eq!(format_relative_time(NOW, NOW - diff), "Just now");
    }
}

#[test]
fn edge_floor_truncates_subunit_remainders() {
    // 119_999 ms is 1.999 minutes → floor gives 1, not 2.
    assert_eq!(at(119_999.0), "1 minute ago");
    // 3_599_999 ms is 59.999 minutes → 59 minutes.
    assert_eq!(at(3_599_999.0), "59 minutes ago");
}

#[test]
fn behavioral_independent_reference_over_table() {
    // Independent reference written in another style: integer Euclidean
    // division (equals floor division for the positive divisor here)
    // over the exact integer differences of the table.
    fn unit_ago(value: i128, unit: &str) -> String {
        let suffix = if value == 1 { "" } else { "s" };
        format!("{value} {unit}{suffix} ago")
    }
    fn reference(diff_ms: i128) -> String {
        let sec = diff_ms.div_euclid(1000);
        if sec < 60 {
            return "Just now".to_string();
        }
        let min = sec.div_euclid(60);
        if min < 60 {
            return unit_ago(min, "minute");
        }
        let hour = min.div_euclid(60);
        if hour < 24 {
            return unit_ago(hour, "hour");
        }
        let day = hour.div_euclid(24);
        if day < 30 {
            return unit_ago(day, "day");
        }
        unit_ago(day.div_euclid(30), "month")
    }

    let diffs: Vec<i128> = vec![
        0,
        999,
        59_999,
        60_000,
        119_999,
        179_999,
        3_599_999,
        3_600_000,
        5_097_599_999,
        86_399_999,
        86_400_000,
        2_591_999_999,
        2_592_000_000,
        31_535_999_999,
        -1,
        -60_000,
        -3_600_000,
    ];
    for diff in diffs {
        let result = format_relative_time(NOW, NOW - diff as f64);
        assert_eq!(result, reference(diff), "diff {diff}");
    }
}

#[test]
fn security_no_panic_and_ieee_quirks() {
    // NaN and the infinities fall through EVERY guard (every `<`
    // comparison is false) and reach the month arm — the original
    // prints exactly these strings, and so does the port.
    assert_eq!(format_relative_time(NOW, f64::NAN), "NaN months ago");
    assert_eq!(format_relative_time(f64::NAN, NOW), "NaN months ago");
    assert_eq!(
        format_relative_time(NOW, f64::NEG_INFINITY),
        "Infinity months ago",
        "NEG_INFINITY timestamp → positive infinity seconds"
    );
    assert_eq!(
        format_relative_time(f64::INFINITY, 0.0),
        "Infinity months ago"
    );
    // Huge finite values never panic (the >= 1e21 exponential-print
    // divergence is recorded in FINDINGS, not modeled).
    let huge = format_relative_time(1e300, 0.0);
    assert!(huge.ends_with("months ago"));
    assert!(!huge.is_empty());
    // The result is always a non-empty string.
    for diff in [0.0, -1.0, 1e15, f64::NAN] {
        assert!(!at(diff).is_empty());
    }
}

// Branch: the seconds guard — everything below 60 floored seconds,
// including the exact boundary, stays "Just now".
#[test]
fn branch_seconds_guard_catches_below_60() {
    assert_eq!(at(59_000.0), "Just now");
    assert_eq!(at(59_999.0), "Just now");
    assert_ne!(at(60_000.0), "Just now");
}

// Branch: the minutes guard — 59 floored minutes stay in the bucket,
// 60 flips to hours (singular).
#[test]
fn branch_minutes_guard_boundary() {
    assert_eq!(at(3_540_000.0), "59 minutes ago"); // 59 min exactly
    assert_eq!(at(3_599_999.0), "59 minutes ago"); // 59.999 min
    assert_eq!(at(3_600_000.0), "1 hour ago"); // the flip
}

// Branch: the hours guard — 23 floored hours stay, 24 flips to days.
#[test]
fn branch_hours_guard_boundary() {
    assert_eq!(at(82_800_000.0), "23 hours ago");
    assert_eq!(at(86_399_999.0), "23 hours ago");
    assert_eq!(at(86_400_000.0), "1 day ago");
}

// Branch: the days guard — 29 floored days stay, 30 flips to months.
#[test]
fn branch_days_guard_boundary() {
    assert_eq!(at(2_505_600_000.0), "29 days ago");
    assert_eq!(at(2_591_999_999.0), "29 days ago");
    assert_eq!(at(2_592_000_000.0), "1 month ago");
}

// Branch: the month arm — no final guard at all, any magnitude prints.
#[test]
fn branch_month_arm_is_unbounded() {
    assert_eq!(at(2_592_000_000.0), "1 month ago"); // 30 days
    assert_eq!(at(7_776_000_000.0), "3 months ago"); // 90 days
    assert_eq!(at(77_760_000_000.0), "30 months ago"); // 900 days
}

// Branch: the singular check is STRICT equality with 1 — NaN takes the
// plural suffix (NaN == 1 is false), giving "NaN months ago".
#[test]
fn branch_singular_check_is_strict_equality() {
    assert_eq!(at(60_000.0), "1 minute ago"); // singular
    assert_eq!(at(120_000.0), "2 minutes ago"); // plural
    assert_eq!(format_relative_time(NOW, f64::NAN), "NaN months ago");
    assert!(
        format_relative_time(NOW, f64::NAN).ends_with("s ago"),
        "NaN takes the plural suffix"
    );
}
