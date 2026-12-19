// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B357 (2026-12-19): backs queue Q1459 transferText — original
// src/zen/library/ZenLibraryUtils.sys.mjs:355. Ground truth: probe
// b357_probe.js 29/29 (pins T1-T14). The blocked sibling (Q1449) is
// name-only (the B348 self-citation discipline); the speedText Q1458
// + timeLeftText Q1456 siblings are cited by name/Q-id only.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::zen_library_utils::{transfer_text, ConvertedBytes};
use std::cell::RefCell;

const SEP: &str = " \u{00B7} ";

fn bytes(value: &str, unit: &str) -> ConvertedBytes {
    ConvertedBytes {
        value: value.to_string(),
        unit: unit.to_string(),
    }
}

// The host stand-in for `convertByteUnits` (the probe CONV map):
// 1000 -> 1.5 MB, 3000 -> 3 MB, 3072 -> 3000 KB (raw pairs — the
// const rule E0015 keeps `.into()` out of constants).
const CONV: [(u64, &str, &str); 3] = [(1000, "1.5", "MB"), (3000, "3", "MB"), (3072, "3000", "KB")];

fn conv_lookup(key: u64) -> ConvertedBytes {
    CONV.iter()
        .find(|(k, _, _)| *k == key)
        .map(|(_, value, unit)| bytes(value, unit))
        .expect("mapped bytes")
}

fn run(
    current: u64,
    total: u64,
    has_progress: bool,
    speed: bool,
    speed_text: impl FnOnce() -> String,
    time_left_text: impl FnOnce() -> String,
) -> String {
    transfer_text(
        current,
        total,
        has_progress,
        speed,
        conv_lookup,
        speed_text,
        time_left_text,
    )
}

#[test]
fn unit_no_progress_plain() {
    // T1 — the no-progress leg, speed false: rate "" DROPS
    // (filter(Boolean)) — no separator at all.
    assert_eq!(
        run(1000, 0, false, false, || "RATE".into(), || "LEFT".into()),
        "1.5 MB"
    );
}

#[test]
fn unit_no_progress_rate() {
    // T2 — the no-progress leg, speed true: rate SURVIVES.
    assert_eq!(
        run(1000, 0, false, true, || "10 KB/s".into(), || "LEFT".into()),
        format!("1.5 MB{SEP}10 KB/s")
    );
}

#[test]
fn unit_same_unit() {
    // T3 — the progress leg, SAME unit: the compact template.
    assert_eq!(
        run(1000, 3000, true, false, || "RATE".into(), || String::new()),
        "1.5/3 MB"
    );
}

#[test]
fn unit_diff_unit() {
    // T4 — the progress leg, DIFFERENT unit: the split template.
    assert_eq!(
        run(1000, 3072, true, false, || "RATE".into(), || String::new()),
        "1.5 MB/3000 KB"
    );
}

#[test]
fn unit_full_join() {
    // T5 — the progress leg with rate + left: the full join.
    assert_eq!(
        run(
            1000,
            3000,
            true,
            true,
            || "10 KB/s".into(),
            || "2 min".into()
        ),
        format!("1.5/3 MB{SEP}10 KB/s{SEP}2 min")
    );
}

#[test]
fn behavioral_convert_counts() {
    // T6 — convert call count: no-progress -> ONCE (current
    // only); progress -> TWICE (current + total), the bytes
    // forwarded VERBATIM.
    let calls1: RefCell<Vec<u64>> = RefCell::new(Vec::new());
    let f1 = |key: u64| {
        calls1.borrow_mut().push(key);
        conv_lookup(key)
    };
    let _ = transfer_text(
        1000,
        3000,
        false,
        false,
        f1,
        || String::new(),
        || String::new(),
    );
    let calls2: RefCell<Vec<u64>> = RefCell::new(Vec::new());
    let f2 = |key: u64| {
        calls2.borrow_mut().push(key);
        conv_lookup(key)
    };
    let _ = transfer_text(
        1000,
        3072,
        true,
        false,
        f2,
        || String::new(),
        || String::new(),
    );
    assert_eq!(*calls1.borrow(), vec![1000u64]);
    assert_eq!(*calls2.borrow(), vec![1000u64, 3072u64]);
}

