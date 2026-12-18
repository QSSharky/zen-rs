// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updateColorControlSliderVisuals()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1384` (Q0504 — size 13, SYNC):
// the MIRROR of on_color_option_change (Q0489) — the three field values
// (PARAMETERS) ride back onto the three sliders' `.value`. Leg order
// witness: ALL THREE get legs FIRST (:1385-1391 the consts), then the
// THREE set legs (:1393-1395). NO updateCurrentBoost tail (the body
// ends at :1396). Pins from probe b261_probe.js V1–V7 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{on_color_option_change, update_color_control_slider_visuals};
use std::cell::RefCell;

const ID_C: &str = "zen-boost-color-contrast";
const ID_B: &str = "zen-boost-color-brightness";
const ID_S: &str = "zen-boost-color-saturation";

fn id_of(handle: u64) -> &'static str {
    match handle {
        1 => ID_C,
        2 => ID_B,
        3 => ID_S,
        _ => "?",
    }
}

fn handle_of(id: &str) -> u64 {
    match id {
        ID_C => 1,
        ID_B => 2,
        ID_S => 3,
        _ => 0,
    }
}

fn run(data: [&str; 3], log: &RefCell<Vec<String>>) {
    update_color_control_slider_visuals(
        data[0].to_string(),
        data[1].to_string(),
        data[2].to_string(),
        |id| {
            log.borrow_mut().push(format!("get:{id}"));
            handle_of(id)
        },
        |handle, value| {
            log.borrow_mut()
                .push(format!("set:{}:{value}", id_of(handle)))
        },
    );
}

#[test]
fn unit_leg_order_gets_first() {
    // V1: the FULL SIX-leg chain — THREE gets FIRST (:1385-1391), then
    // the THREE sets (:1393-1395); the pairing field→own-slider.
    let log = RefCell::new(Vec::<String>::new());
    run(["1", "2", "3"], &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "get:zen-boost-color-contrast".to_string(),
            "get:zen-boost-color-brightness".to_string(),
            "get:zen-boost-color-saturation".to_string(),
            "set:zen-boost-color-contrast:1".to_string(),
            "set:zen-boost-color-brightness:2".to_string(),
            "set:zen-boost-color-saturation:3".to_string(),
        ]
    );
}

#[test]
fn unit_literals_verbatim() {
    // V2: the SAME three id literals VERBATIM on the get AND set legs
    // (the mirror witness — O uses the identical three).
    let log = RefCell::new(Vec::<String>::new());
    run(["", "", ""], &log);
    let ids: Vec<String> = log
        .borrow()
        .iter()
        .map(|l| l.split(':').take(2).collect::<Vec<_>>().join(":"))
        .collect();
    assert_eq!(
        ids,
        vec![
            "get:zen-boost-color-contrast".to_string(),
            "get:zen-boost-color-brightness".to_string(),
            "get:zen-boost-color-saturation".to_string(),
            "set:zen-boost-color-contrast".to_string(),
            "set:zen-boost-color-brightness".to_string(),
            "set:zen-boost-color-saturation".to_string(),
        ]
    );
}

#[test]
fn unit_pairing_field_to_slider() {
    // V3: each field flows to ITS OWN slider (the pairing witness —
    // a crossed pairing would fail).
    let log = RefCell::new(Vec::<String>::new());
    run(["C", "B", "S"], &log);
    let legs = log.borrow();
    assert_eq!(legs[3], "set:zen-boost-color-contrast:C");
    assert_eq!(legs[4], "set:zen-boost-color-brightness:B");
    assert_eq!(legs[5], "set:zen-boost-color-saturation:S");
}

#[test]
fn unit_empty_values_flow() {
    // V4: the empty strings flow VERBATIM — NO truthiness gate.
    let log = RefCell::new(Vec::<String>::new());
    run(["", "", ""], &log);
    assert_eq!(log.borrow()[3], "set:zen-boost-color-contrast:");
    assert_eq!(log.borrow()[4], "set:zen-boost-color-brightness:");
    assert_eq!(log.borrow()[5], "set:zen-boost-color-saturation:");
}

#[test]
fn unit_no_update_tail() {
    // V5: NO updateCurrentBoost leg — the body ends at :1396 (the O
    // sibling HAS the tail — the asymmetry witness).
    let log = RefCell::new(Vec::<String>::new());
    run(["1", "2", "3"], &log);
    assert!(!log.borrow().iter().any(|l| l == "update"));
    assert_eq!(log.borrow().len(), 6);
}

#[test]
fn unit_mirror_asymmetry() {
    // V6: the mirror directions are OPPOSITE — O carries the carrier
    // (field writes) and NO set legs; V carries the set legs (DOM
    // writes) and NO carrier. Both run on one harness.
    let o_log = RefCell::new(Vec::<String>::new());
    let mut captured = false;
    on_color_option_change(
        |id| {
            o_log.borrow_mut().push(format!("get:{id}"));
            handle_of(id)
        },
        |handle| {
            o_log.borrow_mut().push(format!("read:{}", id_of(handle)));
            String::new()
        },
        |_w| {
            o_log.borrow_mut().push("carrier".to_string());
            captured = true;
        },
        || o_log.borrow_mut().push("update".to_string()),
    );
    assert!(captured);
    let v_log = RefCell::new(Vec::<String>::new());
    run(["1", "2", "3"], &v_log);
    assert!(o_log.borrow().iter().any(|l| l.starts_with("carrier")));
    assert!(!o_log.borrow().iter().any(|l| l.starts_with("set:")));
    assert!(v_log.borrow().iter().any(|l| l.starts_with("set:")));
    assert!(!v_log.borrow().iter().any(|l| l.starts_with("carrier")));
}

#[test]
fn purity_1000_matrix() {
    // V7 / purity x1000: the value matrix matches the independent
    // reference — stable answers, no drift.
    let pool = ["", "0", "-5", "1e3", "x y", "99.9"];
    for i in 0..1000 {
        let data = [
            pool[i % pool.len()],
            pool[(i * 3) % pool.len()],
            pool[(i * 5) % pool.len()],
        ];
        let log = RefCell::new(Vec::<String>::new());
        run(data, &log);
        let want = vec![
            "get:zen-boost-color-contrast".to_string(),
            "get:zen-boost-color-brightness".to_string(),
            "get:zen-boost-color-saturation".to_string(),
            format!("set:zen-boost-color-contrast:{}", data[0]),
            format!("set:zen-boost-color-brightness:{}", data[1]),
            format!("set:zen-boost-color-saturation:{}", data[2]),
        ];
        assert_eq!(*log.borrow(), want, "case {i}");
    }
}
