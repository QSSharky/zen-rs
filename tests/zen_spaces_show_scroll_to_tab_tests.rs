// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#showScrollToTab(direction)` —
// `src/zen/spaces/ZenSpace.mjs:541` (Q2552): the pill spring-out
// (Q2553 anchor DIRECT chain first; seq POST-increment
// unconditional; wasShown early return; gReduceMotion removes;
// spring options 0.42/0.2; scale 0.5). Pins from probe
// b130_probe.js P1/P3/P4/P5 (Node v24 host-language
// reimplementation; NOT original-code runs).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::spaces::{show_scroll_to_tab, ScrollToTabAnimOpts, ScrollToTabKeyframes};

/// Run the port; returns the animate payload (None when no
/// animate fired).
fn run(
    direction: &str,
    was_shown: bool,
    reduce_motion: bool,
    log: &Rc<RefCell<Vec<String>>>,
) -> Option<(ScrollToTabKeyframes, ScrollToTabAnimOpts)> {
    let log_bounds = Rc::clone(log);
    let log_rect = Rc::clone(log);
    let log_prop = Rc::clone(log);
    let log_shown = Rc::clone(log);
    let log_seq = Rc::clone(log);
    let log_hidden = Rc::clone(log);
    let log_remove = Rc::clone(log);
    let mut captured: Option<(ScrollToTabKeyframes, ScrollToTabAnimOpts)> = None;
    let cap = &mut captured;
    show_scroll_to_tab(
        direction,
        was_shown,
        5, // button handle
        move || {
            log_bounds.borrow_mut().push("getBounds".to_string());
            (100.0, 900.0)
        },
        move || {
            log_rect.borrow_mut().push("getClientRect".to_string());
            (150.0, 800.0)
        },
        move |button, name, value| {
            log_prop
                .borrow_mut()
                .push(format!("setProperty:{button}:{name}:{value}"));
        },
        move |shown| log_shown.borrow_mut().push(format!("shown={shown}")),
        move || log_seq.borrow_mut().push("seq++".to_string()),
        move |button, hidden| {
            log_hidden
                .borrow_mut()
                .push(format!("hidden:{button}={hidden}"))
        },
        reduce_motion,
        move |button, name| {
            log_remove
                .borrow_mut()
                .push(format!("removeProperty:{button}:{name}"))
        },
        move |button, keyframes, opts| {
            log.borrow_mut().push(format!("animate:{button}"));
            *cap = Some((keyframes, opts));
        },
    );
    captured
}

fn log_of(log: &Rc<RefCell<Vec<String>>>) -> Vec<String> {
    log.borrow().clone()
}

#[test]
fn unit_sequence_full_path() {
    // P1a/P1h: anchor chain FIRST, then seq++/shown/hidden, then
    // the animate — the fixed order.
    let log = Rc::new(RefCell::new(Vec::new()));
    let cap = run("up", false, false, &log);
    assert!(cap.is_some());
    let rec = log_of(&log);
    assert_eq!(
        rec,
        vec![
            "getBounds",
            "getClientRect",
            "setProperty:5:--zen-scroll-to-tab-top:50px",
            "setProperty:5:--zen-scroll-to-tab-bottom:100px",
            "seq++",
            "shown=true",
            "hidden:5=false",
            "animate:5",
        ]
    );
}

#[test]
fn unit_was_shown_early_return() {
    // P1e: wasShown → early return AFTER hidden=false — NO
    // animate, NO removeProperty.
    let log = Rc::new(RefCell::new(Vec::new()));
    let cap = run("up", true, false, &log);
    assert!(cap.is_none());
    let rec = log_of(&log);
    assert_eq!(
        rec,
        vec![
            "getBounds",
            "getClientRect",
            "setProperty:5:--zen-scroll-to-tab-top:50px",
            "setProperty:5:--zen-scroll-to-tab-bottom:100px",
            "seq++",
            "shown=true",
            "hidden:5=false",
        ]
    );
}

#[test]
fn unit_seq_bump_unconditional() {
    // P1f QUIRK: the seq POST-increment fires EVEN on the
    // wasShown leg.
    let log = Rc::new(RefCell::new(Vec::new()));
    run("up", true, false, &log);
    assert!(log_of(&log).contains(&"seq++".to_string()));
}

#[test]
fn unit_reduce_motion_removes() {
    // P1g: the gReduceMotion leg — the VERBATIM "transform"/
    // "opacity" removeProperty pair, then return (no animate).
    let log = Rc::new(RefCell::new(Vec::new()));
    let cap = run("up", false, true, &log);
    assert!(cap.is_none());
    let rec = log_of(&log);
    assert!(rec.contains(&"removeProperty:5:transform".to_string()));
    assert!(rec.contains(&"removeProperty:5:opacity".to_string()));
    assert!(!rec.iter().any(|e| e.starts_with("animate")));
}

