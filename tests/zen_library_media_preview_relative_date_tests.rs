// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B379 (2026-12-20): backs queue Q1433 relativeDate — original
// src/zen/library/ZenLibraryMediaPreview.mjs:449-455. Ground
// truth: probe b379_probe.js 12/12 ALL PASS (pins R1-R12). The
// hidden siblings of the module (isOpen/item/fadeOut/step) are
// name-only (the B348 self-citation discipline).
#![forbid(unsafe_code)]

// Clean-room unit under test: `relative_date` — media_preview.rs.
// Порядок аргументов run_-хелпера структурно повторяет сигнатуру
// порта (класс B270 закрыт).
use rewritten_rust::zen::library::media_preview::relative_date;
use std::cell::RefCell;

/// Fixed "now" — the host extracts Date.now() (probe NOW).
const NOW: i64 = 1_700_000_000_000;
/// One day in epoch-ms (the ported MS_PER_DAY, i64 view for offsets).
const MS_DAY: i64 = 86_400_000;

fn run_relative_date(
    modified: i64,
    now_ms: i64,
    relative_day_format: &dyn Fn(f64, &str) -> String,
) -> String {
    relative_date(modified, now_ms, relative_day_format)
}

/// Recording seam: pushes (n, unit, negative-zero flag) per call —
/// the flag witnesses the -0/+0 distinction (probe R12): true ONLY
/// for negative zero (n == 0.0 AND sign bit set), false for any
/// other value (including plain negatives).
fn record(calls: &RefCell<Vec<(f64, String, bool)>>) -> impl Fn(f64, &str) -> String + '_ {
    move |n: f64, u: &str| {
        calls
            .borrow_mut()
            .push((n, u.to_string(), n == 0.0 && n.is_sign_negative()));
        format!("F({n},{u})")
    }
}

// R1 — today: modified == now → days = 0 → day leg → format(0, "day").
#[test]
fn behavioral_today_day() {
    let calls = RefCell::new(Vec::new());
    let out = run_relative_date(NOW, NOW, &record(&calls));
    assert_eq!(out, "F(0,day)");
    assert_eq!(*calls.borrow(), vec![(0.0, "day".to_string(), false)]);
}

// R2 — yesterday: days = -1 → day leg → format(-1, "day").
#[test]
fn behavioral_yesterday_day() {
    let calls = RefCell::new(Vec::new());
    let out = run_relative_date(NOW - MS_DAY, NOW, &record(&calls));
    assert_eq!(out, "F(-1,day)");
    assert_eq!(*calls.borrow(), vec![(-1.0, "day".to_string(), false)]);
}

// R3 — 6 days ago: abs = 6 < 7 → day leg → format(-6, "day").
#[test]
fn behavioral_six_days_day() {
    let calls = RefCell::new(Vec::new());
    let out = run_relative_date(NOW - 6 * MS_DAY, NOW, &record(&calls));
    assert_eq!(out, "F(-6,day)");
    assert_eq!(*calls.borrow(), vec![(-6.0, "day".to_string(), false)]);
}

// R4 — 7 days ago: abs = 7 >= 7 → WEEK leg, round(-7/7) = -1 →
// format(-1, "week").
#[test]
fn behavioral_seven_days_week() {
    let calls = RefCell::new(Vec::new());
    let out = run_relative_date(NOW - 7 * MS_DAY, NOW, &record(&calls));
    assert_eq!(out, "F(-1,week)");
    assert_eq!(*calls.borrow(), vec![(-1.0, "week".to_string(), false)]);
}

// R5 — 14 days ago: round(-14/7) = -2 → format(-2, "week").
#[test]
fn behavioral_fourteen_days_week() {
    let calls = RefCell::new(Vec::new());
    let out = run_relative_date(NOW - 14 * MS_DAY, NOW, &record(&calls));
    assert_eq!(out, "F(-2,week)");
    assert_eq!(*calls.borrow(), vec![(-2.0, "week".to_string(), false)]);
}

