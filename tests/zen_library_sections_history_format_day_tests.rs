// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#formatDay(day)` —
// src/zen/library/sections/ZenLibraryHistorySection.mjs:626-636
// (Q1619 — size 10): the day-label formatter — relative «days ago»
// for daysAgo <= 6, absolute date otherwise, first letter
// upper-cased. THREE ORDERED SEAMS (probe F12): the timestamp seam
// fires first, then exactly ONE format leg. Citation:
// ZenLibraryHistorySection.mjs:626 — the queue row Q1619 (own line,
// exact). Pins from probe b244_probe.js F1-F12 (Node v24
// host-language reimplementation; NOT original-code runs). The
// clock is an INPUT (B110/Q1552 now_ms precedent). FAMILY: the B244
// History data/format helpers.
use rewritten_rust::zen::library::sections::history::format_day;
use std::cell::RefCell;

const MS_PER_DAY: f64 = 86_400_000.0;
// The probe's day boundary: 1000 days of ms (F1-F12 all anchor here).
const START: i64 = 86_400_000_000;

struct Legs(RefCell<Vec<String>>);

fn call_format_day(
    day: i64,
    now_ms: i64,
    start_of_day_ms: i64,
    relative_out: &str,
    date_out: &str,
    legs: &Legs,
) -> String {
    let sod = |ms: i64| {
        legs.0.borrow_mut().push(format!("start_of_day:{ms}"));
        start_of_day_ms
    };
    let rel = |value: f64, unit: &str| {
        legs.0.borrow_mut().push(format!("relative:{value}:{unit}"));
        relative_out.to_string()
    };
    let dform = |day_arg: i64| {
        legs.0.borrow_mut().push(format!("date:{day_arg}"));
        date_out.to_string()
    };
    format_day(day, now_ms, &sod, &rel, &dform)
}

fn reference_days_ago(start_of_day_ms: i64, day: i64, now_ms: i64, legs: &Legs) -> f64 {
    // IN-TEST independent reference: the clock leg fires first
    // (:627 — the ORDERED seam), then the quotient over MS_PER_DAY.
    legs.0.borrow_mut().push(format!("start_of_day:{now_ms}"));
    let q = (start_of_day_ms as f64 - day as f64) / MS_PER_DAY;
    // Math.round re-derivation: half toward +inf; the -0 contract
    // (round(-0.5) = -0, round(-0.4) = -0 — probe F8). The
    // floor(x+0.5) form alone diverges only for doubles just below a
    // half-integer (probe F11: 0.49999999999999994) — UNREACHABLE
    // from integer-ms quotients (probe sweep: 16004 quotients, 0
    // divergences).
    let r = (q + 0.5).floor();
    if r == 0.0 && q < 0.0 {
        -0.0
    } else {
        r
    }
}

fn reference_capitalize(s: &str) -> String {
    // charAt(0).toLocaleUpperCase() + slice(1) — re-derived over
    // UTF-16 code units: the first UNIT carries the case (a lone
    // surrogate has NO mapping → identity; an astral head passes
    // through with its pair re-joined from unit 1), a BMP char takes
    // the Unicode uppercase (special casings included — probe F9).
    let units: Vec<u16> = s.encode_utf16().collect();
    if units.is_empty() {
        return String::new();
    }
    if units[0] >= 0xD800 {
        // Astral pair head (valid UTF-8 never yields a LONE
        // surrogate): identity — probe F9 Deseret/emoji pins.
        return s.to_string();
    }
    match char::from_u32(u32::from(units[0])) {
        Some(first) => {
            let mut upper: String = first.to_uppercase().collect();
            upper.push_str(&s[first.len_utf8()..]);
            upper
        }
        // Unreachable for valid UTF-8 (a lone low surrogate cannot
        // occur) — defensive identity.
        None => s.to_string(),
    }
}

fn reference_format_day(
    day: i64,
    now_ms: i64,
    start_of_day_ms: i64,
    relative_out: &str,
    date_out: &str,
    legs: &Legs,
) -> String {
    let days_ago = reference_days_ago(start_of_day_ms, day, now_ms, legs);
    let formatted = if days_ago <= 6.0 {
        legs.0
            .borrow_mut()
            .push(format!("relative:{}:day", -days_ago));
        relative_out.to_string()
    } else {
        legs.0.borrow_mut().push(format!("date:{day}"));
        date_out.to_string()
    };
    reference_capitalize(&formatted)
}

#[test]
fn unit_today_relative_zero() {
    // F1 (probe): day == the start-of-day boundary — the difference
    // 0 → daysAgo 0 → the RELATIVE branch; the negation -daysAgo of
    // +0 is NEGATIVE ZERO — the leg carries «-0» (the f64 seam
    // preserves the sign; the i64 ms day cannot).
    let legs = Legs(RefCell::new(Vec::new()));
    let result = call_format_day(START, START, START, "Today", "unused", &legs);
    assert_eq!(result, "Today");
    assert_eq!(
        legs.0.borrow().clone(),
        vec!["start_of_day:86400000000", "relative:-0:day"]
    );
}

