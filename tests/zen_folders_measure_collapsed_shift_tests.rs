// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#measureCollapsedShift(tabsContainer,
// groupStart)` — `src/zen/folders/ZenFolders.mjs:1677` (Q1178 —
// size 16): the collapsed-shift measurement (the parseFloat
// truthiness branch; the falsy path DELEGATES to the sibling
// calculate_height_shift — the family-composition pin). Pins
// from probe b153_probe.js P6–P10, P27–P28 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenFolders.mjs:1677 — the queue row Q1178 (exact
// line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::{calculate_height_shift, measure_collapsed_shift};

/// A JS-faithful parseFloat mini-parser for the test host (the
/// leading-number scan; the failures → NaN).
fn js_parse_float(s: &str) -> f64 {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && (bytes[i] as char).is_whitespace() {
        i += 1;
    }
    let start = i;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
        i += 1;
    }
    s[start..i].parse::<f64>().unwrap_or(f64::NAN)
}

/// The scenario — the margin string + the two measurement APIs
/// + the separator presence.
#[derive(Debug)]
struct Scen {
    margin: String,
    rect_container: f64,
    rect_separator: f64,
    bounds_container: f64,
    bounds_separator: f64,
    separator: Option<u64>,
}

fn run(s: &Scen, tabs_container: u64, group_start: u64, log: &Rc<RefCell<Vec<String>>>) -> f64 {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    let l6 = Rc::clone(log);
    let l7 = Rc::clone(log);
    measure_collapsed_shift(
        tabs_container,
        group_start,
        move |g| {
            l1.borrow_mut().push(format!("margin:{g}:{}", s.margin));
            s.margin.clone()
        },
        move |m| {
            l2.borrow_mut().push(format!("parse:{m}"));
            js_parse_float(m)
        },
        move |g, v| {
            l3.borrow_mut().push(format!("set-margin:{g}:{v}"));
        },
        move |e| {
            l4.borrow_mut().push(format!("rect:{e}"));
            match s.separator {
                Some(_) => {
                    if e == tabs_container {
                        s.rect_container
                    } else {
                        s.rect_separator
                    }
                }
                None => s.rect_container,
            }
        },
        move |e| {
            l5.borrow_mut().push(format!("bounds:{e}"));
            if e == tabs_container {
                s.bounds_container
            } else {
                s.bounds_separator
            }
        },
        move |c| {
            l6.borrow_mut().push(format!("sep:{c}"));
            s.separator
        },
    )
}

/// Independent reference — a different shape (explicit truthiness
/// via the parsed number).
fn reference(s: &Scen, tabs_container: u64, group_start: u64) -> (f64, Vec<String>) {
    let mut log = vec![format!("margin:{group_start}:{}", s.margin)];
    log.push(format!("parse:{}", s.margin));
    let parsed = js_parse_float(&s.margin);
    let falsy = parsed == 0.0 || parsed.is_nan();
    if falsy {
        log.push("falsy".to_string());
        // The sibling path (its own record shape).
        if !s.separator.is_none() {
            return (s.bounds_container - s.bounds_separator, log);
        }
        return (s.bounds_container, log);
    }
    log.push(format!("set-margin:{group_start}:0px"));
    log.push(format!("rect:{tabs_container}"));
    let mut shift = s.rect_container;
    if let Some(sep) = s.separator {
        shift -= s.rect_separator;
        log.push(format!("rect-sep:{sep}"));
    }
    log.push(format!("set-margin:{group_start}:{}", s.margin));
    (shift, log)
}

#[test]
fn unit_empty_margin_sibling_delegation() {
    // P6: the margin "" → NaN falsy → the SIBLING path: NO
    // margin writes, the bounds measurement (with the separator
    // subtraction through the bounds API).
    let s = Scen {
        margin: String::new(),
        rect_container: 999.0,
        rect_separator: 999.0,
        bounds_container: 100.0,
        bounds_separator: 20.0,
        separator: Some(30),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 10, 20, &log);
    assert_eq!(got, 80.0);
    let rec = log.borrow().clone();
    assert!(
        !rec.iter().any(|e| e.starts_with("set-margin")),
        "rec={rec:?}"
    );
    assert!(
        rec.iter().any(|e| e.starts_with("bounds:10")),
        "rec={rec:?}"
    );
    assert!(
        rec.iter().any(|e| e.starts_with("bounds:30")),
        "rec={rec:?}"
    );
}

#[test]
fn unit_zero_px_margin_falsy() {
    // P7: "0px" → parseFloat 0 → FALSY (the JS truthiness on
    // zero) → the sibling path.
    let s = Scen {
        margin: "0px".to_string(),
        rect_container: 999.0,
        rect_separator: 0.0,
        bounds_container: 50.0,
        bounds_separator: 0.0,
        separator: None,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 10, 20, &log);
    assert_eq!(got, 50.0);
    assert!(!log.borrow().iter().any(|e| e.starts_with("set-margin")));
}

