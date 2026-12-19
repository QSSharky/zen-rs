// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B380 (2026-12-20): backs queue Q1607 tabsByDay — original
// src/zen/library/sections/ZenLibraryHistorySection.mjs:412-424.
// Ground truth: probe b380_probe.js 10/10 (pins P1-P10). FAMILY:
// the B244 History data/format helpers (countVisits /
// withoutClosedId / withoutUrl / formatDay — the homogeneous easy
// core); the hidden siblings are name-only (the B348 self-citation
// discipline).
#![forbid(unsafe_code)]

// Clean-room unit under test: `tabs_by_day` — sections/history.rs.
// Порядок аргументов run_-хелпера структурно повторяет сигнатуру
// порта (класс B270 закрыт).
use rewritten_rust::zen::library::sections::history::tabs_by_day;
use std::cell::RefCell;

/// One day in epoch-ms (the i64 view of MS_PER_DAY for test dates).
const DAY: i64 = 86_400_000;

fn run_tabs_by_day(tabs: &[(u64, i64)], start_of_day: &dyn Fn(i64) -> i64) -> Vec<(i64, Vec<u64>)> {
    tabs_by_day(tabs, start_of_day)
}

/// Recording seam: day = date / DAY (div_euclid — floor for the
/// positive test domain), each call's date recorded (probe P7/P8).
fn record_seam(calls: &RefCell<Vec<i64>>) -> impl Fn(i64) -> i64 + '_ {
    move |date: i64| {
        calls.borrow_mut().push(date);
        date.div_euclid(DAY)
    }
}

// P1 — empty input: the loop never runs; empty result.
#[test]
fn behavioral_empty() {
    let calls = RefCell::new(Vec::new());
    let out = run_tabs_by_day(&[], &record_seam(&calls));
    assert!(out.is_empty());
    assert!(calls.borrow().is_empty());
}

// P2 — single tab: one group of one (the set leg).
#[test]
fn behavioral_single() {
    let calls = RefCell::new(Vec::new());
    let out = run_tabs_by_day(&[(7, 5 * DAY + 1)], &record_seam(&calls));
    assert_eq!(out, vec![(5, vec![7])]);
}

// P3 — two tabs SAME day: ONE group, two identities (the push leg).
#[test]
fn behavioral_same_day_push() {
    let calls = RefCell::new(Vec::new());
    let out = run_tabs_by_day(&[(1, 3 * DAY), (2, 3 * DAY + 999)], &record_seam(&calls));
    assert_eq!(out, vec![(3, vec![1, 2])]);
}

// P4 — two tabs DIFFERENT days: two groups, first-encounter order.
#[test]
fn behavioral_two_days() {
    let calls = RefCell::new(Vec::new());
    let out = run_tabs_by_day(&[(1, 10 * DAY), (2, 20 * DAY)], &record_seam(&calls));
    assert_eq!(out, vec![(10, vec![1]), (20, vec![2])]);
}

// P5 — INTERLEAVED days (A, B, A): keys [A, B] — insertion order;
// group A holds both identities (get-then-push on the existing key).
#[test]
fn behavioral_interleaved_insertion_order() {
    let calls = RefCell::new(Vec::new());
    let out = run_tabs_by_day(
        &[(1, 10 * DAY), (2, 20 * DAY), (3, 10 * DAY + 5)],
        &record_seam(&calls),
    );
    assert_eq!(out, vec![(10, vec![1, 3]), (20, vec![2])]);
}

// P6 — UNORDERED input days [300, 100]: keys [300, 100] — NOT
// sorted (a sorted-Map implementation diverges — observable quirk).
#[test]
fn behavioral_unsorted_keys_not_sorted() {
    let calls = RefCell::new(Vec::new());
    let out = run_tabs_by_day(
        &[(1, 300 * DAY + 1), (2, 100 * DAY + 2)],
        &record_seam(&calls),
    );
    assert_eq!(out, vec![(300, vec![1]), (100, vec![2])]);
}

// P7 — the seam fires ONCE PER TAB (no memoization, no skip).
#[test]
fn behavioral_seam_calls_once_per_tab() {
    let calls = RefCell::new(Vec::new());
    let out = run_tabs_by_day(
        &[(1, 10 * DAY), (2, 10 * DAY), (3, 20 * DAY)],
        &record_seam(&calls),
    );
    assert_eq!(calls.borrow().len(), 3);
    assert_eq!(out.len(), 2);
}

// P8 — the seam RECEIVES the date_ms values VERBATIM (host re-forms
// the Date — the format_day precedent).
#[test]
fn behavioral_seam_receives_dates() {
    let calls = RefCell::new(Vec::new());
    let _ = run_tabs_by_day(
        &[(1, 11 * DAY + 3), (2, 12 * DAY + 7)],
        &record_seam(&calls),
    );
    assert_eq!(*calls.borrow(), vec![11 * DAY + 3, 12 * DAY + 7]);
}

// P9 — group VALUES keep INPUT order within the day (stable push —
// NOT sorted by date; the caller sorts tabs newest-first UPSTREAM).
#[test]
fn behavioral_group_input_order() {
    let calls = RefCell::new(Vec::new());
    let out = run_tabs_by_day(
        &[(5, DAY + 3), (6, DAY + 1), (7, DAY + 2)],
        &record_seam(&calls),
    );
    assert_eq!(out, vec![(1, vec![5, 6, 7])]);
}

// P10 — scale: 100 tabs on 100 distinct days -> 100 groups of one,
// key order = input order (no accidental merging).
#[test]
fn behavioral_scale() {
    let calls = RefCell::new(Vec::new());
    let tabs: Vec<(u64, i64)> = (1..=100u64).map(|i| (i, i as i64 * DAY)).collect();
    let out = run_tabs_by_day(&tabs, &record_seam(&calls));
    assert_eq!(out.len(), 100);
    assert_eq!(out.first(), Some(&(1, vec![1])));
    assert_eq!(out.last(), Some(&(100, vec![100])));
    assert_eq!(calls.borrow().len(), 100);
}
