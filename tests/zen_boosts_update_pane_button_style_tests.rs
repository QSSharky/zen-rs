// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updatePaneButtonStyle()` —
// `src/zen/boosts/ZenBoostShareDialog.mjs:524` (Q0446 — size 21, SYNC):
// the pane-button styler — removeAttribute FIRST, the isPaneFlipped
// BRANCH with the EARLY RETURN, 5 icon + 5 l10n literals VERBATIM;
// the describe LAMBDA (Q0447) rides as the FnMut seam — the harness
// wires the describe PORT into it (the D6 host-wiring shape). Pins
// from probe b263_probe.js U1–U7 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{describe, update_pane_button_style};
use std::cell::RefCell;

const LEFT: u64 = 11;
const RIGHT: u64 = 22;

fn run(is_pane_flipped: bool, has_signature: bool, log: &RefCell<Vec<String>>) {
    update_pane_button_style(
        LEFT,
        RIGHT,
        is_pane_flipped,
        has_signature,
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
}

#[test]
fn unit_not_flipped_branch() {
    // U1: the not-flipped branch — removeAttribute FIRST, then
    // describe(left, signature, sign) + describe(right, menu,
    // screenshot-menu) — FIVE log entries; has_signature does NOT
    // matter on this branch.
    let log = RefCell::new(Vec::<String>::new());
    run(false, true, &log);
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
fn unit_flipped_with_signature() {
    // U2: flipped + hasSignature — the CHECK branch: remove,
    // describe(right, remove, clear), describe(left, check, done) —
    // FIVE entries; NO disabled-write leg.
    let log = RefCell::new(Vec::<String>::new());
    run(true, true, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "removeAttribute:22:disabled".to_string(),
            "setAttribute:22:icon:remove".to_string(),
            "setAttributes:22:zen-boost-share-pane-clear".to_string(),
            "setAttribute:11:icon:check".to_string(),
            "setAttributes:11:zen-boost-share-pane-done".to_string(),
        ]
    );
}

#[test]
fn unit_flipped_without_signature() {
    // U3: flipped + !hasSignature — the BACK branch: remove,
    // describe(right, remove, clear), describe(left, back, back),
    // setAttribute(right, "disabled", "true") LAST — SIX entries.
    let log = RefCell::new(Vec::<String>::new());
    run(true, false, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "removeAttribute:22:disabled".to_string(),
            "setAttribute:22:icon:remove".to_string(),
            "setAttributes:22:zen-boost-share-pane-clear".to_string(),
            "setAttribute:11:icon:back".to_string(),
            "setAttributes:11:zen-boost-share-pane-back".to_string(),
            "setAttribute:22:disabled:true".to_string(),
        ]
    );
}

#[test]
fn unit_literals_verbatim() {
    // U4: the 5 icon + 5 l10n literals VERBATIM across the runs (the
    // probe U4 witness — the sorted sets match exactly).
    let mut icons: Vec<String> = Vec::new();
    let mut l10ns: Vec<String> = Vec::new();
    for flipped in [false, true] {
        for has_sig in [false, true] {
            let log = RefCell::new(Vec::<String>::new());
            run(flipped, has_sig, &log);
            for leg in log.borrow().iter() {
                if let Some(rest) = leg.strip_prefix("setAttribute:") {
                    let parts: Vec<&str> = rest.split(':').collect();
                    if parts[1] == "icon" {
                        let v = parts[2].to_string();
                        if !icons.contains(&v) {
                            icons.push(v);
                        }
                    }
                } else if let Some(rest) = leg.strip_prefix("setAttributes:") {
                    // the l10n leg format: setAttributes:{handle}:{id}
                    // — take everything after the FIRST colon (the
                    // l10n ids contain no colons).
                    let (_, id) = rest.split_once(':').expect("handle present");
                    let joined = id.to_string();
                    if !l10ns.contains(&joined) {
                        l10ns.push(joined);
                    }
                }
            }
        }
    }
    icons.sort();
    l10ns.sort();
    assert_eq!(icons, vec!["back", "check", "menu", "remove", "signature"]);
    assert_eq!(
        l10ns,
        vec![
            "zen-boost-share-pane-back",
            "zen-boost-share-pane-clear",
            "zen-boost-share-pane-done",
            "zen-boost-share-pane-screenshot-menu",
            "zen-boost-share-pane-sign",
        ]
    );
}

#[test]
fn unit_disabled_write_order() {
    // U5: remove_attribute("disabled") is leg 0 on EVERY branch; the
    // set-write («true») rides LAST on the back branch and is ABSENT
    // on the other two.
    let log = RefCell::new(Vec::<String>::new());
    run(false, false, &log);
    let legs = log.borrow();
    assert_eq!(legs[0], "removeAttribute:22:disabled");
    assert!(!legs.iter().any(|l| l == "setAttribute:22:disabled:true"));
    drop(legs);
    let log = RefCell::new(Vec::<String>::new());
    run(true, false, &log);
    let legs = log.borrow();
    assert_eq!(legs[0], "removeAttribute:22:disabled");
    assert_eq!(
        legs.last().expect("legs present"),
        "setAttribute:22:disabled:true"
    );
}

#[test]
fn unit_early_return_witness() {
    // U6: the not-flipped branch ENDS at the menu l10n leg (the
    // EARLY RETURN — the clear/back legs never arrive); exactly FIVE
    // entries.
    let log = RefCell::new(Vec::<String>::new());
    run(false, false, &log);
    let legs = log.borrow();
    assert_eq!(legs.len(), 5);
    assert_eq!(
        legs[4],
        "setAttributes:22:zen-boost-share-pane-screenshot-menu"
    );
    assert!(!legs
        .iter()
        .any(|l| l.contains("pane-clear") || l.contains("pane-back")));
}

#[test]
fn purity_1000_branch_matrix() {
    // U7 / purity x1000: the (is_pane_flipped, has_signature) branch
    // matrix matches the independent reference — stable answers, no
    // drift.
    for i in 0..1000 {
        let flipped = i % 2 == 0;
        let has_sig = (i * 7) % 2 == 0;
        let log = RefCell::new(Vec::<String>::new());
        run(flipped, has_sig, &log);
        // Independent reference:
        let mut want = vec!["removeAttribute:22:disabled".to_string()];
        if !flipped {
            want.push("setAttribute:11:icon:signature".to_string());
            want.push("setAttributes:11:zen-boost-share-pane-sign".to_string());
            want.push("setAttribute:22:icon:menu".to_string());
            want.push("setAttributes:22:zen-boost-share-pane-screenshot-menu".to_string());
        } else {
            want.push("setAttribute:22:icon:remove".to_string());
            want.push("setAttributes:22:zen-boost-share-pane-clear".to_string());
            if has_sig {
                want.push("setAttribute:11:icon:check".to_string());
                want.push("setAttributes:11:zen-boost-share-pane-done".to_string());
            } else {
                want.push("setAttribute:11:icon:back".to_string());
                want.push("setAttributes:11:zen-boost-share-pane-back".to_string());
                want.push("setAttribute:22:disabled:true".to_string());
            }
        }
        assert_eq!(*log.borrow(), want, "case {i}");
    }
}
