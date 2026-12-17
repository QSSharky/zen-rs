// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `handleTabUnpin(tab)` —
// `src/zen/folders/ZenFolders.mjs:862` (Q1150 — size 21): the
// tab-UNPIN method — the mirror of handleTabPin with THREE
// asymmetries (the removeProperty-FIRST, the NO-reset loop,
// the prepend target). Pins from probe b152_probe.js P5–P9
// (Node v24 host-language reimplementation; NOT original-code
// runs). Citation: ZenFolders.mjs:862 — the queue row Q1150
// (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::{handle_tab_pin, handle_tab_unpin};

/// The scenario — the group facts + the re-entrancy flag.
#[derive(Debug)]
struct Scen {
    group: Option<u64>,
    has_split_view: bool,
    pining_folder: bool,
    tabs: Vec<u64>,
}

fn run(s: &Scen, tab: u64, log: &Rc<RefCell<Vec<String>>>) -> bool {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    let l6 = Rc::clone(log);
    let l7 = Rc::clone(log);
    let l8 = Rc::clone(log);
    handle_tab_unpin(
        tab,
        s.pining_folder,
        move |t, prop| {
            l1.borrow_mut().push(format!("rmprop:{t}:{prop}"));
        },
        move |t| {
            l2.borrow_mut().push(format!("tab-group:{t}"));
            s.group
        },
        move |g, a| {
            l3.borrow_mut().push(format!("attr:{g}:{a}"));
            s.has_split_view
        },
        move |v| {
            l4.borrow_mut().push(format!("flag:{v}"));
        },
        move |g| {
            l5.borrow_mut().push(format!("tabs:{g}"));
            s.tabs.clone()
        },
        move |t| {
            l6.borrow_mut().push(format!("unpin:{t}"));
        },
        move |g| {
            l7.borrow_mut().push(format!("prepend:{g}"));
        },
        move || {
            l8.borrow_mut().push("invalidate".to_string());
        },
    )
}

/// Independent reference — a different shape producing the
/// expected record (the removeProperty fires UNCONDITIONALLY
/// first).
fn reference(s: &Scen, tab: u64) -> (bool, Vec<String>) {
    let mut log = vec![
        format!("rmprop:{tab}:--zen-folder-indent"),
        format!("tab-group:{tab}"),
    ];
    let group = match s.group {
        Some(g) => g,
        None => return (false, log),
    };
    log.push(format!("attr:{group}:split-view-group"));
    if !s.has_split_view || s.pining_folder {
        return (s.pining_folder, log);
    }
    log.push("flag:true".to_string());
    log.push(format!("tabs:{group}"));
    for &t in &s.tabs {
        // NO reset — the asymmetry vs pin; the self-continue
        // comes FIRST.
        if t != tab {
            log.push(format!("unpin:{t}"));
        }
    }
    log.push("flag:false".to_string());
    log.push(format!("prepend:{group}"));
    log.push("invalidate".to_string());
    (true, log)
}

#[test]
fn unit_rmprop_first_even_without_group() {
    // P5 (ASYMMETRY 1): the removeProperty("--zen-folder-indent")
    // fires FIRST — UNCONDITIONALLY, BEFORE the group guard:
    // even without a group the removal happens, then false.
    let s = Scen {
        group: None,
        has_split_view: true,
        pining_folder: false,
        tabs: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 5, &log);
    assert!(!got);
    assert_eq!(
        *log.borrow(),
        vec![
            "rmprop:5:--zen-folder-indent".to_string(),
            "tab-group:5".to_string(),
        ]
    );
}

#[test]
fn unit_full_sequence_no_reset_prepend() {
    // P6 (ASYMMETRIES 2+3): the FULL sequence — rmprop; flag
    // true; tabs read; NO reset for ANY tab (the self-continue
    // first); unpin others; flag false; PREPEND (not move);
    // invalidate; true.
    let s = Scen {
        group: Some(10),
        has_split_view: true,
        pining_folder: false,
        tabs: vec![7, 5, 9],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 5, &log);
    assert!(got);
    assert_eq!(
        *log.borrow(),
        vec![
            "rmprop:5:--zen-folder-indent".to_string(),
            "tab-group:5".to_string(),
            "attr:10:split-view-group".to_string(),
            "flag:true".to_string(),
            "tabs:10".to_string(),
            "unpin:7".to_string(),
            "unpin:9".to_string(), // self (5) skipped, NO reset
            "flag:false".to_string(),
            "prepend:10".to_string(),
            "invalidate".to_string(),
        ]
    );
}

#[test]
fn unit_flag_true_rmprop_then_flag() {
    // P7: the re-entrancy flag ALREADY true → the rmprop STILL
    // fires (it precedes the guard); then the FLAG return.
    let s = Scen {
        group: Some(10),
        has_split_view: true,
        pining_folder: true,
        tabs: vec![5],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 5, &log);
    assert!(got);
    assert_eq!(
        *log.borrow(),
        vec![
            "rmprop:5:--zen-folder-indent".to_string(),
            "tab-group:5".to_string(),
            "attr:10:split-view-group".to_string()
        ]
    );
}