#[test]
fn behavioral_speed_counts() {
    // T7 — speed_text closure: speed false -> ZERO calls; true ->
    // ONE call (the closures are DISTINCT literals — each borrows
    // the shared counter).
    let calls = RefCell::new(0usize);
    let _ = run(
        1000,
        0,
        false,
        false,
        || {
            *calls.borrow_mut() += 1;
            "R".to_string()
        },
        || String::new(),
    );
    let _ = run(
        1000,
        0,
        false,
        true,
        || {
            *calls.borrow_mut() += 1;
            "R".to_string()
        },
        || String::new(),
    );
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn behavioral_left_counts() {
    // T8 — time_left_text: no-progress -> ZERO calls; progress ->
    // ONE call.
    let calls = RefCell::new(0usize);
    let _ = run(
        1000,
        0,
        false,
        false,
        || String::new(),
        || {
            *calls.borrow_mut() += 1;
            "L".to_string()
        },
    );
    let _ = run(
        1000,
        3000,
        true,
        false,
        || String::new(),
        || {
            *calls.borrow_mut() += 1;
            "L".to_string()
        },
    );
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn unit_separator_code_point() {
    // T9 — the separator: SPACE + U+00B7 (MIDDLE DOT) + SPACE
    // (code point exact — the escape mirrors the JS literal).
    let out = run(1000, 0, false, true, || "R".into(), || String::new());
    let chars: Vec<char> = out.chars().collect();
    assert_eq!(chars[6], ' ');
    assert_eq!(chars[7], '\u{00B7}');
    assert_eq!(chars[8], ' ');
}

#[test]
fn behavioral_no_trailing_sep() {
    // T10 — filter(Boolean): the EMPTY rate part drops — NO
    // trailing separator (the no-progress plain leg has no SEP).
    let out = run(1000, 0, false, false, || "R".into(), || String::new());
    assert!(!out.contains(SEP));
}

#[test]
fn unit_strict_unit_eq() {
    // T11 — unit equality STRICT: "MB" vs "mb" — the SPLIT
    // template (case-sensitive ===).
    let out = transfer_text(
        1000,
        3000,
        true,
        false,
        |key| match key {
            1000 => bytes("1.5", "MB"),
            _ => bytes("3", "mb"),
        },
        || String::new(),
        || String::new(),
    );
    assert_eq!(out, "1.5 MB/3 mb");
}

#[test]
fn unit_templates_verbatim() {
    // T12 — the templates VERBATIM: the same-unit template has the
    // slash WITHOUT spaces + ONE space before the unit; the split
    // template keeps the unit next to the current value.
    assert_eq!(
        run(1000, 3000, true, false, || String::new(), || String::new()),
        "1.5/3 MB"
    );
    assert_eq!(
        run(1000, 3072, true, false, || String::new(), || String::new()),
        "1.5 MB/3000 KB"
    );
}

#[test]
fn purity_deterministic() {
    // T13 — identical inputs, identical outputs (x2).
    let run2 = || run(1000, 3000, true, true, || "R".into(), || "L".into());
    assert_eq!(run2(), run2());
    assert_eq!(run2(), format!("1.5/3 MB{SEP}R{SEP}L"));
}

#[test]
fn behavioral_bytes_forwarded() {
    // T14 — the bytes ride to the convert seam VERBATIM (capture).
    let calls: RefCell<Vec<u64>> = RefCell::new(Vec::new());
    let f = |key: u64| {
        calls.borrow_mut().push(key);
        conv_lookup(key)
    };
    let _ = transfer_text(
        1000,
        3072,
        true,
        false,
        f,
        || String::new(),
        || String::new(),
    );
    assert_eq!(*calls.borrow(), vec![1000u64, 3072u64]);
}
