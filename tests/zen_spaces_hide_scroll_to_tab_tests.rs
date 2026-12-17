// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#hideScrollToTab()` —
// `src/zen/spaces/ZenSpace.mjs:587` (Q2554): the pill spring-back
// (!shown guard → ZERO effects; shown=false; seq PRE-increment
// CAPTURED; gReduceMotion → hidden=true; reversed keyframes with
// scale 0.6; easeIn 0.12; the .then STALE-SEQ guard). Pins from
// probe b130_probe.js P2/P3/P4/P5 (Node v24 host-language
// reimplementation; NOT original-code runs).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::spaces::{hide_scroll_to_tab, ScrollToTabAnimOpts, ScrollToTabKeyframes};

/// Run the port; returns the animate payload + the boxed .then
/// guard (None when no animate fired).
fn run(
    is_shown: bool,
    direction_attr: Option<&str>,
    reduce_motion: bool,
    log: &Rc<RefCell<Vec<String>>>,
) -> Option<(
    ScrollToTabKeyframes,
    ScrollToTabAnimOpts,
    Box<dyn FnOnce(u64)>,
)> {
    let log_attr = Rc::clone(log);
    let log_shown = Rc::clone(log);
    let log_seq = Rc::clone(log);
    let log_hidden = Rc::clone(log);
    let mut captured: Option<(
        ScrollToTabKeyframes,
        ScrollToTabAnimOpts,
        Box<dyn FnOnce(u64)>,
    )> = None;
    let cap = &mut captured;
    hide_scroll_to_tab(
        is_shown,
        5, // button handle
        move |shown| log_shown.borrow_mut().push(format!("shown={shown}")),
        move || {
            log_seq.borrow_mut().push("seq=++".to_string());
            7_u64
        },
        move |button, hidden| {
            log_hidden
                .borrow_mut()
                .push(format!("hidden:{button}={hidden}"))
        },
        reduce_motion,
        move |button| {
            log_attr
                .borrow_mut()
                .push(format!("getAttribute:{button}:direction"));
            direction_attr.map(|s| s.to_string())
        },
        move |button, keyframes, opts, guard| {
            log.borrow_mut().push(format!("animate:{button}"));
            *cap = Some((keyframes, opts, guard));
        },
    );
    captured
}

fn log_of(log: &Rc<RefCell<Vec<String>>>) -> Vec<String> {
    log.borrow().clone()
}

#[test]
fn unit_guard_not_shown_zero_effects() {
    // P3: !isShown → early return, ZERO effects.
    let log = Rc::new(RefCell::new(Vec::new()));
    let cap = run(false, Some("up"), false, &log);
    assert!(cap.is_none());
    assert!(log_of(&log).is_empty());
}

#[test]
fn unit_sequence_up() {
    // P2a: shown=false → seq=++ → animate (the guard fires
    // separately — P2g).
    let log = Rc::new(RefCell::new(Vec::new()));
    let (kf, opts, guard) = run(true, Some("up"), false, &log).expect("animate");
    assert_eq!(
        log_of(&log),
        vec![
            "shown=false",
            "seq=++",
            "getAttribute:5:direction",
            "animate:5"
        ]
    );
    assert_eq!(kf.transform.0, "translateY(0px) scale(1)");
    assert_eq!(kf.transform.1, "translateY(-10px) scale(0.6)");
    assert_eq!(kf.opacity, (1.0, 0.0));
    assert_eq!(opts, ScrollToTabAnimOpts::EaseIn { duration: 0.12 });
    // the guard runs at promise resolution (P2g: fresh seq → hidden)
    let log2 = Rc::clone(&log);
    guard(7);
    assert!(log_of(&log2).contains(&"hidden:5=true".to_string()));
}

#[test]
fn unit_then_guard_stale_seq_skips() {
    // P2f QUIRK: a MISMATCH (a show() bumped the seq meanwhile)
    // → the .then SKIPS hidden=true (the stale-animation guard).
    let log = Rc::new(RefCell::new(Vec::new()));
    let (_, _, guard) = run(true, Some("up"), false, &log).expect("animate");
    guard(8); // current seq ≠ captured 7
    assert!(!log_of(&log).iter().any(|e| e == "hidden:5=true"));
}

#[test]
fn unit_direction_attr_legs() {
    // P2d/P2h: "up" → -10; "down" → +10; ABSENT (null) → +10
    // (the strict compare; null never equals "up").
    let log = Rc::new(RefCell::new(Vec::new()));
    let (kf, _, _) = run(true, Some("up"), false, &log).expect("animate");
    assert_eq!(kf.transform.1, "translateY(-10px) scale(0.6)");
    let log2 = Rc::new(RefCell::new(Vec::new()));
    let (kf2, _, _) = run(true, Some("down"), false, &log2).expect("animate");
    assert_eq!(kf2.transform.1, "translateY(10px) scale(0.6)");
    let log3 = Rc::new(RefCell::new(Vec::new()));
    let (kf3, _, _) = run(true, None, false, &log3).expect("animate");
    assert_eq!(kf3.transform.1, "translateY(10px) scale(0.6)");
}

