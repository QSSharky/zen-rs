// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::rc::Rc;

// Clean-room port of the private getter `updateVersion` (Q0411). Original
// `src/zen/about/zen-about.js:209-219`: `const update = this.update;` (:210)
// -> falsy guard -> "" (:211-213); version = update.displayVersion (:214);
// rolling check via isRollingVersion (:215) -> version += ` (${buildDate(
// update.buildID)})` (:216); return version (:218). Composes is_rolling_version
// (Q0398) and build_date (Q0399). Consumer: :296 (DOWNLOAD_AND_INSTALL
// textArgs version). None models a null `#updater` (:27/:202).
use rewritten_rust::zen::about::update_version;

fn reference_version(update: Option<&str>, display: &str, build_id: &str) -> String {
    // Independent reference mirroring :209-219; the build date is
    // re-implemented here with UTF-16 unit slices (JS slice semantics).
    if update.is_none() {
        return String::new();
    }
    let mut version = display.to_string();
    if version.contains('t') {
        let units: Vec<u16> = build_id.encode_utf16().collect();
        let part = |from: usize, to: usize| -> String {
            let end = to.min(units.len());
            if from >= end {
                return String::new();
            }
            String::from_utf16_lossy(&units[from..end])
        };
        let date = format!("{}-{}-{}", part(0, 4), part(4, 6), part(6, 8));
        version = format!("{version} ({date})");
    }
    version
}

fn counters() -> (Rc<Cell<usize>>, Rc<Cell<usize>>) {
    (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)))
}

#[test]
fn unit_none_returns_empty_without_reads() {
    let (display_reads, build_reads) = counters();
    let d = display_reads.clone();
    let b = build_reads.clone();
    // Guard (:211-213): nullish update -> "" before any property read.
    let result = update_version(
        None::<String>,
        move |_u: &String| {
            d.set(d.get() + 1);
            String::new()
        },
        move |_u: &String| {
            b.set(b.get() + 1);
            String::new()
        },
    );
    assert_eq!(result, "");
    assert_eq!(display_reads.get(), 0);
    assert_eq!(build_reads.get(), 0);
}

#[test]
fn unit_stable_version_verbatim_no_build_read() {
    let (display_reads, build_reads) = counters();
    let d = display_reads.clone();
    let b = build_reads.clone();
    // "1.25" carries no "t" (:215): the build-id read stays lazy (:216).
    let result = update_version(
        Some("updater-token".to_string()),
        move |_u: &String| {
            d.set(d.get() + 1);
            "1.25".to_string()
        },
        move |_u: &String| {
            b.set(b.get() + 1);
            "20261029120000".to_string()
        },
    );
    assert_eq!(result, "1.25");
    assert_eq!(display_reads.get(), 1);
    assert_eq!(build_reads.get(), 0);
}

#[test]
fn unit_rolling_appends_parenthesized_date() {
    let (display_reads, build_reads) = counters();
    let d = display_reads.clone();
    let b = build_reads.clone();
    // "1.25t" contains "t" (:215, is_rolling_version): version += " (" +
    // buildDate("20261029120000") + ")" (:216) = "1.25t (2026-10-29)".
    let result = update_version(
        Some("updater-token".to_string()),
        move |_u: &String| {
            d.set(d.get() + 1);
            "1.25t".to_string()
        },
        move |_u: &String| {
            b.set(b.get() + 1);
            "20261029120000".to_string()
        },
    );
    assert_eq!(result, "1.25t (2026-10-29)");
    assert_eq!(display_reads.get(), 1);
    assert_eq!(build_reads.get(), 1);
}

