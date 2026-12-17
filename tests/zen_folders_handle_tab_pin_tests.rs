// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `handleTabPin(tab)` —
// `src/zen/folders/ZenFolders.mjs:837` (Q1149 — size 24): the
// tab-PIN method (group guard + the re-entrancy flag + the
// reset-includes-self loop asymmetry). Pins from probe
// b152_probe.js P1–P4, P8–P9 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenFolders.mjs:837 — the queue row Q1149 (exact line, no
// ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::handle_tab_pin;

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
    handle_tab_pin(
        tab,
        s.pining_folder,
        move |t| {
            l1.borrow_mut().push(format!("tab-group:{t}"));
            s.group
        },
        move |g, a| {
            l2.borrow_mut().push(format!("attr:{g}:{a}"));
            s.has_split_view
        },
        move |v| {
            l3.borrow_mut().push(format!("flag:{v}"));
        },
        move |g| {
            l4.borrow_mut().push(format!("tabs:{g}"));
            s.tabs.clone()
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
    )
}

/// Independent reference — a different shape producing the
/// expected record.
fn reference(s: &Scen, tab: u64) -> (bool, Vec<String>) {
    let mut log = vec![format!("tab-group:{tab}")];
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
        // THE asymmetry: the reset fires for ALL tabs
        // INCLUDING self — before the continue.
        log.push(format!("reset:{t}"));
        if t != tab {
            log.push(format!("pin:{t}"));
        }
    }
    log.push("flag:false".to_string());
    log.push(format!("move:{group}"));
    log.push("invalidate".to_string());
    (true, log)
}

#[test]
fn unit_no_group_returns_false_zero_effects() {
    // P1: an absent group → return false; the attribute probe
    // NEVER fires (the guard reads only the group).
    let s = Scen {
        group: None,
        has_split_view: true,
        pining_folder: false,
        tabs: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 5, &log);
    assert!(!got);
    assert_eq!(*log.borrow(), vec!["tab-group:5".to_string()]);
}

#[test]
fn unit_guard_needs_split_view_flag_return() {
    // P2: a group WITHOUT split-view → the guard fails → the
    // FLAG input returns; no flag writes, no loop.
    let s = Scen {
        group: Some(10),
        has_split_view: false,
        pining_folder: false,
        tabs: vec![5],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 5, &log);
    assert!(!got);
    assert_eq!(
        *log.borrow(),
        vec![
            "tab-group:5".to_string(),
            "attr:10:split-view-group".to_string()
        ]
    );
}

#[test]
fn unit_full_sequence_reset_includes_self() {
    // P3+P8a: the FULL sequence — flag true; the tabs read;
    // per tab: reset ALWAYS (self INCLUDED), pin only others
    // (self SKIPPED via the continue); flag false; move;
    // invalidate; return true.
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
            "tab-group:5".to_string(),
            "attr:10:split-view-group".to_string(),
            "flag:true".to_string(),
            "tabs:10".to_string(),
            "reset:7".to_string(),
            "pin:7".to_string(),
            "reset:5".to_string(), // self: reset YES, pin NO
            "reset:9".to_string(),
            "pin:9".to_string(),
            "flag:false".to_string(),
            "move:10".to_string(),
            "invalidate".to_string(),
        ]
    );
}

#[test]
fn unit_reset_fires_for_solo_self_tab() {
    // The self-only tab list: the reset STILL fires (all tabs
    // including self), the pin NEVER does.
    let s = Scen {
        group: Some(10),
        has_split_view: true,
        pining_folder: false,
        tabs: vec![5],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 5, &log);
    assert!(got);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"reset:5".to_string()));
    assert!(!rec.iter().any(|e| e.starts_with("pin:")));
}

#[test]
fn unit_flag_true_guard_fails_returns_flag() {
    // P4: the re-entrancy flag ALREADY true → the guard fails
    // (!false) → returns the FLAG (true); zero writes/loop.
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
            "tab-group:5".to_string(),
            "attr:10:split-view-group".to_string()
        ]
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
    assert!(rec.contains(&format!("tab-group:{}", u64::MAX)));
    assert!(rec.contains(&format!("pin:{}", u64::MAX - 1)));
    // self (MAX): reset YES, pin NO.
    assert!(rec.contains(&format!("reset:{}", u64::MAX)));
    assert!(!rec.iter().any(|e| e == &format!("pin:{}", u64::MAX)));
}
