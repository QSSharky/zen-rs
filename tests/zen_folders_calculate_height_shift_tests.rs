// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#calculateHeightShift(tabsContainer,
// selectedTabs)` — `src/zen/folders/ZenFolders.mjs:1694` (Q1179 —
// size 15): the height-shift measurement with the INVERTED
// early-return quirk (NON-EMPTY selection → 0, no reads). Pins
// from probe b153_probe.js P11–P13, P27–P28 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenFolders.mjs:1694 — the queue row Q1179 (exact
// line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::calculate_height_shift;

/// The scenario — the bounds values + the separator.
#[derive(Debug)]
struct Scen {
    bounds_container: f64,
    bounds_separator: f64,
    separator: Option<u64>,
}

fn run(
    s: &Scen,
    tabs_container: u64,
    selected_tabs: &[u64],
    log: &Rc<RefCell<Vec<String>>>,
) -> f64 {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    calculate_height_shift(
        tabs_container,
        selected_tabs,
        move |e| {
            l1.borrow_mut().push(format!("bounds:{e}"));
            if e == tabs_container {
                s.bounds_container
            } else {
                s.bounds_separator
            }
        },
        move |_| {
            l2.borrow_mut().push("sep-probe".to_string());
            s.separator
        },
    )
}

/// Independent reference — a different shape (early-return via
/// an explicit flag).
fn reference(s: &Scen, tabs_container: u64, selected_len: usize) -> (f64, Vec<String>) {
    let early = selected_len > 0;
    if early {
        return (0.0, vec![]);
    }
    let mut shift = s.bounds_container;
    let mut log = vec![format!("bounds:{tabs_container}")];
    if s.separator.is_some() {
        shift -= s.bounds_separator;
        log.push(format!("bounds:{}", s.separator.expect("sep")));
    }
    (shift, log)
}

#[test]
fn unit_empty_selection_measures() {
    // P11: the EMPTY selection → the measurement: the container
    // bounds MINUS the separator bounds.
    let s = Scen {
        bounds_container: 100.0,
        bounds_separator: 20.0,
        separator: Some(30),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 10, &[], &log);
    assert_eq!(got, 80.0);
    assert_eq!(
        *log.borrow(),
        vec![
            "bounds:10".to_string(),
            "sep-probe".to_string(),
            "bounds:30".to_string()
        ]
    );
}

#[test]
fn unit_nonempty_early_zero_inverted_quirk() {
    // P12: THE inverted quirk — a NON-EMPTY selection → return
    // 0 EARLY with ZERO bounds reads (the opposite of the
    // intuitive reading).
    let s = Scen {
        bounds_container: 100.0,
        bounds_separator: 20.0,
        separator: Some(30),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 10, &[7], &log);
    assert_eq!(got, 0.0);
    // The early return precedes ALL seam reads (the bounds AND
    // the separator probe) — the record stays EMPTY.
    assert!(log.borrow().is_empty(), "log={:?}", log.borrow());
}

#[test]
fn unit_no_separator_bounds_only() {
    // P13: the empty selection WITHOUT the separator → the
    // container bounds alone.
    let s = Scen {
        bounds_container: 42.0,
        bounds_separator: 0.0,
        separator: None,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 10, &[], &log);
    assert_eq!(got, 42.0);
    assert!(!log.borrow().iter().any(|e| e.starts_with("bounds:3")));
}

#[test]
fn unit_fractional_heights_f64_domain() {
    // The f64 domain mirrors the JS number heights — the
    // FRACTIONAL values survive the subtraction exactly.
    let s = Scen {
        bounds_container: 100.25,
        bounds_separator: 0.125,
        separator: Some(30),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 10, &[], &log);
    assert_eq!(got, 100.125);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (selection forms × separator) against the
    // independent reference.
    let selections: Vec<&[u64]> = vec![&[], &[7], &[7, 8]];
    for selected in selections {
        for separator in [None, Some(30)] {
            let s = Scen {
                bounds_container: 80.0,
                bounds_separator: 15.0,
                separator,
            };
            let log = Rc::new(RefCell::new(Vec::new()));
            let got = run(&s, 10, selected, &log);
            let (want, _) = reference(&s, 10, selected.len());
            assert!((got - want).abs() < 1e-12, "sel={selected:?}");
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls (both branches) — the identical result each
    // time.
    let s = Scen {
        bounds_container: 100.0,
        bounds_separator: 20.0,
        separator: Some(30),
    };
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        assert_eq!(run(&s, 10, &[], &log), 80.0, "i={i}");
        let log2 = Rc::new(RefCell::new(Vec::new()));
        assert_eq!(run(&s, 10, &[1], &log2), 0.0, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX container + separator
    // travel verbatim (identities, never arithmetic); the
    // handles stay DISTINCT (the harness distinguishes them by
    // identity).
    let s = Scen {
        bounds_container: 55.0,
        bounds_separator: 5.0,
        separator: Some(u64::MAX - 1),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, u64::MAX, &[], &log);
    assert_eq!(got, 50.0);
    let rec = log.borrow().clone();
    assert!(rec.contains(&format!("bounds:{}", u64::MAX)), "rec={rec:?}");
}
