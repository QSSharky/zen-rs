// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `joinDownloadStatus` —
// `src/zen/library/ZenLibraryUtils.sys.mjs:219-225` (Q1451 — size 7,
// the ZenLibraryUtils «download status» trio). Citation:
// ZenLibraryUtils.sys.mjs:219 — the queue row Q1451 (own line, exact
// — the B348 self-citation discipline: NO sibling file:line cites).
// Pins from probe b350_probe.js J1-J8 (Node host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::zen_library_utils::join_download_status;
use std::cell::RefCell;

fn run_join_download_status(
    parts: &[&str],
    format_download_string: &dyn Fn(&str, &str, &str) -> String,
) -> Option<String> {
    join_download_status(parts, format_download_string)
}

// J1: the three-part fold — LEFT-to-right, the key VERBATIM, 2 calls.
#[test]
fn unit_fold_three_parts_left_to_right() {
    let log = RefCell::new(Vec::<(String, String, String)>::new());
    let fmt = |id: &str, start: &str, end: &str| -> String {
        log.borrow_mut()
            .push((id.to_string(), start.to_string(), end.to_string()));
        format!("{start} + {end}")
    };
    let out = run_join_download_status(&["156 MB", "of", "1.07 GB"], &fmt);
    assert_eq!(out.as_deref(), Some("156 MB + of + 1.07 GB"));
    assert_eq!(
        *log.borrow(),
        vec![
            (
                "downloads-status-separator".to_string(),
                "156 MB".to_string(),
                "of".to_string()
            ),
            (
                "downloads-status-separator".to_string(),
                "156 MB + of".to_string(),
                "1.07 GB".to_string()
            ),
        ]
    );
}

// J7: the fold is LEFT-associative — the accumulated value rides as
// the NEXT start (order pin).
#[test]
fn unit_fold_left_associative_order() {
    let log = RefCell::new(Vec::<String>::new());
    let fmt = |_id: &str, start: &str, end: &str| -> String {
        log.borrow_mut().push(format!("{start}>{end}"));
        format!("{start}{end}")
    };
    let out = run_join_download_status(&["a", "b", "c", "d"], &fmt);
    assert_eq!(out.as_deref(), Some("abcd"));
    assert_eq!(
        *log.borrow(),
        vec!["a>b".to_string(), "ab>c".to_string(), "abc>d".to_string(),]
    );
}

// J6: two parts — ONE seam call with the exact {start, end} shape.
#[test]
fn behavioral_two_parts_one_seam_call() {
    let log = RefCell::new(Vec::<(String, String, String)>::new());
    let fmt = |id: &str, start: &str, end: &str| -> String {
        log.borrow_mut()
            .push((id.to_string(), start.to_string(), end.to_string()));
        "s".to_string()
    };
    let out = run_join_download_status(&["a", "b"], &fmt);
    assert_eq!(out.as_deref(), Some("s"));
    assert_eq!(
        *log.borrow(),
        vec![(
            "downloads-status-separator".to_string(),
            "a".to_string(),
            "b".to_string()
        )]
    );
}

// J2: the single part rides AS-IS — the seam runs ZERO times.
#[test]
fn edge_single_part_rides_as_is() {
    let calls = RefCell::new(0usize);
    let fmt = |_id: &str, _start: &str, _end: &str| -> String {
        *calls.borrow_mut() += 1;
        "X".to_string()
    };
    let out = run_join_download_status(&["only"], &fmt);
    assert_eq!(out.as_deref(), Some("only"));
    assert_eq!(*calls.borrow(), 0);
}

// J3: the EMPTY parts are dropped (filter TRUTHINESS) — the
// survivor rides as-is, zero calls.
#[test]
fn edge_empty_parts_drop_truthiness() {
    let calls = RefCell::new(0usize);
    let fmt = |_id: &str, _start: &str, _end: &str| -> String {
        *calls.borrow_mut() += 1;
        "X".to_string()
    };
    let out = run_join_download_status(&["", "a", ""], &fmt);
    assert_eq!(out.as_deref(), Some("a"));
    assert_eq!(*calls.borrow(), 0);
}

// J4: the QUIRK — an all-empty (or empty) parts array THROWS the
// reduce TypeError in JS; the port models the leg as None (panic
// forbidden — the function's own Option carries it).
#[test]
fn edge_all_empty_parts_answer_none() {
    let calls = RefCell::new(0usize);
    let fmt = |_id: &str, _start: &str, _end: &str| -> String {
        *calls.borrow_mut() += 1;
        "X".to_string()
    };
    assert_eq!(run_join_download_status(&[], &fmt), None);
    assert_eq!(run_join_download_status(&["", ""], &fmt), None);
    assert_eq!(*calls.borrow(), 0);
}

// J5: a whitespace part is TRUTHY — it SURVIVES the filter (no
// trim).
#[test]
fn edge_whitespace_part_survives_filter() {
    let joined = RefCell::new(Vec::<(String, String)>::new());
    let fmt = |_id: &str, start: &str, end: &str| -> String {
        joined
            .borrow_mut()
            .push((start.to_string(), end.to_string()));
        format!("{start}|{end}")
    };
    let out = run_join_download_status(&[" ", "a"], &fmt);
    assert_eq!(out.as_deref(), Some(" |a"));
    assert_eq!(*joined.borrow(), vec![(" ".to_string(), "a".to_string())]);
}

// Family contrast: the regime ladder — zero survivors (None leg),
// one (as-is), two (one call), three (two calls).
#[test]
fn family_regime_contrast_zero_to_three() {
    let calls = RefCell::new(0usize);
    let fmt = |_id: &str, start: &str, end: &str| -> String {
        *calls.borrow_mut() += 1;
        format!("{start}+{end}")
    };
    assert_eq!(run_join_download_status(&["", ""], &fmt), None);
    assert_eq!(
        run_join_download_status(&["", "a", ""], &fmt).as_deref(),
        Some("a")
    );
    assert_eq!(
        run_join_download_status(&["a", "b"], &fmt).as_deref(),
        Some("a+b")
    );
    assert_eq!(
        run_join_download_status(&["a", "b", "c"], &fmt).as_deref(),
        Some("a+b+c")
    );
    assert_eq!(*calls.borrow(), 3);
}

// J8: x1000 — deterministic (single-part ride + repeated fold).
#[test]
fn purity_1000_calls() {
    let fmt = |_id: &str, _start: &str, _end: &str| -> String { "X".to_string() };
    for i in 0..1000 {
        let part = format!("p{i}");
        assert_eq!(
            run_join_download_status(&[part.as_str()], &fmt).as_deref(),
            Some(part.as_str())
        );
    }
    let first = run_join_download_status(&["a", "b", "c"], &fmt);
    for _ in 0..1000 {
        assert_eq!(run_join_download_status(&["a", "b", "c"], &fmt), first);
    }
}
