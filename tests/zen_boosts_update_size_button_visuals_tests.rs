// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updateSizeButtonVisuals()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1303` (Q0502 — size 36, SYNC):
// the size-button styling — the numeric switch (NO default — the
// fall-through quirk) then the UNCONDITIONAL percentage tail. Pins
// from probe b264_probe.js S1–S7 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::update_size_button_visuals;
use std::cell::RefCell;

const ID_SIZE: &str = "zen-boost-size";
const ID_SIZE_TEXT: &str = "zen-boost-size-text";
const ID_SIZE_VALUE: &str = "zen-boost-size-value";
const SIZE_BUTTON: u64 = 3;
const SIZE_TEXT: u64 = 4;
const SIZE_VALUE: u64 = 5;

fn handle_of(id: &str) -> u64 {
    match id {
        ID_SIZE => SIZE_BUTTON,
        ID_SIZE_TEXT => SIZE_TEXT,
        ID_SIZE_VALUE => SIZE_VALUE,
        _ => 0,
    }
}

fn run(size_override: f64, log: &RefCell<Vec<String>>) {
    update_size_button_visuals(
        size_override,
        |id| {
            log.borrow_mut().push(format!("get:{}", handle_of(id)));
            handle_of(id)
        },
        |handle, name, value| {
            log.borrow_mut()
                .push(format!("setAttribute:{handle}:{name}:{value}"))
        },
        |handle, value| log.borrow_mut().push(format!("display:{handle}:{value}")),
        |handle, value| log.borrow_mut().push(format!("setHTML:{handle}:{value}")),
    );
}

#[test]
fn unit_leg_order() {
    // S1: the full chain — the THREE get legs FIRST, the 1.1 arm's
    // legs, then the tail setHTML (7 legs).
    let log = RefCell::new(Vec::<String>::new());
    run(1.1, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "get:3".to_string(),
            "get:4".to_string(),
            "get:5".to_string(),
            "setAttribute:3:mode:orange".to_string(),
            "display:4:none".to_string(),
            "display:5:initial".to_string(),
            "setHTML:5:110%".to_string(),
        ]
    );
}

#[test]
fn unit_arm_literal_matrix() {
    // S2: the FIVE arms — the mode + display literals VERBATIM
    // PORT-SIDE. Arm 1 is the exception: text "initial", value
    // "none"; every other arm: text "none", value "initial".
    let cases: [(f64, &str, &str, &str); 5] = [
        (
            1.0,
            "setAttribute:3:mode:none",
            "display:4:initial",
            "display:5:none",
        ),
        (
            1.1,
            "setAttribute:3:mode:orange",
            "display:4:none",
            "display:5:initial",
        ),
        (
            1.25,
            "setAttribute:3:mode:orange-red",
            "display:4:none",
            "display:5:initial",
        ),
        (
            1.5,
            "setAttribute:3:mode:red",
            "display:4:none",
            "display:5:initial",
        ),
        (
            0.9,
            "setAttribute:3:mode:blue",
            "display:4:none",
            "display:5:initial",
        ),
    ];
    for (v, mode_leg, text_leg, value_leg) in cases {
        let log = RefCell::new(Vec::<String>::new());
        run(v, &log);
        assert_eq!(log.borrow()[3], mode_leg, "mode {v}");
        assert_eq!(log.borrow()[4], text_leg, "text {v}");
        assert_eq!(log.borrow()[5], value_leg, "value {v}");
    }
}

#[test]
fn unit_no_default_fall_through() {
    // S3: the QUIRK — NO default: 2.0 produces NO mode/display legs,
    // only the THREE get legs + the tail setHTML (4 legs).
    let log = RefCell::new(Vec::<String>::new());
    run(2.0, &log);
    assert_eq!(log.borrow().len(), 4);
    assert_eq!(log.borrow()[3], "setHTML:5:200%");
}

