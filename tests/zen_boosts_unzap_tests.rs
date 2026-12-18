// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `unzap(selector)` —
// `src/zen/boosts/ZenZapOverlayChild.sys.mjs:221` (queue row Q0658 — own
// line, exact, no range; size 7): the fixed four-delegation orchestrator
// composing the DONE sisters (end_zap_preview / cancel_zap /
// on_zap_update). Pins from probe b246_probe.js U1–U4 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{unzap, STATE_SELECTING};
use std::cell::RefCell;
use std::rc::Rc;

/// The observed sendNotify topic (ZenZapOverlayChild.sys.mjs:108 — the
/// private ZAP_LIST_UPDATE_TOPIC constant; the VERBATIM literal is the
/// observable value the seam witnesses).
const ZAP_LIST_UPDATE_TOPIC: &str = "zap-list-update";

/// Run the unit once with a recording seam set; returns the ordered log
/// (the leaf seams of the three composed sisters + the actor call).
fn run(selector: &str) -> Rc<RefCell<Vec<String>>> {
    let log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let l = Rc::clone(&log);
    unzap(
        selector,
        || l.borrow_mut().push("tempHide".to_string()),
        || l.borrow_mut().push("removeHighlight".to_string()),
        |s| l.borrow_mut().push(format!("setState({s})")),
        |sel| l.borrow_mut().push(format!("removeSelector({sel})")),
        || l.borrow_mut().push("updateZapList".to_string()),
        |topic| l.borrow_mut().push(format!("sendNotify({topic})")),
    );
    log
}

/// Independent test reference for the original body
/// (ZenZapOverlayChild.sys.mjs:221-227): the fixed four-delegation
/// sequence, no branch, no guard.
fn reference_unzap(selector: &str, log: &RefCell<Vec<String>>) {
    // this.endZapPreview();
    log.borrow_mut().push("tempHide".to_string());
    log.borrow_mut().push("removeHighlight".to_string());
    // this.#cancelZap();
    log.borrow_mut()
        .push(format!("setState({})", STATE_SELECTING));
    // this.zenBoostsChild.removeZapSelector(selector);
    log.borrow_mut().push(format!("removeSelector({selector})"));
    // this.onZapUpdate();
    log.borrow_mut().push("updateZapList".to_string());
    log.borrow_mut()
        .push(format!("sendNotify({ZAP_LIST_UPDATE_TOPIC})"));
}

#[test]
fn unit_full_six_leg_sequence() {
    // Probe U1: the complete order — the end_zap_preview legs, the
    // cancel_zap setState leg, the actor removeSelector, the
    // on_zap_update legs. No branch, no guard.
    assert_eq!(
        *run(".selector-1").borrow(),
        vec![
            "tempHide".to_string(),
            "removeHighlight".to_string(),
            format!("setState({STATE_SELECTING})"),
            "removeSelector(.selector-1)".to_string(),
            "updateZapList".to_string(),
            format!("sendNotify({ZAP_LIST_UPDATE_TOPIC})"),
        ]
    );
}

#[test]
fn unit_selector_passthrough() {
    // Probe U2: the selector rides into removeSelector verbatim (the
    // JSDoc `:219` «The zapped selector»).
    let log = run(".sel-x");
    assert!(log.borrow().contains(&"removeSelector(.sel-x)".to_string()));
}

#[test]
fn unit_set_state_selecting() {
    // Probe U3: the cancel_zap delegation sets STATE_SELECTING (the
    // constant rides inside the composed sister).
    let log = run(".s");
    assert!(log
        .borrow()
        .contains(&format!("setState({STATE_SELECTING})")));
}

#[test]
fn unit_send_notify_topic_verbatim() {
    // Probe U4: the on_zap_update delegation sends the «zap-list-
    // update» topic VERBATIM (the private constant's value).
    let log = run(".s");
    assert!(log
        .borrow()
        .contains(&format!("sendNotify({ZAP_LIST_UPDATE_TOPIC})")));
}

#[test]
fn unit_delegation_order_end_preview_first() {
    // The endZapPreview legs are FIRST (before cancelZap), the
    // onZapUpdate legs LAST — the source order of the four calls.
    let log = run(".s");
    let borrowed = log.borrow();
    assert_eq!(borrowed[0], "tempHide");
    assert_eq!(borrowed[1], "removeHighlight");
    assert_eq!(
        borrowed.last().expect("log non-empty"),
        &format!("sendNotify({ZAP_LIST_UPDATE_TOPIC})")
    );
}

#[test]
fn unit_empty_selector() {
    // An empty selector still runs the full sequence (the port carries it
    // verbatim — no emptiness guard exists in the body).
    let log = run("");
    assert!(log.borrow().contains(&"removeSelector()".to_string()));
    assert_eq!(log.borrow().len(), 6);
}

#[test]
fn unit_no_guard_always_full() {
    // The body has NO branch and NO guard: every invocation runs all six
    // legs regardless of the selector (the reference witnesses it).
    for selector in [".a", ".b", "x", ""] {
        let log = run(selector);
        assert_eq!(log.borrow().len(), 6, "selector={selector:?}");
    }
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference over the selector set.
    for selector in [".a", ".sel-x", "", "very.long.selector"] {
        let port = run(selector);
        let reference = RefCell::new(Vec::new());
        reference_unzap(selector, &reference);
        assert_eq!(*port.borrow(), *reference.borrow(), "selector={selector:?}");
    }
}
