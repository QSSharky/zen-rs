// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `initSpecificEngine(engines)` —
// `src/zen/welcome/ZenWelcome.mjs:490` (Q3166): the engine
// initialiser (the LOOP with PER-ENGINE try/catch isolation:
// the clone Result Ok → push seam; Err → the console.error seam
// AS DATA; the loop CONTINUES). Family import: get_engines
// (Q3165 — the read-side sibling: the pushed clones feed the
// list the reader filters; the B128 family-pair scheme). Pins
// from probe b139_probe.js P2/P4/P5/P6 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenWelcome.mjs:490 — the queue row Q3166 (exact
// line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::welcome::{get_engines, init_specific_engine};

/// Run the port; `throwing` marks the engines whose clone
/// FAILS; the record lands in `log`.
fn run(engines: &[u64], throwing: &[u64], log: &Rc<RefCell<Vec<String>>>) {
    let log_clone = Rc::clone(log);
    let log_push = Rc::clone(log);
    let log_err = Rc::clone(log);
    init_specific_engine(
        engines,
        move |engine| {
            log_clone.borrow_mut().push(format!("clone:{engine}"));
            if throwing.contains(&engine) {
                Err(format!("clone-fail:{engine}"))
            } else {
                Ok(engine * 100)
            }
        },
        move |cloned| {
            log_push.borrow_mut().push(format!("push:{cloned}"));
        },
        move |e| {
            log_err.borrow_mut().push(format!("consoleError:{e}"));
        },
    );
}

/// Independent reference (ZenWelcome.mjs:491-497) — the
/// contains-list formulation: each engine clones; a throwing
/// engine logs its error INSTEAD of pushing; the order follows
/// the input.
fn reference(engines: &[u64], throwing: &[u64]) -> Vec<String> {
    let mut rec = Vec::new();
    for engine in engines {
        rec.push(format!("clone:{engine}"));
        if throwing.contains(engine) {
            rec.push(format!("consoleError:clone-fail:{engine}"));
        } else {
            rec.push(format!("push:{}", engine * 100));
        }
    }
    rec
}

#[test]
fn unit_all_ok_in_order() {
    // P2a: each engine cloned + pushed IN ORDER.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[10, 11, 12], &[], &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "clone:10",
            "push:1000",
            "clone:11",
            "push:1100",
            "clone:12",
            "push:1200"
        ]
    );
}

#[test]
fn unit_per_engine_isolation() {
    // P2b: the middle engine THROWS — its error logs; the loop
    // CONTINUES (the third engine still clones+pushes).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[10, 11, 12], &[11], &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"consoleError:clone-fail:11".to_string()));
    assert!(rec.contains(&"push:1200".to_string()));
    assert!(!rec.contains(&"push:1100".to_string()));
}

#[test]
fn unit_error_to_console_not_rethrow() {
    // P2c/P5c: the caught exception travels to the log seam AS
    // DATA (the port does not propagate the failure).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[7], &[7], &log);
    assert_eq!(
        log.borrow().clone(),
        vec!["clone:7", "consoleError:clone-fail:7"]
    );
}

#[test]
fn unit_empty_no_effects() {
    // P2d: empty input → NO effects at all.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[], &[1, 2], &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_all_throwing_loop_survives() {
    // Edge: EVERY engine throws — the loop still visits all
    // (isolation is per-engine, never fatal).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[1, 2, 3], &[1, 2, 3], &log);
    let rec = log.borrow().clone();
    assert_eq!(
        rec.iter().filter(|e| e.starts_with("consoleError")).count(),
        3
    );
    assert!(!rec.iter().any(|e| e.starts_with("push:")));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The input × throwing matrix against the independent
    // reference.
    let inputs: Vec<Vec<u64>> = vec![vec![], vec![5], vec![1, 2, 3], vec![9, 9, 8]];
    for engines in inputs {
        for throwing in [vec![], vec![5], vec![1, 3], vec![9]] {
            let log = Rc::new(RefCell::new(Vec::new()));
            run(&engines, &throwing, &log);
            assert_eq!(
                log.borrow().clone(),
                reference(&engines, &throwing),
                "engines={engines:?} throwing={throwing:?}"
            );
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P4: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&[1, 2], &[2], &log);
        assert_eq!(log.borrow().clone(), reference(&[1, 2], &[2]), "i={i}");
    }
}

#[test]
fn security_handles_opaque_error_as_data() {
    // P5b/P5c: the engine handles travel VERBATIM through the
    // clone seam (u64::MAX); the error string is DATA (the
    // seam receives it, the port never interprets it).
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_c = Rc::clone(&log);
    let log_p = Rc::clone(&log);
    let log_e = Rc::clone(&log);
    init_specific_engine(
        &[u64::MAX],
        move |engine| {
            log_c.borrow_mut().push(format!("clone:{engine}"));
            Err(" arbitrary <script> payload ".to_string())
        },
        move |cloned| {
            log_p.borrow_mut().push(format!("push:{cloned}"));
        },
        move |e| {
            log_e.borrow_mut().push(format!("consoleError:{e}"));
        },
    );
    assert_eq!(
        log.borrow().clone(),
        vec![
            format!("clone:{}", u64::MAX),
            "consoleError: arbitrary <script> payload ".to_string()
        ]
    );
}

#[test]
fn family_link_read_side_get_engines() {
    // P6b: the read-vs-write pair — the clones pushed HERE feed
    // the list the sibling reader filters THERE (the _engines
    // field is host state: the write side pushes, the read side
    // receives data). Simulated chain: init pushes the clones
    // (handles 100/300), the reader then filters the resulting
    // list.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[1, 3], &[2], &log); // clones: 100, 300 (input 1, 3 — no throws)
    let engines = vec![
        (100_u64, "Google".to_string()),
        (300, "Wikipedia".to_string()),
    ];
    assert_eq!(get_engines(&engines), vec![100]);
}