// R6 — the boundary: 6 days takes the DAY leg, 7 days the WEEK leg
// (the |days| >= 7 gate flips between the two calls).
#[test]
fn behavioral_boundary_six_seven() {
    let calls = RefCell::new(Vec::new());
    let a = run_relative_date(NOW - 6 * MS_DAY, NOW, &record(&calls));
    let b = run_relative_date(NOW - 7 * MS_DAY, NOW, &record(&calls));
    assert_eq!(a, "F(-6,day)");
    assert_eq!(b, "F(-1,week)");
    assert_eq!(
        *calls.borrow(),
        vec![
            (-6.0, "day".to_string(), false),
            (-1.0, "week".to_string(), false),
        ]
    );
}

// R7 — FUTURE 7 days: abs = 7 >= 7 → week leg, round(7/7) = 1 →
// format(1, "week") (the gate is on the ABSOLUTE value).
#[test]
fn behavioral_future_seven_week() {
    let calls = RefCell::new(Vec::new());
    let out = run_relative_date(NOW + 7 * MS_DAY, NOW, &record(&calls));
    assert_eq!(out, "F(1,week)");
    assert_eq!(*calls.borrow(), vec![(1.0, "week".to_string(), false)]);
}

// R8 — positive half-round: +2.5 days → Math.round(2.5) = 3 →
// format(3, "day") (ties toward +INFINITY — js_round).
#[test]
fn behavioral_round_positive_half() {
    let calls = RefCell::new(Vec::new());
    let out = run_relative_date(NOW + 216_000_000, NOW, &record(&calls));
    assert_eq!(out, "F(3,day)");
    assert_eq!(*calls.borrow(), vec![(3.0, "day".to_string(), false)]);
}

// R9 — negative half-round: -2.5 days → Math.round(-2.5) = -2 (JS
// ties toward +INFINITY; Rust f64::round would give -3 — the
// js_round helper mirrors JS) → format(-2, "day").
#[test]
fn behavioral_round_negative_half() {
    let calls = RefCell::new(Vec::new());
    let out = run_relative_date(NOW - 216_000_000, NOW, &record(&calls));
    assert_eq!(out, "F(-2,day)");
    assert_eq!(*calls.borrow(), vec![(-2.0, "day".to_string(), false)]);
}

// R10 — week-leg re-rounding, -10 days: round(-10/7) = round(-1.428)
// = -1 → format(-1, "week").
#[test]
fn behavioral_week_round_ten() {
    let calls = RefCell::new(Vec::new());
    let out = run_relative_date(NOW - 10 * MS_DAY, NOW, &record(&calls));
    assert_eq!(out, "F(-1,week)");
    assert_eq!(*calls.borrow(), vec![(-1.0, "week".to_string(), false)]);
}

// R11 — week-leg re-rounding, -11 days: round(-11/7) = round(-1.571)
// = -2 → format(-2, "week").
#[test]
fn behavioral_week_round_eleven() {
    let calls = RefCell::new(Vec::new());
    let out = run_relative_date(NOW - 11 * MS_DAY, NOW, &record(&calls));
    assert_eq!(out, "F(-2,week)");
    assert_eq!(*calls.borrow(), vec![(-2.0, "week".to_string(), false)]);
}

// R12 — near-zero: -0.3 days → Math.round(-0.3) = -0 → abs(-0) = 0
// < 7 → DAY leg. The seam carries f64: the recorded n is NEGATIVE
// ZERO (sign flag true, value equal to 0.0) — the -0/+0 distinction
// survives to the host (the Intl formatting of -0 is host-side).
// The mock string shows Rust's Display of -0.0 ("-0" — the Node
// probe witnesses the VALUE via JSON.stringify, which collapses -0
// to "0"; the two hosts differ in DISPLAY only, not in value).
#[test]
fn behavioral_negative_zero_day() {
    let calls = RefCell::new(Vec::new());
    let out = run_relative_date(NOW - 25_920_000, NOW, &record(&calls));
    assert_eq!(out, "F(-0,day)");
    let rec = calls.borrow();
    assert_eq!(rec.len(), 1);
    let (n, unit, negative_zero) = &rec[0];
    assert_eq!(*n, 0.0);
    assert!(n.is_sign_negative(), "the seam must receive -0, not +0");
    assert!(*negative_zero);
    assert_eq!(unit.as_str(), "day");
}