#[test]
fn unit_reduce_motion_hides_immediately() {
    // P2e: gReduceMotion → hidden=true, return — NO animate.
    let log = Rc::new(RefCell::new(Vec::new()));
    let cap = run(true, Some("up"), true, &log);
    assert!(cap.is_none());
    let rec = log_of(&log);
    assert_eq!(rec, vec!["shown=false", "seq=++", "hidden:5=true"]);
    assert!(!rec.iter().any(|e| e.starts_with("animate")));
}

#[test]
fn unit_ease_options_verbatim() {
    // P2c: { duration: 0.12, ease: "easeIn" }.
    let log = Rc::new(RefCell::new(Vec::new()));
    let (_, opts, _) = run(true, Some("up"), false, &log).expect("animate");
    assert_eq!(opts, ScrollToTabAnimOpts::EaseIn { duration: 0.12 });
}

#[test]
fn unit_hostile_attr_takes_plus_leg() {
    // P5b: a hostile direction attribute is DATA — the +10 leg.
    let log = Rc::new(RefCell::new(Vec::new()));
    let (kf, _, _) = run(true, Some("<script>"), false, &log).expect("animate");
    assert_eq!(kf.transform.1, "translateY(10px) scale(0.6)");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:588-618): the branch
    // choice + keyframes + guard semantics.
    let reference = |is_shown: bool, attr: Option<&str>, reduce: bool| -> Vec<String> {
        if !is_shown {
            return Vec::new();
        }
        let mut rec = vec!["shown=false".to_string(), "seq=++".to_string()];
        if reduce {
            rec.push("hidden=true".to_string());
            return rec;
        }
        rec.push("getAttribute".to_string());
        let to = if attr == Some("up") { -10 } else { 10 };
        rec.push(format!("animate:translateY({to}px) scale(0.6)"));
        rec.push("then:hidden=true".to_string()); // the guard fires fresh
        rec
    };
    for is_shown in [true, false] {
        for attr in [Some("up"), Some("down"), None] {
            for reduce in [true, false] {
                let log = Rc::new(RefCell::new(Vec::new()));
                let cap = run(is_shown, attr, reduce, &log);
                let had_animate = cap.is_some();
                if let Some((_, _, guard)) = cap {
                    guard(7); // fresh — matches the captured 7
                }
                let rec: Vec<String> = log_of(&log)
                    .into_iter()
                    .map(|e| match e.as_str() {
                        "getAttribute:5:direction" => "getAttribute".to_string(),
                        "animate:5" => {
                            let to = if attr == Some("up") { -10 } else { 10 };
                            format!("animate:translateY({to}px) scale(0.6)")
                        }
                        // the animate path's hidden comes from the
                        // .then guard; the reduce leg's is direct.
                        "hidden:5=true" if had_animate => "then:hidden=true".to_string(),
                        "hidden:5=true" => "hidden=true".to_string(),
                        other => other.to_string(),
                    })
                    .collect();
                assert_eq!(
                    rec,
                    reference(is_shown, attr, reduce),
                    "shown={is_shown} attr={attr:?} reduce={reduce}"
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
        let (kf, opts, _) = run(true, Some("up"), false, &log).expect("animate");
        assert_eq!(kf.transform.1, "translateY(-10px) scale(0.6)", "i={i}");
        assert_eq!(
            opts,
            ScrollToTabAnimOpts::EaseIn { duration: 0.12 },
            "i={i}"
        );
    }
}

#[test]
fn family_link_shared_seq_state() {
    // P3b: the seq guard exists because show() bumps the SAME
    // #scrollToTabSeq — the pair's shared state; the captured
    // (pre++) vs discarded (post++) asymmetry is the Q2552/Q2554
    // seam contract. P3c: disconnectedCallback (B128 Q2548)
    // aborts the listeners that drive these.
    let log = Rc::new(RefCell::new(Vec::new()));
    let (_, _, guard) = run(true, Some("up"), false, &log).expect("animate");
    // stale (show bumped) → skip; fresh → hide.
    guard(99);
    assert!(!log_of(&log).iter().any(|e| e == "hidden:5=true"));
    let log2 = Rc::new(RefCell::new(Vec::new()));
    let (_, _, guard2) = run(true, Some("up"), false, &log2).expect("animate");
    guard2(7);
    assert!(log_of(&log2).contains(&"hidden:5=true".to_string()));
}
