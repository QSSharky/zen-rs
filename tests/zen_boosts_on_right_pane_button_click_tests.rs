// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onRightPaneButtonClick(event)` —
// `src/zen/boosts/ZenBoostShareDialog.mjs:504` (Q0445 — size 15, SYNC): the
// pane-flip guard with the EARLY return (the style leg never runs on the
// popup path); the VERBATIM openPopup literals ("after_end" + 0/4) port-side;
// the CONDITIONAL resetSignature (hasSignature) + the UNCONDITIONAL
// updatePaneButtonStyle on the flipped path. Pins from probe b253_probe.js
// P1–P6 (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::on_right_pane_button_click;
use std::cell::RefCell;

#[test]
fn unit_not_flipped_popup_and_early_return() {
    // P1: the NOT-flipped pane → the openPopup leg ONLY — the early return
    // skips BOTH the reset AND the style legs.
    let order = RefCell::new(Vec::<String>::new());
    on_right_pane_button_click(
        false,
        true,
        7,
        |anchor, placement, x, y| {
            order
                .borrow_mut()
                .push(format!("openPopup:{anchor}:{placement}:{x}:{y}"));
        },
        || order.borrow_mut().push("resetSignature".to_string()),
        || order.borrow_mut().push("updatePaneButtonStyle".to_string()),
    );
    assert_eq!(*order.borrow(), vec!["openPopup:7:after_end:0:4"]);
}

#[test]
fn unit_flipped_with_signature_reset_then_style() {
    // P2: the flipped pane WITH a signature → reset THEN style.
    let order = RefCell::new(Vec::<&str>::new());
    on_right_pane_button_click(
        true,
        true,
        7,
        |_, _, _, _| (),
        || order.borrow_mut().push("resetSignature"),
        || order.borrow_mut().push("updatePaneButtonStyle"),
    );
    assert_eq!(
        *order.borrow(),
        vec!["resetSignature", "updatePaneButtonStyle"]
    );
}

#[test]
fn unit_flipped_without_signature_style_only() {
    // P3: the flipped pane WITHOUT a signature → the style leg ONLY (the
    // conditional reset does NOT run).
    let order = RefCell::new(Vec::<&str>::new());
    on_right_pane_button_click(
        true,
        false,
        7,
        |_, _, _, _| (),
        || order.borrow_mut().push("resetSignature"),
        || order.borrow_mut().push("updatePaneButtonStyle"),
    );
    assert_eq!(*order.borrow(), vec!["updatePaneButtonStyle"]);
}

#[test]
fn unit_popup_literals_verbatim() {
    // P4: the openPopup literals VERBATIM port-side — the placement
    // "after_end" + the offsets 0/4 (the exact bytes).
    let seen = RefCell::new(String::new());
    on_right_pane_button_click(
        false,
        false,
        1,
        |_, placement, x, y| *seen.borrow_mut() = format!("{placement}|{x}|{y}"),
        || (),
        || (),
    );
    assert_eq!(seen.borrow().as_str(), "after_end|0|4");
}

#[test]
fn unit_anchor_handle_flows() {
    // P5: the anchor handle (event.currentTarget) flows to the seam.
    let seen = RefCell::new(0);
    on_right_pane_button_click(
        false,
        false,
        42,
        |anchor, _, _, _| *seen.borrow_mut() = anchor,
        || (),
        || (),
    );
    assert_eq!(*seen.borrow(), 42);
}

#[test]
fn unit_branch_matrix_reference() {
    // P6: the branch matrix matches the independent reference over the
    // (flipped × signature) spread.
    for flipped in [false, true] {
        for sig in [false, true] {
            let order = RefCell::new(Vec::<&str>::new());
            on_right_pane_button_click(
                flipped,
                sig,
                0,
                |_, _, _, _| order.borrow_mut().push("openPopup"),
                || order.borrow_mut().push("resetSignature"),
                || order.borrow_mut().push("updatePaneButtonStyle"),
            );
            let expect: Vec<&str> = if !flipped {
                vec!["openPopup"]
            } else if sig {
                vec!["resetSignature", "updatePaneButtonStyle"]
            } else {
                vec!["updatePaneButtonStyle"]
            };
            assert_eq!(*order.borrow(), expect, "flipped={flipped} sig={sig}");
        }
    }
}

#[test]
fn purity_1000_branch_matrix() {
    // Purity x1000: the leg sequence matches the independent reference
    // over the spread — stable answers, no drift.
    for i in 0..1000 {
        let flipped = i % 2 == 0;
        let sig = i % 3 == 0;
        let order = RefCell::new(Vec::<&str>::new());
        on_right_pane_button_click(
            flipped,
            sig,
            0,
            |_, _, _, _| order.borrow_mut().push("openPopup"),
            || order.borrow_mut().push("resetSignature"),
            || order.borrow_mut().push("updatePaneButtonStyle"),
        );
        let expect: Vec<&str> = if !flipped {
            vec!["openPopup"]
        } else if sig {
            vec!["resetSignature", "updatePaneButtonStyle"]
        } else {
            vec!["updatePaneButtonStyle"]
        };
        assert_eq!(*order.borrow(), expect, "case {i}");
    }
}
