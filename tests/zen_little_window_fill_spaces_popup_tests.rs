// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B241 (2026-12-27): backs queue Q1816 fillSpacesPopup --
// original src/zen/little-window/ZenLittleWindowChrome.mjs:702 (the
// private method `#fillSpacesPopup(aPopup)`). Ground truth: probe
// b241_probe.js 17/17 (this file backs pins P2.1-P2.10). Complexity
// 22 > 20 -- the per-branch witness class (the GOAL section 3 rule);
// 10 witnesses fold the pins 1:1 (empty list, plain space, non-svg
// icon with the VERBATIM double space, svg icon -- label is the NAME
// + iconic + image, empty-string icon falsy, radio match / absent /
// mismatch, the multi-space order, the case-sensitivity witness for
// the ".svg" suffix). State: Rc<RefCell> leg logs (bind-first for
// EVERY closure capture -- the E0597 lesson, b235-b240).
#![forbid(unsafe_code)]
use rewritten_rust::zen::little_window::{fill_spaces_popup, SpaceItemPlan, SpaceLegs};
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

/// Runs the port with logging seams; answers the emitted plans.
/// Each space is (uuid, icon, name).
fn run_port(
    spaces: &[(&str, Option<&str>, &str)],
    active_uuid: Option<&str>,
    log: &Log,
) -> Vec<SpaceItemPlan> {
    let emitted: Rc<RefCell<Vec<SpaceItemPlan>>> = Rc::new(RefCell::new(Vec::new()));
    let legs: Vec<SpaceLegs> = spaces
        .iter()
        .map(|(uuid, icon, name)| SpaceLegs {
            uuid: (*uuid).to_string(),
            icon: icon.map(str::to_string),
            name: (*name).to_string(),
        })
        .collect();
    let owned_active = active_uuid.map(str::to_string);
    fill_spaces_popup(
        &legs,
        owned_active,
        {
            // Bind-first for EVERY closure capture (the E0597 lesson,
            // b235-b240): each closure gets its OWN clone.
            let log_c = Rc::clone(log);
            move || log_c.borrow_mut().push("replace".to_string())
        },
        {
            let log_c = Rc::clone(log);
            let emitted_c = Rc::clone(&emitted);
            move |plan| {
                log_c.borrow_mut().push(format!("emit:{}", plan.uuid));
                emitted_c.borrow_mut().push(plan);
            }
        },
    );
    // Bind-first for the tail expression: a borrow created in the tail
    // would outlive the Rc locals (the E0597 tail-expression variant).
    let out = emitted.borrow().clone();
    out
}

// P2.1: empty spaces -- the clear runs ONCE, zero items emitted.
#[test]
fn t1_empty_spaces() {
    let log = state();
    let plans = run_port(&[], None, &log);
    assert!(plans.is_empty());
    let entries = log.borrow();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0], "replace");
}

// P2.2 + P2.6: plain space (the icon ABSENT) -- the label is the NAME,
// not iconic, no image, no radio; the clear runs first.
#[test]
fn t2_plain_space() {
    let log = state();
    let plans = run_port(&[("u1", None, "Home")], None, &log);
    assert_eq!(plans.len(), 1);
    assert_eq!(
        plans[0],
        SpaceItemPlan {
            uuid: "u1".to_string(),
            label: "Home".to_string(),
            iconic: false,
            image: None,
            radio: false,
        }
    );
    let entries = log.borrow();
    assert_eq!(entries[0], "replace");
}

// P2.3: non-svg icon -- the label is icon + THE VERBATIM DOUBLE SPACE
// + name; NOT iconic; NO image leg.
#[test]
fn t3_non_svg_icon() {
    let log = state();
    let plans = run_port(&[("u1", Some("folder.png"), "Docs")], None, &log);
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0].label, "folder.png  Docs");
    assert!(!plans[0].iconic);
    assert_eq!(plans[0].image, None);
}

// P2.4: svg icon -- the label is the NAME (the ternary FALSE leg --
// the icon does NOT appear in the label), iconic TRUE, image = the
// icon.
#[test]
fn t4_svg_icon() {
    let log = state();
    let plans = run_port(&[("u1", Some("sp.svg"), "Docs")], None, &log);
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0].label, "Docs");
    assert!(plans[0].iconic);
    assert_eq!(plans[0].image, Some("sp.svg".to_string()));
}

// P2.5: empty-string icon -- FALSY (the && truthiness) -- the label is
// the NAME, not iconic (the "" behaves like the absent icon).
#[test]
fn t5_empty_icon() {
    let log = state();
    let plans = run_port(&[("u1", Some(""), "Home")], None, &log);
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0].label, "Home");
    assert!(!plans[0].iconic);
    assert_eq!(plans[0].image, None);
}

// P2.7: radio gate -- the uuid MATCH marks the item (type=radio +
// checked="true" ride the plan); the non-matching sibling stays plain.
#[test]
fn t6_radio_match() {
    let log = state();
    let plans = run_port(&[("u1", None, "A"), ("u2", None, "B")], Some("u2"), &log);
    assert_eq!(plans.len(), 2);
    assert!(!plans[0].radio);
    assert!(plans[1].radio);
}

// P2.8: radio gate -- the active ABSENT: the JS compares the string
// uuid against undefined -> false; NO item is radio.
#[test]
fn t7_radio_active_absent() {
    let log = state();
    let plans = run_port(&[("u1", None, "A")], None, &log);
    assert_eq!(plans.len(), 1);
    assert!(!plans[0].radio);
}

// P2.9: radio gate -- uuid MISMATCH: no radio.
#[test]
fn t8_radio_mismatch() {
    let log = state();
    let plans = run_port(&[("u1", None, "A")], Some("other"), &log);
    assert_eq!(plans.len(), 1);
    assert!(!plans[0].radio);
}

// P2.10: the multi-space order -- the clear runs BEFORE every emit;
// the emits follow the source order (u1 then u2); the plans keep the
// source order.
#[test]
fn t9_multi_space_order() {
    let log = state();
    let plans = run_port(&[("u1", None, "A"), ("u2", None, "B")], Some("u2"), &log);
    assert_eq!(plans.len(), 2);
    assert_eq!(plans[0].uuid, "u1");
    assert_eq!(plans[1].uuid, "u2");
    let entries = log.borrow();
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0], "replace");
    assert_eq!(entries[1], "emit:u1");
    assert_eq!(entries[2], "emit:u2");
}

// Case-sensitivity witness: the ".svg" suffix is CASE-SENSITIVE
// (the JS endsWith) -- ".SVG" does NOT match: the label takes the
// icon + double-space leg and the item stays non-iconic.
#[test]
fn t10_case_sensitivity_witness() {
    let log = state();
    let plans = run_port(&[("u1", Some("a.SVG"), "Name")], None, &log);
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0].label, "a.SVG  Name");
    assert!(!plans[0].iconic);
    assert_eq!(plans[0].image, None);
}
