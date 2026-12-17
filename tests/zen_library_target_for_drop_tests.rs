// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `_targetForDrop(element)` —
// `src/zen/library/ZenLibraryDragAndDrop.mjs:19` (Q1394 — size 19):
// the nullish-coalescing drop-target resolution. Citation:
// ZenLibraryDragAndDrop.mjs:19 — the queue row Q1394 (exact line,
// no range). Pins from probe b166_probe.js T1–T7, P-T (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::search::when_filter_group;
use rewritten_rust::zen::library::target_for_drop::target_for_drop;
use rewritten_rust::zen::tabs::update_pinned_height;

/// The shared operation log — every seam call appends
/// «handle:operation»; the GLOBAL order is the pin (the probe SEQ
/// model).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rec(log: &Log, handle: u64, op: &str) {
    log.borrow_mut().push(format!("{handle}:{op}"));
}

/// The handle spaces (DISJOINT): the section 55; the element 41;
/// the trio siblings' handles 90 (update) / 91 (group).
const SECTION: u64 = 55;

/// The IN-TEST reference — the nullish coalescing as an explicit
/// match encoding; distinct code path from the unit's `unwrap_or`
/// (the `is_moving_tab` test template precedent).
fn ref_target(element: u64, answer: Option<u64>) -> u64 {
    match answer {
        Some(a) => a,
        None => element,
    }
}

/// Run the port over the scenario, logging the seam hop.
fn run_target(element: u64, answer: Option<u64>, log: &Log) -> u64 {
    let log2 = log.clone();
    target_for_drop(element, move |el| {
        rec(&log2, SECTION, &format!("realElementFor({el})"));
        answer
    })
}

#[test]
fn unit_answer_wins() {
    // T1: the seam's PRESENT answer takes over — Some(99) for
    // element 41 → 99 (the element never leaks past the guard).
    let log = new_log();
    assert_eq!(run_target(41, Some(99), &log), 99);
}

#[test]
fn unit_absent_falls_back_to_element() {
    // T2: the ABSENT answer (None — null/undefined) → the ELEMENT
    // fallback (41 stays 41).
    let log = new_log();
    assert_eq!(run_target(41, None, &log), 41);
}

#[test]
fn unit_element_forwarded_verbatim() {
    // T3: the element reaches the seam EXACTLY as passed — 0, 41
    // and u64::MAX all forward untouched (the port adds no
    // transformation; probe C2-style handle pin).
    let log = new_log();
    run_target(0, None, &log);
    run_target(41, None, &log);
    run_target(u64::MAX, None, &log);
    let got = log.borrow().clone();
    assert_eq!(
        got,
        vec![
            "55:realElementFor(0)".to_string(),
            "55:realElementFor(41)".to_string(),
            "55:realElementFor(18446744073709551615)".to_string(),
        ]
    );
}

#[test]
fn unit_seam_called_exactly_once() {
    // T4: EXACTLY ONE seam call per port call — the fallback path
    // NEVER retries (the `??` evaluates the left side once).
    let log = new_log();
    run_target(41, None, &log);
    assert_eq!(log.borrow().len(), 1);
    run_target(41, Some(99), &log);
    assert_eq!(log.borrow().len(), 2);
}

#[test]
fn unit_identity_answer() {
    // T5: the IDENTITY answer — Some(element) → element (the seam
    // may legitimately answer with the same handle).
    let log = new_log();
    assert_eq!(run_target(41, Some(41), &log), 41);
}

#[test]
fn unit_zero_answer_passes_through() {
    // T6 — THE `??` vs `||` PIN: only null/undefined fall back —
    // the falsy-but-present answer Some(0) PASSES THROUGH as the
    // result (a `||` port would have returned the element — the
    // strongest differential pin in the family).
    let log = new_log();
    assert_eq!(run_target(41, Some(0), &log), 0);
}

#[test]
fn unit_max_answer_passes_through() {
    // T7: the extreme present answer (u64::MAX) passes through.
    let log = new_log();
    assert_eq!(run_target(41, Some(u64::MAX), &log), u64::MAX);
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — 3 element handles × 2 answers = 6 combinations:
    // the port equals the IN-TEST reference on EVERY cell.
    let elements: [u64; 3] = [0, 41, u64::MAX];
    let answers: [Option<u64>; 2] = [Some(99), None];
    let mut combos = 0;
    for element in &elements {
        for &answer in &answers {
            let log = new_log();
            let got = run_target(*element, answer, &log);
            assert_eq!(
                got,
                ref_target(*element, answer),
                "element={element} answer={answer:?}"
            );
            combos += 1;
        }
    }
    assert_eq!(combos, 6);
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 runs of BOTH scenarios (A answer-wins, B
    // fallback) INTERLEAVED — results never deviate (the port holds
    // no state).
    let mut first_a: Option<u64> = None;
    let mut first_b: Option<u64> = None;
    for i in 0..1000 {
        let log_a = new_log();
        let a = run_target(41, Some(99), &log_a);
        let log_b = new_log();
        let b = run_target(41, None, &log_b);
        if i == 0 {
            first_a = Some(a);
            first_b = Some(b);
        } else {
            assert_eq!(Some(a), first_a);
            assert_eq!(Some(b), first_b);
        }
    }
    assert_eq!(first_a, Some(99));
    assert_eq!(first_b, Some(41));
}

#[test]
fn unit_security_inert_payloads() {
    // Inert payloads labeled: `<script>alert(1)</script>`,
    // `javascript:alert(1)`, `; rm -rf /` — represented as handles
    // on BOTH sides (element AND answer): the port never inspects
    // them; every payload handle passes through verbatim on its
    // side (the `is_moving_tab` inert-payload precedent).
    let payloads: [u64; 3] = [0xDEADBEEF, 0x534352495054, 0x726D2072662F];
    for p in &payloads {
        let log = new_log();
        assert_eq!(run_target(*p, Some(*p), &log), *p);
        let log2 = new_log();
        assert_eq!(run_target(*p, None, &log2), *p);
    }
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The trio siblings `updatePinnedHeight`
    // (`ZenEssentialsPromo.mjs:9` — imported BY NAME ONLY; the queue
    // row Q2982 citation lives in its own test binary) and
    // `whenFilterGroup` (`ZenLibrarySearchSection.mjs:19` — Q1655
    // in its own binary): the three units share NO state — an
    // adversarial interleaving never cross-wires (probe P-T2).
    let calls = Rc::new(RefCell::new(0usize));
    let seq: Vec<u64> = (0..10)
        .map(|i| {
            let c = calls.clone();
            update_pinned_height(move || {
                *c.borrow_mut() += 1;
            });
            target_for_drop(i, |_| if i % 2 == 0 { Some(77) } else { None })
        })
        .collect();
    let g = when_filter_group("t");
    // the delegation fired once per iteration…
    assert_eq!(*calls.borrow(), 10);
    // …the target answers alternated independently…
    assert_eq!(seq, vec![77, 1, 77, 3, 77, 5, 77, 7, 77, 9]);
    // …and the builder stayed intact.
    assert_eq!(g.options.len(), 3);
}