#[test]
fn unit_set_html_exact_strings() {
    // S4: the tail is UNCONDITIONAL and the percentage strings are
    // the EXACT IEEE values pinned from Node v24 (Math.round(x*100)
    // — 1.15*100 = 114.99999999999999 rounds to 115).
    let cases: [(f64, &str); 9] = [
        (1.0, "100%"),
        (1.1, "110%"),
        (1.25, "125%"),
        (1.5, "150%"),
        (0.9, "90%"),
        (1.15, "115%"),
        (2.0, "200%"),
        (0.5, "50%"),
        (1.333, "133%"),
    ];
    for (v, want) in cases {
        let log = RefCell::new(Vec::<String>::new());
        run(v, &log);
        assert_eq!(
            log.borrow()[log.borrow().len() - 1],
            format!("setHTML:5:{want}"),
            "v={v}"
        );
    }
}

#[test]
fn unit_exact_f64_compare() {
    // S5: the comparisons are EXACT f64 equality (JS ===):
    // 1.1000000000000001 IS the 1.1 arm (same double after rounding);
    // 1.2 (no arm) falls through.
    let log = RefCell::new(Vec::<String>::new());
    run(1.1000000000000001, &log);
    assert_eq!(log.borrow()[3], "setAttribute:3:mode:orange");
    let log2 = RefCell::new(Vec::<String>::new());
    run(1.2, &log2);
    assert_eq!(log2.borrow().len(), 4);
}

#[test]
fn unit_get_order() {
    // S6: the get order — size, size-text, size-value (:1304-1306).
    let log = RefCell::new(Vec::<String>::new());
    run(1.0, &log);
    assert_eq!(log.borrow()[0], "get:3");
    assert_eq!(log.borrow()[1], "get:4");
    assert_eq!(log.borrow()[2], "get:5");
}

#[test]
fn purity_1000_numeric_matrix() {
    // S7: the numeric matrix ×1000 against the INDEPENDENT reference
    // (the arm table + the EXACT pinned percentage strings — a
    // second source, not a re-derivation).
    let pool = [1.0f64, 1.1, 1.25, 1.5, 0.9, 2.0, 0.5, 1.15];
    let pct: [(f64, &str); 8] = [
        (1.0, "100%"),
        (1.1, "110%"),
        (1.25, "125%"),
        (1.5, "150%"),
        (0.9, "90%"),
        (2.0, "200%"),
        (0.5, "50%"),
        (1.15, "115%"),
    ];
    for i in 0..1000usize {
        let v = pool[i % pool.len()];
        let log = RefCell::new(Vec::<String>::new());
        run(v, &log);
        let mut want = vec![
            "get:3".to_string(),
            "get:4".to_string(),
            "get:5".to_string(),
        ];
        if v == 1.0 {
            want.push("setAttribute:3:mode:none".to_string());
            want.push("display:4:initial".to_string());
            want.push("display:5:none".to_string());
        } else if v == 1.1 {
            want.push("setAttribute:3:mode:orange".to_string());
            want.push("display:4:none".to_string());
            want.push("display:5:initial".to_string());
        } else if v == 1.25 {
            want.push("setAttribute:3:mode:orange-red".to_string());
            want.push("display:4:none".to_string());
            want.push("display:5:initial".to_string());
        } else if v == 1.5 {
            want.push("setAttribute:3:mode:red".to_string());
            want.push("display:4:none".to_string());
            want.push("display:5:initial".to_string());
        } else if v == 0.9 {
            want.push("setAttribute:3:mode:blue".to_string());
            want.push("display:4:none".to_string());
            want.push("display:5:initial".to_string());
        }
        let (_, pct_str) = pct
            .iter()
            .find(|(p, _)| *p == v)
            .expect("pool value in pct table");
        want.push(format!("setHTML:5:{pct_str}"));
        assert_eq!(*log.borrow(), want, "case {i}");
    }
}