#[test]
fn unit_pair_diff_family_pin() {
    // P8 (THE family pin): the SAME scenario through BOTH pair
    // members — pin resets SELF + moves; unpin NEVER resets +
    // prepends. The three asymmetries in one comparison.
    let s = Scen {
        group: Some(10),
        has_split_view: true,
        pining_folder: false,
        tabs: vec![7, 5, 9],
    };
    let log_pin = Rc::new(RefCell::new(Vec::new()));
    let log_unpin = Rc::new(RefCell::new(Vec::new()));
    // The pin side (its own harness — the folder re-export);
    // LOCAL copies so the closures never partially-move `s`.
    {
        let group = s.group;
        let has_split_view = s.has_split_view;
        let tabs = s.tabs.clone();
        let l1 = Rc::clone(&log_pin);
        let l2 = Rc::clone(&log_pin);
        let l3 = Rc::clone(&log_pin);
        let l4 = Rc::clone(&log_pin);
        let l5 = Rc::clone(&log_pin);
        let l6 = Rc::clone(&log_pin);
        let l7 = Rc::clone(&log_pin);
        let l8 = Rc::clone(&log_pin);
        handle_tab_pin(
            5,
            s.pining_folder,
            move |t| {
                l1.borrow_mut().push(format!("tab-group:{t}"));
                group
            },
            move |g, a| {
                l2.borrow_mut().push(format!("attr:{g}:{a}"));
                has_split_view
            },
            move |v| {
                l3.borrow_mut().push(format!("flag:{v}"));
            },
            move |g| {
                l4.borrow_mut().push(format!("tabs:{g}"));
                tabs.clone()
            },
            move |t| {
                l5.borrow_mut().push(format!("reset:{t}"));
            },
            move |t| {
                l6.borrow_mut().push(format!("pin:{t}"));
            },
            move |g| {
                l7.borrow_mut().push(format!("move:{g}"));
            },
            move || {
                l8.borrow_mut().push("invalidate".to_string());
            },
        );
    }
    run(&s, 5, &log_unpin);
    let pin_rec = log_pin.borrow().clone();
    let unpin_rec = log_unpin.borrow().clone();
    // Pin resets self; unpin never resets.
    assert!(pin_rec.contains(&"reset:5".to_string()), "pin={pin_rec:?}");
    assert!(
        !unpin_rec.iter().any(|e| e.starts_with("reset")),
        "unpin={unpin_rec:?}"
    );
    // Pin moves; unpin prepends.
    assert!(pin_rec.contains(&"move:10".to_string()), "pin={pin_rec:?}");
    assert!(
        unpin_rec.contains(&"prepend:10".to_string()),
        "unpin={unpin_rec:?}"
    );
    // Unpin's rmprop has NO pin counterpart.
    assert!(
        !pin_rec.iter().any(|e| e.starts_with("rmprop")),
        "pin={pin_rec:?}"
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (group presence × split-view × flag × tab
    // lists) against the independent reference.
    for group in [None, Some(10)] {
        for has_split_view in [false, true] {
            for pining_folder in [false, true] {
                for tabs in [vec![], vec![5], vec![7, 5, 9], vec![5, 5]] {
                    let s = Scen {
                        group,
                        has_split_view,
                        pining_folder,
                        tabs,
                    };
                    let log = Rc::new(RefCell::new(Vec::new()));
                    let got = run(&s, 5, &log);
                    let (want, want_log) = reference(&s, 5);
                    assert_eq!(got, want, "tabs={:?}", s.tabs);
                    assert_eq!(*log.borrow(), want_log, "tabs={:?}", s.tabs);
                }
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical result + record each time.
    let s = Scen {
        group: Some(10),
        has_split_view: true,
        pining_folder: false,
        tabs: vec![7, 5],
    };
    let (want_ret, want_log) = reference(&s, 5);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        let got = run(&s, 5, &log);
        assert_eq!(got, want_ret, "i={i}");
        assert_eq!(*log.borrow(), want_log, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX tab/group/tabs travel
    // verbatim (identities, never arithmetic); the self-tab
    // equality is a HANDLE match at MAX.
    let s = Scen {
        group: Some(u64::MAX),
        has_split_view: true,
        pining_folder: false,
        tabs: vec![u64::MAX - 1, u64::MAX],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, u64::MAX, &log);
    assert!(got);
    let rec = log.borrow().clone();
    assert!(rec.contains(&format!("rmprop:{}:--zen-folder-indent", u64::MAX)));
    assert!(rec.contains(&format!("unpin:{}", u64::MAX - 1)));
    // self (MAX): unpin NO.
    assert!(!rec.iter().any(|e| e == &format!("unpin:{}", u64::MAX)));
    assert!(rec.contains(&format!("prepend:{}", u64::MAX)));
}