#[test]
fn unit_negative_margin_truthy_full_path() {
    // P8: "-5px" → −5 TRUTHY → the flush path with the ORDER:
    // margin read → parse → set "0px" → rect → rect-sep →
    // RESTORE "-5px".
    let s = Scen {
        margin: "-5px".to_string(),
        rect_container: 100.0,
        rect_separator: 20.0,
        bounds_container: 0.0,
        bounds_separator: 0.0,
        separator: Some(30),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 10, 20, &log);
    assert_eq!(got, 80.0);
    let rec = log.borrow().clone();
    let set_pos = rec
        .iter()
        .position(|e| e == "set-margin:20:0px")
        .expect("set 0px");
    let restore_pos = rec
        .iter()
        .position(|e| e == "set-margin:20:-5px")
        .expect("restore");
    assert!(set_pos < restore_pos, "rec={rec:?}");
    assert!(rec.iter().any(|e| e == "rect:30"), "rec={rec:?}");
}

#[test]
fn unit_no_separator_no_subtraction() {
    // P9: the truthy margin WITHOUT the separator → set → rect
    // → restore; NO subtraction.
    let s = Scen {
        margin: "10px".to_string(),
        rect_container: 77.0,
        rect_separator: 0.0,
        bounds_container: 0.0,
        bounds_separator: 0.0,
        separator: None,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 10, 20, &log);
    assert_eq!(got, 77.0);
    // ONE rect read only (the container — no separator rect).
    let rec = log.borrow().clone();
    assert_eq!(
        rec.iter().filter(|e| e.starts_with("rect:")).count(),
        1,
        "rec={rec:?}"
    );
}

#[test]
fn unit_abc_margin_falsy_sibling() {
    // P10: "abc" → NaN falsy → the sibling path (the odd
    // string still parses to NaN).
    let s = Scen {
        margin: "abc".to_string(),
        rect_container: 999.0,
        rect_separator: 0.0,
        bounds_container: 5.0,
        bounds_separator: 0.0,
        separator: None,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 10, 20, &log);
    assert_eq!(got, 5.0);
    assert!(!log.borrow().iter().any(|e| e.starts_with("set-margin")));
}

#[test]
fn unit_restore_verbatim_original_string() {
    // The restore writes the ORIGINAL margin string VERBATIM
    // («12.5px» — the fractional form survives).
    let s = Scen {
        margin: "12.5px".to_string(),
        rect_container: 30.0,
        rect_separator: 0.0,
        bounds_container: 0.0,
        bounds_separator: 0.0,
        separator: None,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 10, 20, &log);
    assert_eq!(got, 30.0);
    assert!(log.borrow().contains(&"set-margin:20:12.5px".to_string()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (margin forms × separator) against the
    // independent reference.
    let margins = ["", "0px", "-5px", "10px", "abc", "12.5px", "-0px"];
    for margin in margins {
        for separator in [None, Some(30)] {
            let s = Scen {
                margin: margin.to_string(),
                rect_container: 100.0,
                rect_separator: 25.0,
                bounds_container: 80.0,
                bounds_separator: 15.0,
                separator,
            };
            let log = Rc::new(RefCell::new(Vec::new()));
            let got = run(&s, 10, 20, &log);
            let (want, _) = reference(&s, 10, 20);
            assert!(
                (got - want).abs() < 1e-12,
                "margin={margin} sep={separator:?} got={got} want={want}"
            );
        }
    }
}

#[test]
fn family_pin_sibling_delegation_identical() {
    // THE family pin: the falsy-margin path delegates to
    // calculate_height_shift — calling the sibling DIRECTLY with
    // the same facts yields the IDENTICAL result.
    let s = Scen {
        margin: String::new(),
        rect_container: 0.0,
        rect_separator: 0.0,
        bounds_container: 100.0,
        bounds_separator: 20.0,
        separator: Some(30),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let via_measure = run(&s, 10, 20, &log);
    let sibling_log = Rc::new(RefCell::new(Vec::new()));
    let l1 = Rc::clone(&sibling_log);
    let l2 = Rc::clone(&sibling_log);
    let via_sibling = calculate_height_shift(
        10,
        &[],
        move |e| {
            l1.borrow_mut().push(format!("bounds:{e}"));
            if e == 10 {
                s.bounds_container
            } else {
                s.bounds_separator
            }
        },
        move |_| {
            l2.borrow_mut().push("sep".to_string());
            s.separator
        },
    );
    assert_eq!(via_measure, via_sibling);
    assert_eq!(via_measure, 80.0);
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls (both branches) — the identical result each
    // time.
    let s_truthy = Scen {
        margin: "-5px".to_string(),
        rect_container: 100.0,
        rect_separator: 20.0,
        bounds_container: 0.0,
        bounds_separator: 0.0,
        separator: Some(30),
    };
    let s_falsy = Scen {
        margin: String::new(),
        rect_container: 0.0,
        rect_separator: 0.0,
        bounds_container: 100.0,
        bounds_separator: 20.0,
        separator: Some(30),
    };
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        assert_eq!(run(&s_truthy, 10, 20, &log), 80.0, "i={i}");
        let log2 = Rc::new(RefCell::new(Vec::new()));
        assert_eq!(run(&s_falsy, 10, 20, &log2), 80.0, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX container/start/separator
    // travel verbatim (identities, never arithmetic).
    let s = Scen {
        margin: "10px".to_string(),
        rect_container: 42.0,
        rect_separator: 0.0,
        bounds_container: 0.0,
        bounds_separator: 0.0,
        separator: Some(u64::MAX - 1),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, u64::MAX, u64::MAX - 2, &log);
    assert_eq!(got, 42.0);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&format!("margin:{}:10px", u64::MAX - 2)),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&format!("rect:{}", u64::MAX - 1)),
        "rec={rec:?}"
    );
}