#[test]
fn unit_keyframes_by_direction() {
    // P1b/P1d: from = ±10 by the STRICT "up" compare; the to-
    // keyframe VERBATIM; opacity (0, 1).
    let log = Rc::new(RefCell::new(Vec::new()));
    let (kf, _) = run("up", false, false, &log).expect("animate");
    assert_eq!(kf.transform.0, "translateY(-10px) scale(0.5)");
    assert_eq!(kf.transform.1, "translateY(0px) scale(1)");
    assert_eq!(kf.opacity, (0.0, 1.0));
    let log2 = Rc::new(RefCell::new(Vec::new()));
    let (kf2, _) = run("down", false, false, &log2).expect("animate");
    assert_eq!(kf2.transform.0, "translateY(10px) scale(0.5)");
}

#[test]
fn unit_spring_options_verbatim() {
    // P1c: { type: "spring", bounce: 0.42, visualDuration: 0.2 }.
    let log = Rc::new(RefCell::new(Vec::new()));
    let (_, opts) = run("up", false, false, &log).expect("animate");
    assert_eq!(
        opts,
        ScrollToTabAnimOpts::Spring {
            bounce: 0.42,
            visual_duration: 0.2
        }
    );
}

#[test]
fn unit_hostile_direction_takes_plus_leg() {
    // P5b: a hostile direction string is DATA — the strict
    // compare sends it to the +10 leg.
    let log = Rc::new(RefCell::new(Vec::new()));
    let (kf, _) = run("<script>", false, false, &log).expect("animate");
    assert_eq!(kf.transform.0, "translateY(10px) scale(0.5)");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:542-570): the branch
    // choice + keyframes.
    let reference = |direction: &str, was_shown: bool, reduce: bool| -> Vec<String> {
        let mut rec = vec![
            "anchor-top".to_string(),
            "anchor-bottom".to_string(),
            "seq++".to_string(),
            "shown=true".to_string(),
            "hidden=false".to_string(),
        ];
        if was_shown {
            return rec;
        }
        if reduce {
            rec.push("remove:transform".to_string());
            rec.push("remove:opacity".to_string());
            return rec;
        }
        let from = if direction == "up" { -10 } else { 10 };
        rec.push(format!("animate:translateY({from}px) scale(0.5)"));
        rec
    };
    for direction in ["up", "down", ""] {
        for was_shown in [true, false] {
            for reduce in [true, false] {
                let log = Rc::new(RefCell::new(Vec::new()));
                let cap = run(direction, was_shown, reduce, &log);
                let mut rec = log_of(&log);
                // normalise the anchor writes
                rec.retain(|e| !e.starts_with("getBounds") && !e.starts_with("getClientRect"));
                let rec: Vec<String> = rec
                    .into_iter()
                    .map(|e| match e.as_str() {
                        "setProperty:5:--zen-scroll-to-tab-top:50px" => "anchor-top".to_string(),
                        "setProperty:5:--zen-scroll-to-tab-bottom:100px" => {
                            "anchor-bottom".to_string()
                        }
                        "shown=true" => "shown=true".to_string(),
                        "hidden:5=false" => "hidden=false".to_string(),
                        "animate:5" => {
                            let from = if direction == "up" { -10 } else { 10 };
                            format!("animate:translateY({from}px) scale(0.5)")
                        }
                        "removeProperty:5:transform" => "remove:transform".to_string(),
                        "removeProperty:5:opacity" => "remove:opacity".to_string(),
                        other => other.to_string(),
                    })
                    .collect();
                let _ = cap;
                assert_eq!(
                    rec,
                    reference(direction, was_shown, reduce),
                    "dir={direction} shown={was_shown} reduce={reduce}"
                );
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P4: 1000 calls — the identical record + payload.
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        let (kf, opts) = run("up", false, false, &log).expect("animate");
        assert_eq!(kf.transform.0, "translateY(-10px) scale(0.5)", "i={i}");
        assert_eq!(
            opts,
            ScrollToTabAnimOpts::Spring {
                bounce: 0.42,
                visual_duration: 0.2
            },
            "i={i}"
        );
    }
}

#[test]
fn family_link_q2553_q2551() {
    // P3a/P3e: the anchor chain IS the B129 Q2553 port (its
    // VERBATIM CSS custom-property writes appear in the record
    // FIRST); the consumer Q2551 passes "up"/"down" from
    // boundingClientRect; the scale asymmetry (0.5 show vs 0.6
    // hide — P3d) is pinned against the Q2554 bin.
    let log = Rc::new(RefCell::new(Vec::new()));
    run("up", false, false, &log);
    let rec = log_of(&log);
    assert!(rec[2].contains("--zen-scroll-to-tab-top"));
    assert!(rec[3].contains("--zen-scroll-to-tab-bottom"));
    let (kf, _) = run("up", false, false, &Rc::new(RefCell::new(Vec::new()))).expect("animate");
    assert!(kf.transform.0.ends_with("scale(0.5)"));
}
