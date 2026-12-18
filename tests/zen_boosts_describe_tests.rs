// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `describe()` —
// `src/zen/boosts/ZenBoostShareDialog.mjs:527` (Q0447 — size 4, SYNC):
// the LAMBDA inside updatePaneButtonStyle (Q0446) becomes a
// FIRST-CLASS port (no folding — the pair convention; #11 the first
// non-skip queue head). Pins from probe b263_probe.js D1–D7 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{describe, update_pane_button_style};
use std::cell::RefCell;

const LEFT: u64 = 11;
const RIGHT: u64 = 22;

fn run(button: u64, icon: &str, l10n_id: &str, log: &RefCell<Vec<String>>) {
    describe(
        button,
        icon,
        l10n_id,
        |handle, name, value| {
            log.borrow_mut()
                .push(format!("setAttribute:{handle}:{name}:{value}"))
        },
        |handle, l10n| {
            log.borrow_mut()
                .push(format!("setAttributes:{handle}:{l10n}"))
        },
    );
}

#[test]
fn unit_leg_order() {
    // D1: the TWO legs in source order — setAttribute("icon", icon)
    // FIRST, setAttributes(button, l10nId) SECOND.
    let log = RefCell::new(Vec::<String>::new());
    run(LEFT, "signature", "zen-boost-share-pane-sign", &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "setAttribute:11:icon:signature".to_string(),
            "setAttributes:11:zen-boost-share-pane-sign".to_string(),
        ]
    );
}

#[test]
fn unit_attribute_name_icon_verbatim() {
    // D2: the ATTRIBUTE NAME «icon» is VERBATIM PORT-SIDE (it lives
    // INSIDE the lambda — NOT the icon parameter): any icon value
    // arrives with the name «icon».
    let log = RefCell::new(Vec::<String>::new());
    run(LEFT, "menu", "x", &log);
    assert_eq!(log.borrow()[0], "setAttribute:11:icon:menu");
}

#[test]
fn unit_icon_value_passthrough() {
    // D3: the icon VALUE flows through the seam into the value slot.
    let log = RefCell::new(Vec::<String>::new());
    run(LEFT, "check", "x", &log);
    assert_eq!(log.borrow()[0], "setAttribute:11:icon:check");
}

#[test]
fn unit_l10n_id_passthrough() {
    // D4: the l10n id rides as the PARAMETER through the seam.
    let log = RefCell::new(Vec::<String>::new());
    run(LEFT, "x", "zen-boost-share-pane-done", &log);
    assert_eq!(
        log.borrow()[1],
        "setAttributes:11:zen-boost-share-pane-done"
    );
}

#[test]
fn unit_empty_strings_flow() {
    // D5: the empty strings flow VERBATIM — NO truthiness gate (the
    // Q0481 zap-value contrast).
    let log = RefCell::new(Vec::<String>::new());
    run(LEFT, "", "", &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "setAttribute:11:icon:".to_string(),
            "setAttributes:11:".to_string(),
        ]
    );
}

#[test]
fn unit_pair_witness_describe_seam() {
    // D6: the PAIR witness — update_pane_button_style's describe seam
    // is wired to the describe PORT (the host-wiring shape: the seam
    // closure calls the port with fresh recording closures — the
    // B261 O6 both-ports-one-harness precedent). The not-flipped run
    // arrives the FULL 2-leg describe sequences ×2.
    let log = RefCell::new(Vec::<String>::new());
    update_pane_button_style(
        LEFT,
        RIGHT,
        false,
        false,
        |handle, name| {
            log.borrow_mut()
                .push(format!("removeAttribute:{handle}:{name}"))
        },
        |handle, name, value| {
            log.borrow_mut()
                .push(format!("setAttribute:{handle}:{name}:{value}"))
        },
        |button, icon, l10n_id| {
            describe(
                button,
                icon,
                l10n_id,
                |handle, name, value| {
                    log.borrow_mut()
                        .push(format!("setAttribute:{handle}:{name}:{value}"))
                },
                |handle, l10n| {
                    log.borrow_mut()
                        .push(format!("setAttributes:{handle}:{l10n}"))
                },
            );
        },
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "removeAttribute:22:disabled".to_string(),
            "setAttribute:11:icon:signature".to_string(),
            "setAttributes:11:zen-boost-share-pane-sign".to_string(),
            "setAttribute:22:icon:menu".to_string(),
            "setAttributes:22:zen-boost-share-pane-screenshot-menu".to_string(),
        ]
    );
}

#[test]
fn purity_1000_string_matrix() {
    // D7 / purity x1000: the icon × l10n string matrix matches the
    // independent reference — stable answers, no drift.
    let icons = ["signature", "menu", "remove", "check", "back", "", "x y"];
    let l10ns = [
        "zen-boost-share-pane-sign",
        "zen-boost-share-pane-clear",
        "",
        "l",
    ];
    for i in 0..1000 {
        let icon = icons[i % icons.len()];
        let l10n_id = l10ns[(i * 3) % l10ns.len()];
        let log = RefCell::new(Vec::<String>::new());
        run(LEFT, icon, l10n_id, &log);
        assert_eq!(
            *log.borrow(),
            vec![
                format!("setAttribute:11:icon:{icon}"),
                format!("setAttributes:11:{l10n_id}"),
            ],
            "case {i}"
        );
    }
}
