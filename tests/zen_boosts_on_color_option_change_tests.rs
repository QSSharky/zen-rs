// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#onColorOptionChange()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:848` (Q0489 — size 13, SYNC):
// the THREE get+read legs with the VERBATIM id literals; the
// ColorOptionWrite carrier (the BoostDataWrite bundle precedent —
// probe O8); the updateCurrentBoost TAIL as the FnOnce() seam (the
// Q0461 precedent). The MIRROR sibling is
// update_color_control_slider_visuals (Q0504 — probe O6). Pins from
// probe b261_probe.js O1–O8 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{
    on_color_option_change, update_color_control_slider_visuals, ColorOptionWrite,
};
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

fn run(values: [&str; 3], log: &RefCell<Vec<String>>) -> ColorOptionWrite {
    let vals: [String; 3] = [
        values[0].to_string(),
        values[1].to_string(),
        values[2].to_string(),
    ];
    let mut captured: Option<ColorOptionWrite> = None;
    on_color_option_change(
        |id| {
            log.borrow_mut().push(format!("get:{id}"));
            handle_of(id)
        },
        |handle| {
            log.borrow_mut().push(format!("read:{}", id_of(handle)));
            vals[(handle as usize).wrapping_sub(1)].clone()
        },
        |w| {
            log.borrow_mut().push(format!(
                "carrier:{}|{}|{}",
                w.contrast, w.brightness, w.saturation
            ));
            captured = Some(w);
        },
        || log.borrow_mut().push("update".to_string()),
    );
    captured.expect("carrier written")
}

#[test]
fn unit_leg_chain_order() {
    // O1: the FULL EIGHT-leg chain — get+read ×3 in source order, the
    // bundled carrier, the update tail LAST.
    let log = RefCell::new(Vec::<String>::new());
    let carrier = run(["10", "20", "30"], &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "get:zen-boost-color-contrast".to_string(),
            "read:zen-boost-color-contrast".to_string(),
            "get:zen-boost-color-brightness".to_string(),
            "read:zen-boost-color-brightness".to_string(),
            "get:zen-boost-color-saturation".to_string(),
            "read:zen-boost-color-saturation".to_string(),
            "carrier:10|20|30".to_string(),
            "update".to_string(),
        ]
    );
    assert_eq!(
        carrier,
        ColorOptionWrite {
            contrast: "10".to_string(),
            brightness: "20".to_string(),
            saturation: "30".to_string(),
        }
    );
}

#[test]
fn unit_id_literals_verbatim() {
    // O2: the THREE id literals VERBATIM in source order (contrast →
    // brightness → saturation).
    let log = RefCell::new(Vec::<String>::new());
    run(["1", "2", "3"], &log);
    let gets: Vec<String> = log
        .borrow()
        .iter()
        .filter(|l| l.starts_with("get:"))
        .cloned()
        .collect();
    assert_eq!(
        gets,
        vec![
            "get:zen-boost-color-contrast".to_string(),
            "get:zen-boost-color-brightness".to_string(),
            "get:zen-boost-color-saturation".to_string(),
        ]
    );
}

#[test]
fn unit_carrier_values_flow() {
    // O3: the .value strings flow into the carrier fields VERBATIM.
    let log = RefCell::new(Vec::<String>::new());
    let carrier = run(["55", "66", "77"], &log);
    assert_eq!(log.borrow()[6], "carrier:55|66|77");
    assert_eq!(carrier.contrast, "55");
    assert_eq!(carrier.brightness, "66");
    assert_eq!(carrier.saturation, "77");
}

#[test]
fn unit_update_last_and_count() {
    // O4: the update tail is LAST; the chain is exactly EIGHT legs.
    let log = RefCell::new(Vec::<String>::new());
    run(["1", "2", "3"], &log);
    let legs = log.borrow();
    assert_eq!(legs.last().expect("legs present"), "update");
    assert_eq!(legs.len(), 8);
}

#[test]
fn unit_empty_values_flow() {
    // O5: the empty strings flow VERBATIM — NO truthiness gate (the
    // Q0481 zap-value contrast: count 0 → ""; here "" → "").
    let log = RefCell::new(Vec::<String>::new());
    let carrier = run(["", "", ""], &log);
    assert_eq!(log.borrow()[6], "carrier:||");
    assert_eq!(carrier.contrast, "");
    assert_eq!(carrier.brightness, "");
    assert_eq!(carrier.saturation, "");
}

#[test]
fn unit_mirror_literals_shared() {
    // O6: the MIRROR sibling (Q0504) uses the SAME three id literals —
    // the mirror-pair witness (both ports run on one harness).
    let o_log = RefCell::new(Vec::<String>::new());
    run(["1", "2", "3"], &o_log);
    let o_gets: Vec<String> = o_log
        .borrow()
        .iter()
        .filter(|l| l.starts_with("get:"))
        .cloned()
        .collect();
    let v_log = RefCell::new(Vec::<String>::new());
    update_color_control_slider_visuals(
        "1".to_string(),
        "2".to_string(),
        "3".to_string(),
        |id| {
            v_log.borrow_mut().push(format!("get:{id}"));
            handle_of(id)
        },
        |handle, value| {
            v_log
                .borrow_mut()
                .push(format!("set:{}:{value}", id_of(handle)))
        },
    );
    let v_gets: Vec<String> = v_log
        .borrow()
        .iter()
        .filter(|l| l.starts_with("get:"))
        .cloned()
        .collect();
    assert_eq!(o_gets, v_gets);
    assert_eq!(o_gets.len(), 3);
}

#[test]
fn purity_1000_string_matrix() {
    // O7 / purity x1000: the string matrix matches the independent
    // reference — stable answers, no drift.
    let pool = ["", "0", "-1", "100", "abc", "12.5", " 42 ", "éü", "0.1"];
    for i in 0..1000 {
        let values = [
            pool[i % pool.len()],
            pool[(i * 7) % pool.len()],
            pool[(i * 13) % pool.len()],
        ];
        let log = RefCell::new(Vec::<String>::new());
        let carrier = run(values, &log);
        let want = vec![
            "get:zen-boost-color-contrast".to_string(),
            "read:zen-boost-color-contrast".to_string(),
            "get:zen-boost-color-brightness".to_string(),
            "read:zen-boost-color-brightness".to_string(),
            "get:zen-boost-color-saturation".to_string(),
            "read:zen-boost-color-saturation".to_string(),
            format!("carrier:{}|{}|{}", values[0], values[1], values[2]),
            "update".to_string(),
        ];
        assert_eq!(*log.borrow(), want, "case {i}");
        assert_eq!(carrier.contrast, values[0], "case {i}");
        assert_eq!(carrier.brightness, values[1], "case {i}");
        assert_eq!(carrier.saturation, values[2], "case {i}");
    }
}