#[test]
fn contract_pinned_literals_and_order() {
    // Pinned: guard order (:210-213); rolling check = contains('t') via
    // is_rolling_version (Q0398 verbatim — case-sensitive, ANY position:
    // "test" is rolling, "TT"/"Т" are not); append shape " ({date})" verbatim
    // (:216); the bare version returns otherwise (:218).
    let cases = [
        ("1.25t", "20261029120000", "1.25t (2026-10-29)"),
        ("test", "20261029120000", "test (2026-10-29)"),
        ("t", "20261029120000", "t (2026-10-29)"),
        ("TT", "20261029120000", "TT"),
        ("Т", "20261029120000", "Т"),
        ("1.0.0", "20261029120000", "1.0.0"),
        ("", "20261029120000", ""),
    ];
    for (display, build_id, expected) in cases {
        let (display_reads, build_reads) = counters();
        let d = display_reads.clone();
        let b = build_reads.clone();
        let display_token = display.to_string();
        let build_token = build_id.to_string();
        let result = update_version(
            Some("updater-token".to_string()),
            move |_u: &String| {
                d.set(d.get() + 1);
                display_token.clone()
            },
            move |_u: &String| {
                b.set(b.get() + 1);
                build_token.clone()
            },
        );
        assert_eq!(result, expected, "display {display:?}");
        assert_eq!(display_reads.get(), 1);
        let rolling = display.contains('t');
        assert_eq!(
            build_reads.get(),
            usize::from(rolling),
            "display {display:?}"
        );
    }
}

#[test]
fn edge_case_domain_vs_reference() {
    // Domain: update present/absent x display versions x build ids (incl.
    // short/empty/unicode build ids exercising the UTF-16 slice semantics).
    let updates: Vec<Option<String>> = vec![None, Some("updater-token".to_string())];
    let displays = [
        "", "1.0", "1.25t", "t", "test", "TT", "Т", "1.0.0", "at", "ttt",
    ];
    let build_ids = [
        "20261029120000",
        "20261214",
        "123",
        "",
        "2026",
        "\u{1F600}2026102912",
        "20261029120000extra",
    ];
    for updater in &updates {
        for display in displays {
            for build_id in build_ids {
                let (display_reads, build_reads) = counters();
                let d = display_reads.clone();
                let b = build_reads.clone();
                let display_token = display.to_string();
                let build_token = build_id.to_string();
                let mine = update_version(
                    updater.clone(),
                    move |_u: &String| {
                        d.set(d.get() + 1);
                        display_token.clone()
                    },
                    move |_u: &String| {
                        b.set(b.get() + 1);
                        build_token.clone()
                    },
                );
                let reference = reference_version(updater.as_deref(), display, build_id);
                assert_eq!(mine, reference, "updater {updater:?} display {display:?}");
                assert_eq!(display_reads.get(), usize::from(updater.is_some()));
                let rolling = updater.is_some() && display.contains('t');
                assert_eq!(build_reads.get(), usize::from(rolling));
            }
        }
    }
}

#[test]
fn no_state_deterministic() {
    // The getter keeps no state: repeated reads of the same input give the
    // same output; the seams fire the expected number of times per read.
    let reads = Rc::new(Cell::new(0usize));
    let make_display = |counter: Rc<Cell<usize>>| {
        move |_u: &String| {
            counter.set(counter.get() + 1);
            "9.0t".to_string()
        }
    };
    let mut results = Vec::new();
    for _ in 0..50 {
        results.push(update_version(
            Some("updater-token".to_string()),
            make_display(reads.clone()),
            |_u: &String| "20261214093000".to_string(),
        ));
    }
    assert!(results.iter().all(|r| r == "9.0t (2026-12-14)"));
    assert_eq!(reads.get(), 50);
}

#[test]
fn adversarial_payloads_verbatim_no_panic() {
    // Unicode/huge/quote payloads in display and build id: no panics; the
    // rolling detection stays the verbatim ASCII 't' contains-check; the
    // append shape survives verbatim.
    let long_display = "x".repeat(10_000);
    let cases: Vec<(&str, &str)> = vec![
        ("quote'\"`\\-t", "20261029120000"),
        ("newline\n\t-t", "20261029120000"),
        ("<script>-t", "20261029120000"),
        (&long_display, "20261029120000"),
        ("ünïcödé-t", "\u{1F600}\u{1F600}\u{1F600}"),
        ("no-t-here", "<script>alert(1)</script>"),
    ];
    for (display, build_id) in cases {
        let result = update_version(
            Some("updater-token".to_string()),
            move |_u: &String| display.to_string(),
            move |_u: &String| build_id.to_string(),
        );
        let reference = reference_version(Some("updater-token"), display, build_id);
        assert_eq!(result, reference, "display {display:?}");
    }
}