#[test]
fn unit_yesterday_relative_one() {
    // F2 (probe): one day back — daysAgo 1 → relative(-1, "day").
    let legs = Legs(RefCell::new(Vec::new()));
    let result = call_format_day(
        START - 86_400_000,
        START,
        START,
        "Yesterday",
        "unused",
        &legs,
    );
    assert_eq!(result, "Yesterday");
    assert_eq!(
        legs.0.borrow().clone(),
        vec!["start_of_day:86400000000", "relative:-1:day"]
    );
}

#[test]
fn unit_boundary_six_relative() {
    // F3 (probe): the BOUNDARY — daysAgo 6 → 6 <= 6 → RELATIVE
    // (the literal 6 is the original's, :630).
    let legs = Legs(RefCell::new(Vec::new()));
    let result = call_format_day(
        START - 6 * 86_400_000,
        START,
        START,
        "6 days ago",
        "unused",
        &legs,
    );
    assert_eq!(result, "6 days ago");
    assert_eq!(
        legs.0.borrow().clone(),
        vec!["start_of_day:86400000000", "relative:-6:day"]
    );
}

#[test]
fn unit_seven_absolute() {
    // F4 (probe): daysAgo 7 → the ABSOLUTE branch — date_format
    // receives the day itself (85795200000 = START - 7 days).
    let legs = Legs(RefCell::new(Vec::new()));
    let result = call_format_day(
        START - 7 * 86_400_000,
        START,
        START,
        "unused",
        "december 11",
        &legs,
    );
    assert_eq!(result, "December 11");
    assert_eq!(
        legs.0.borrow().clone(),
        vec!["start_of_day:86400000000", "date:85795200000"]
    );
}

#[test]
fn unit_future_negative_days() {
    // F5 (probe): a FUTURE day — daysAgo -3 → -3 <= 6 → relative
    // with the negation +3 («in 3 days» territory — the host-side
    // formatter owns the wording).
    let legs = Legs(RefCell::new(Vec::new()));
    let result = call_format_day(
        START + 3 * 86_400_000,
        START,
        START,
        "in 3 days",
        "unused",
        &legs,
    );
    assert_eq!(result, "In 3 days");
    assert_eq!(
        legs.0.borrow().clone(),
        vec!["start_of_day:86400000000", "relative:3:day"]
    );
}

#[test]
fn unit_ties_toward_positive_infinity() {
    // F6/F7/F8 (probe): the Math.round ties — 1.5 → 2; -1.5 → -1
    // (toward +∞, NOT away from zero); -0.5 → -0 → the leg negation
    // +0 → «0» (the sign contract: round(-0.5) = -0).
    let f6 = Legs(RefCell::new(Vec::new()));
    call_format_day(START - 129_600_000, START, START, "rel2", "unused", &f6);
    assert_eq!(
        f6.0.borrow().clone().pop(),
        Some("relative:-2:day".to_string())
    );
    let f7 = Legs(RefCell::new(Vec::new()));
    call_format_day(START + 129_600_000, START, START, "rel1", "unused", &f7);
    assert_eq!(
        f7.0.borrow().clone().pop(),
        Some("relative:1:day".to_string())
    );
    let f8 = Legs(RefCell::new(Vec::new()));
    let result = call_format_day(START + 43_200_000, START, START, "rel0", "unused", &f8);
    assert_eq!(result, "Rel0");
    assert_eq!(
        f8.0.borrow().clone().pop(),
        Some("relative:0:day".to_string())
    );
}

#[test]
fn unit_capitalize_matrix() {
    // F9 (probe): the capitalize tail (:633) — empty stays empty;
    // BMP takes the Unicode uppercase (special casings: ß→SS,
    // U+FB01-ligature→FI); ASTRAL first characters pass through UNCHANGED (the
    // lone high surrogate has no case mapping); Cyrillic and mixed
    // cases follow the same rule.
    let cases: Vec<(&str, &str)> = vec![
        ("", ""),
        ("today", "Today"),
        ("ßeta", "SSeta"),
        ("\u{fb01}le", "FIle"),       // fi-ligature U+FB01 — special casing
        ("\u{10428}x", "\u{10428}x"), // Deseret small long I — identity
        ("яче", "Яче"),
        ("yESTERDAY", "YESTERDAY"),
        ("\u{1F600}happy", "\u{1F600}happy"), // emoji — identity
    ];
    for (input, expected) in cases {
        let legs = Legs(RefCell::new(Vec::new()));
        let result = call_format_day(START, START, START, input, "unused", &legs);
        assert_eq!(result, expected, "capitalize of «{input}»");
    }
}

