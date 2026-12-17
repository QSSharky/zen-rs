// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updateFolderIcon(group, state =
// "auto")` — `src/zen/folders/ZenFolders.mjs:1092` (Q1158 — size
// 18): the folder icon state updater. Pins from probe
// b149_probe.js P1–P5 (Node v24 host-language reimplementation;
// NOT original-code runs). Citation: ZenFolders.mjs:1092 — the
// queue row Q1158 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::icon_ops::update_folder_icon;

/// The scenario — the svg presence + the two boolean facts.
#[derive(Debug)]
struct Scen {
    svg: Option<u64>,
    collapsed: bool,
    has_active: bool,
}

fn run(s: &Scen, state: &str, log: &Rc<RefCell<Vec<String>>>) -> Vec<u64> {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let mut l4 = Rc::clone(log);
    update_folder_icon(
        7,
        state,
        move |_| {
            l1.borrow_mut().push("query-svg".to_string());
            s.svg
        },
        move |_| {
            l2.borrow_mut().push("collapsed".to_string());
            s.collapsed
        },
        move |g, a| {
            l3.borrow_mut().push(format!("has-active:{g}:{a}"));
            s.has_active
        },
        move |h, name, value| {
            l4.borrow_mut().push(format!("setattr:{h}:{name}:{value}"));
        },
    )
}

/// Independent reference — a different shape (explicit ternary
/// chains) producing the expected record.
fn reference(s: &Scen, state: &str) -> (Vec<String>, Vec<u64>) {
    let mut log = vec!["query-svg".to_string()];
    if s.svg.is_none() {
        return (log, Vec::new());
    }
    log.push("collapsed".to_string());
    let resolved: &str = if state == "auto" {
        if s.collapsed {
            "close"
        } else {
            "open"
        }
    } else {
        state
    };
    log.push(format!("setattr:5:state:{resolved}"));
    log.push("has-active:7:has-active".to_string());
    let active: &str = if s.has_active && s.collapsed {
        "true"
    } else {
        "false"
    };
    log.push(format!("setattr:5:active:{active}"));
    (log, Vec::new())
}

#[test]
fn unit_no_svg_returns_empty_no_writes() {
    // P1: an absent svg → the DEAD [] return; ZERO writes.
    let s = Scen {
        svg: None,
        collapsed: true,
        has_active: true,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, "auto", &log);
    assert!(got.is_empty());
    assert_eq!(*log.borrow(), vec!["query-svg".to_string()]);
}

#[test]
fn unit_auto_collapsed_resolves_close() {
    // P2: state "auto" + collapsed → "close".
    let s = Scen {
        svg: Some(5),
        collapsed: true,
        has_active: true,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, "auto", &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "query-svg".to_string(),
            "collapsed".to_string(),
            "setattr:5:state:close".to_string(),
            "has-active:7:has-active".to_string(),
            "setattr:5:active:true".to_string(),
        ]
    );
}

#[test]
fn unit_auto_expanded_resolves_open() {
    // P3: state "auto" + NOT collapsed → "open"; active "true"
    // needs BOTH hasActive AND collapsed → "false".
    let s = Scen {
        svg: Some(5),
        collapsed: false,
        has_active: true,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, "auto", &log);
    assert!(log.borrow().contains(&"setattr:5:state:open".to_string()));
    assert!(log.borrow().contains(&"setattr:5:active:false".to_string()));
}

#[test]
fn unit_explicit_state_verbatim() {
    // P4: an EXPLICIT state passes VERBATIM (no auto resolution).
    let s = Scen {
        svg: Some(5),
        collapsed: true,
        has_active: false,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, "custom", &log);
    assert!(log.borrow().contains(&"setattr:5:state:custom".to_string()));
}

#[test]
fn unit_active_requires_both_conditions() {
    // P5: active "true" needs hasActive AND collapsed — each
    // failing condition alone yields "false".
    let cases = [
        (true, false, false), // collapsed, no active → false
        (false, true, false), // expanded, active → false
        (true, true, true),   // both → true
    ];
    for (collapsed, has_active, want) in cases {
        let s = Scen {
            svg: Some(5),
            collapsed,
            has_active,
        };
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, "auto", &log);
        let key = format!("setattr:5:active:{}", if want { "true" } else { "false" });
        assert!(
            log.borrow().contains(&key),
            "collapsed={collapsed} has_active={has_active}"
        );
    }
}

#[test]
fn unit_write_order_state_then_active() {
    // The TWO writes fire in JS statement order: "state" FIRST,
    // "active" SECOND (attribute names verbatim).
    let s = Scen {
        svg: Some(5),
        collapsed: true,
        has_active: true,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, "auto", &log);
    let rec = log.borrow().clone();
    let state_pos = rec
        .iter()
        .position(|e| e.starts_with("setattr:5:state"))
        .expect("state");
    let active_pos = rec
        .iter()
        .position(|e| e.starts_with("setattr:5:active"))
        .expect("active");
    assert!(state_pos < active_pos, "rec={rec:?}");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The scenario matrix (svg presence × collapsed × active ×
    // state) against the independent reference.
    let states = ["auto", "custom"];
    for svg in [None, Some(5)] {
        for collapsed in [false, true] {
            for has_active in [false, true] {
                for state in states {
                    let s = Scen {
                        svg,
                        collapsed,
                        has_active,
                    };
                    let log = Rc::new(RefCell::new(Vec::new()));
                    let got = run(&s, state, &log);
                    let (want, want_ret) = reference(&s, state);
                    assert_eq!(got, want_ret, "svg={svg:?} state={state}");
                    assert_eq!(*log.borrow(), want, "svg={svg:?} state={state}");
                }
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical result + record each time.
    let s = Scen {
        svg: Some(5),
        collapsed: true,
        has_active: true,
    };
    let (want_log, want_ret) = reference(&s, "auto");
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        let got = run(&s, "auto", &log);
        assert_eq!(got, want_ret, "i={i}");
        assert_eq!(*log.borrow(), want_log, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The group handle is OPAQUE — u64::MAX travels verbatim into
    // the has-active read (an identity, never arithmetic).
    let s = Scen {
        svg: Some(u64::MAX),
        collapsed: true,
        has_active: false,
    };
    let l1 = Rc::new(RefCell::new(Vec::new()));
    let l2 = Rc::new(RefCell::new(Vec::new()));
    let l3 = Rc::new(RefCell::new(Vec::new()));
    let l3_keep = Rc::clone(&l3);
    let mut l4 = Rc::clone(&l1);
    update_folder_icon(
        u64::MAX,
        "auto",
        {
            let l1 = Rc::clone(&l1);
            move |_| {
                l1.borrow_mut().push("q".to_string());
                s.svg
            }
        },
        {
            let l2 = Rc::clone(&l2);
            move |_| {
                l2.borrow_mut().push("c".to_string());
                s.collapsed
            }
        },
        move |g, a| {
            l3.borrow_mut().push(format!("has-active:{g}:{a}"));
            s.has_active
        },
        move |h, name, value| {
            l4.borrow_mut().push(format!("setattr:{h}:{name}:{value}"));
        },
    );
    assert!(l3_keep
        .borrow()
        .contains(&format!("has-active:{}:has-active", u64::MAX)));
}
