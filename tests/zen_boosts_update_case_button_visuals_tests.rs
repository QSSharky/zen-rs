// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updateCaseButtonVisuals()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1271` (Q0501 — size 27, SYNC):
// the case-button styling — case-mode write FIRST, then the string
// switch. Pins from probe b264_probe.js C1–C7 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::update_case_button_visuals;
use std::cell::RefCell;

const ID_CASE: &str = "zen-boost-case";
const ID_CASE_TEXT: &str = "zen-boost-case-text";
const CASE_BUTTON: u64 = 1;
const CASE_TEXT: u64 = 2;

fn handle_of(id: &str) -> u64 {
    match id {
        ID_CASE => CASE_BUTTON,
        ID_CASE_TEXT => CASE_TEXT,
        _ => 0,
    }
}

fn run(text_case_override: &str, log: &RefCell<Vec<String>>) {
    update_case_button_visuals(
        text_case_override,
        |id| {
            log.borrow_mut().push(format!("get:{}", handle_of(id)));
            handle_of(id)
        },
        |handle, name, value| {
            log.borrow_mut()
                .push(format!("setAttribute:{handle}:{name}:{value}"))
        },
        |handle, value| log.borrow_mut().push(format!("display:{handle}:{value}")),
    );
}

#[test]
fn unit_leg_order() {
    // C1: the full chain — the TWO get legs FIRST, the case-mode
    // write, then the uppercase arm's mode + display legs (5 legs).
    let log = RefCell::new(Vec::<String>::new());
    run("uppercase", &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "get:1".to_string(),
            "get:2".to_string(),
            "setAttribute:1:case-mode:uppercase".to_string(),
            "setAttribute:1:mode:orange".to_string(),
            "display:2:none".to_string(),
        ]
    );
}

#[test]
fn unit_arm_literal_matrix() {
    // C2: the FOUR arms — the mode + display literals VERBATIM
    // PORT-SIDE (the switch arm literals are the port's own).
    let cases: [(&str, &str, &str); 4] = [
        ("uppercase", "setAttribute:1:mode:orange", "display:2:none"),
        (
            "lowercase",
            "setAttribute:1:mode:orange-red",
            "display:2:none",
        ),
        ("capitalize", "setAttribute:1:mode:red", "display:2:none"),
        ("none", "setAttribute:1:mode:none", "display:2:initial"),
    ];
    for (value, mode_leg, display_leg) in cases {
        let log = RefCell::new(Vec::<String>::new());
        run(value, &log);
        assert_eq!(log.borrow()[3], mode_leg, "mode for {value}");
        assert_eq!(log.borrow()[4], display_leg, "display for {value}");
    }
}

#[test]
fn unit_case_mode_passthrough() {
    // C3: the case-mode attribute value is the RAW field passthrough
    // (the empty string flows; odd values flow).
    for value in ["", "Upper", "uppercase ", "КАПС"] {
        let log = RefCell::new(Vec::<String>::new());
        run(value, &log);
        assert_eq!(log.borrow()[2], format!("setAttribute:1:case-mode:{value}"));
    }
}

#[test]
fn unit_get_order() {
    // C4: the get order — "zen-boost-case" BEFORE
    // "zen-boost-case-text" (:1272-1273).
    let log = RefCell::new(Vec::<String>::new());
    run("none", &log);
    assert_eq!(log.borrow()[0], "get:1");
    assert_eq!(log.borrow()[1], "get:2");
}

#[test]
fn unit_comment_vs_switch_quirk() {
    // C5: the QUIRK — the doc comment says «none, upper, or lower»
    // but the switch cases are the FULL words: "upper"/"lower" fall
    // to the DEFAULT arm (the witness).
    for value in ["upper", "lower"] {
        let log = RefCell::new(Vec::<String>::new());
        run(value, &log);
        assert_eq!(log.borrow()[3], "setAttribute:1:mode:none", "mode {value}");
        assert_eq!(log.borrow()[4], "display:2:initial", "display {value}");
    }
}

#[test]
fn behavioral_default_arm() {
    // C6: an unknown value — the default arm (5 legs; mode none,
    // display initial).
    let log = RefCell::new(Vec::<String>::new());
    run("weird", &log);
    assert_eq!(log.borrow().len(), 5);
    assert_eq!(log.borrow()[3], "setAttribute:1:mode:none");
    assert_eq!(log.borrow()[4], "display:2:initial");
}

#[test]
fn purity_1000_string_matrix() {
    // C7: the string matrix ×1000 against the INDEPENDENT reference
    // (the arm map + the display predicate — a second source).
    let pool = ["uppercase", "lowercase", "capitalize", "", "upper", "x"];
    for i in 0..1000usize {
        let v = pool[i % pool.len()];
        let log = RefCell::new(Vec::<String>::new());
        run(v, &log);
        let mode = match v {
            "uppercase" => "orange",
            "lowercase" => "orange-red",
            "capitalize" => "red",
            _ => "none",
        };
        let disp = if matches!(v, "uppercase" | "lowercase" | "capitalize") {
            "none"
        } else {
            "initial"
        };
        assert_eq!(
            *log.borrow(),
            vec![
                "get:1".to_string(),
                "get:2".to_string(),
                format!("setAttribute:1:case-mode:{v}"),
                format!("setAttribute:1:mode:{mode}"),
                format!("display:2:{disp}"),
            ],
            "case {i}"
        );
    }
}