#[test]
fn unit_leg_order() {
    // F12 (probe): the ORDERED seams — the timestamp leg fires
    // FIRST, then EXACTLY ONE format leg (relative OR date, never
    // both — the ternary picks one branch, :630-632).
    let rel_legs = Legs(RefCell::new(Vec::new()));
    call_format_day(
        START - 2 * 86_400_000,
        START,
        START,
        "rel",
        "unused",
        &rel_legs,
    );
    assert_eq!(
        rel_legs.0.borrow().clone(),
        vec!["start_of_day:86400000000", "relative:-2:day"]
    );
    let date_legs = Legs(RefCell::new(Vec::new()));
    call_format_day(
        START - 9 * 86_400_000,
        START,
        START,
        "unused",
        "old",
        &date_legs,
    );
    assert_eq!(
        date_legs.0.borrow().clone(),
        vec!["start_of_day:86400000000", "date:85622400000"]
    );
}

#[test]
fn unit_day_unit_literal() {
    // The VERBATIM unit literal «day» (:631) — port-owned, pinned
    // in EVERY relative leg (the seam argument carries it).
    for day_back in [0, 1, 3, 6] {
        let legs = Legs(RefCell::new(Vec::new()));
        call_format_day(
            START - day_back * 86_400_000,
            START,
            START,
            "out",
            "unused",
            &legs,
        );
        let last = legs.0.borrow().clone().pop();
        // Parenthesised cast: the negation applies to the f64 (so
        // day_back 0 yields NEGATIVE zero in the leg — the f64 sign
        // contract, F1); `(-day_back) as f64` would lose it (integer
        // -0 is +0).
        assert_eq!(last, Some(format!("relative:{}:day", -(day_back as f64))));
    }
}

#[test]
fn unit_clock_input_projection() {
    // The clock is an INPUT (B110/Q1552 precedent): the timestamp
    // seam receives EXACTLY now_ms — the port never reads an
    // internal clock. The seam's ANSWER (50000) — not the input —
    // drives the arithmetic: day = 50000 = the seam answer → the
    // difference 0 → daysAgo 0 → the relative branch with -0.
    let legs = Legs(RefCell::new(Vec::new()));
    call_format_day(50_000, 12_345, 50_000, "out", "unused", &legs);
    assert_eq!(
        legs.0.borrow().clone(),
        vec!["start_of_day:12345", "relative:-0:day"]
    );
}

#[test]
fn unit_extreme_days_no_overflow() {
    // SECURITY pin: i64 extremes — the f64 arithmetic never
    // overflows (the difference is computed in f64, :627-628); both
    // branches stay reachable. i64::MIN: the difference START minus
    // (i64::MIN as f64) is a huge POSITIVE quotient (≈ +1.07e11) →
    // > 6 → the ABSOLUTE branch. i64::MAX: the quotient ≈ -1.07e11
    // → <= 6 → the RELATIVE branch.
    let neg = Legs(RefCell::new(Vec::new()));
    let r1 = call_format_day(i64::MIN, START, START, "unused", "out", &neg);
    assert_eq!(r1, "Out");
    let pos = Legs(RefCell::new(Vec::new()));
    let r2 = call_format_day(i64::MAX, START, START, "out", "unused", &pos);
    assert_eq!(r2, "Out");
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference across the matrix —
    // result AND legs (days back/forward, tie fractions, both
    // outputs, clock values).
    let days = [
        START,
        START - 86_400_000,
        START - 6 * 86_400_000,
        START - 7 * 86_400_000,
        START + 3 * 86_400_000,
        START - 129_600_000,
        START + 129_600_000,
        START + 43_200_000,
        START - 2 * 86_400_000,
        START - 9 * 86_400_000,
    ];
    for day in days {
        for (relative_out, date_out) in [("Today", "unused"), ("unused", "dec 11")] {
            let port_legs = Legs(RefCell::new(Vec::new()));
            let port = call_format_day(day, START, START, relative_out, date_out, &port_legs);
            let ref_legs = Legs(RefCell::new(Vec::new()));
            let reference =
                reference_format_day(day, START, START, relative_out, date_out, &ref_legs);
            assert_eq!(port, reference, "day {day}");
            assert_eq!(
                port_legs.0.borrow().clone(),
                ref_legs.0.borrow().clone(),
                "legs day {day}"
            );
        }
    }
}

#[test]
fn unit_purity_repeat_1000() {
    // PURE — repeated calls give the identical answer (the seams are
    // deterministic mocks; no hidden state).
    for _ in 0..1000 {
        let legs = Legs(RefCell::new(Vec::new()));
        let result = call_format_day(
            START - 86_400_000,
            START,
            START,
            "Yesterday",
            "unused",
            &legs,
        );
        assert_eq!(result, "Yesterday");
        assert_eq!(
            legs.0.borrow().clone(),
            vec!["start_of_day:86400000000", "relative:-1:day"]
        );
    }
}
