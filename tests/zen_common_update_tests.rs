// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `update(visible)` —
// `src/zen/common/modules/ZenUIManager.mjs:694` (Q0823 — size 3):
// the bookmark-collapse listener closure. Citation: ZenUIManager.
// mjs:694 — the queue row Q0823 (exact line, no range). Pins from
// probe b171_probe.js U1–U4, P-U (Node v24 host-language
// reimplementation; NOT original-code runs). The unit is reached via
// the FULL module path — it is NOT re-exported at the common level
// (the about-module `update` collision, B167 ambiguous-glob lesson).
// Siblings (name-only — the B169 audit lesson: foreign file:line
// comments are competing FIRST citation edges): `_isOwner` (Q0812 —
// its own binary), `generateUuidv4` (Q0819 — its own binary).
use rewritten_rust::zen::common::urlbar_delegates::update;

/// The shared operation log — every seam call appends its tag; the
/// GLOBAL order is the pin (the probe SEQ model).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rec(log: &Log, tag: &str) {
    log.borrow_mut().push(tag.to_string());
}

/// The PORT-OWNED attribute literal — pinned EXACTLY here (dashes
/// NOT underscores; the «has-bookmarks» suffix, NOT «bookmarks»).
const BOOKMARK_ATTR: &str = "zen-has-bookmarks";

/// The IN-TEST reference — the closure body as an explicit two-argument
/// call; distinct code path from the unit (the `is_moving_tab` test
/// template precedent).
fn ref_update(visible: bool, log: &Log) {
    let l = log.clone();
    let toggle_attribute = move |attr: &str, v: bool| {
        rec(&l, &format!("doc:toggleAttribute({attr},{v})"));
    };
    toggle_attribute("zen-has-bookmarks", visible);
}

/// Run the port with a logging seam.
fn run_update(visible: bool, log: &Log) {
    let l = log.clone();
    update(visible, move |attr, v| {
        rec(&l, &format!("doc:toggleAttribute({attr},{v})"));
    });
}

#[test]
fn unit_attribute_literal_verbatim() {
    // U1 — THE LITERAL PIN: the seam receives EXACTLY
    // «zen-has-bookmarks» — dashes, NOT underscores (the
    // «zen_has_bookmarks» variant would fail this pin); the
    // «has-bookmarks» suffix, NOT «bookmarks».
    let log = new_log();
    run_update(true, &log);
    assert_eq!(
        log.borrow().clone(),
        vec!["doc:toggleAttribute(zen-has-bookmarks,true)".to_string()]
    );
}

#[test]
fn unit_visible_forwards_verbatim_both_polarities() {
    // U2: `visible` passes VERBATIM — true AND false (the closure
    // never coerces, never negates).
    let log = new_log();
    run_update(false, &log);
    run_update(true, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "doc:toggleAttribute(zen-has-bookmarks,false)".to_string(),
            "doc:toggleAttribute(zen-has-bookmarks,true)".to_string(),
        ]
    );
}

#[test]
fn unit_single_hop_no_return() {
    // U3: ONE call → EXACTLY ONE hop; the unit returns NOTHING
    // (the JS undefined — the port's `()` mirrors it).
    let log = new_log();
    run_update(true, &log);
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — both polarities × the reference: the port
    // equals the IN-TEST reference on the logged tag of EVERY cell.
    for &visible in &[true, false] {
        let log_port = new_log();
        run_update(visible, &log_port);
        let log_ref = new_log();
        ref_update(visible, &log_ref);
        assert_eq!(
            log_port.borrow().clone(),
            log_ref.borrow().clone(),
            "visible={visible}"
        );
    }
}

#[test]
fn unit_purity_x1000() {
    // P-U: 1000 alternating calls — the literal stays stable, only
    // `visible` alternates (the unit holds no state).
    let log = new_log();
    for i in 0..1000 {
        let visible = i % 2 == 0;
        let l = log.clone();
        update(visible, move |attr, v| {
            rec(&l, &format!("doc:toggleAttribute({attr},{v})"));
        });
        assert_eq!(
            log.borrow()[i],
            format!("doc:toggleAttribute({BOOKMARK_ATTR},{visible})")
        );
    }
}

#[test]
fn unit_security_no_extra_surface() {
    // SECURITY: the seam receives ONLY the constant literal + the
    // boolean — no string input exists (visible is bool, the
    // attribute is port-owned); inert payloads are INCONCEIVABLE.
    let log = new_log();
    run_update(true, &log);
    run_update(false, &log);
    let tags = log.borrow().clone();
    assert_eq!(tags.len(), 2);
    assert!(tags[0].starts_with("doc:toggleAttribute(zen-has-bookmarks,"));
    assert!(tags[1].starts_with("doc:toggleAttribute(zen-has-bookmarks,"));
}

#[test]
fn unit_seam_kind_is_toggle_attribute_only() {
    // U4 — THE SEAM-KIND PIN: the unit calls ONLY the injected
    // toggle_attribute seam — never a getter/setter-shaped hop. The
    // log tag proves the single dispatch.
    let log = new_log();
    run_update(true, &log);
    let tags = log.borrow().clone();
    assert_eq!(tags.len(), 1);
    assert!(tags[0].starts_with("doc:toggleAttribute("));
    assert!(!tags[0].contains("getElementById"));
    assert!(!tags[0].contains("setAttribute"));
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The siblings `_isOwner` (Q0812 — its own binary) and
    // `generateUuidv4` (Q0819 — its own binary): the units share NO
    // state — an adversarial interleaving never cross-wires (probe
    // P-T2 shape; siblings by NAME ONLY).
    let log = new_log();
    let (l1, l2, l3, l4) = (log.clone(), log.clone(), log.clone(), log.clone());
    update(true, move |attr, v| {
        rec(&l1, &format!("{attr}|{v}"));
    });
    rewritten_rust::zen::common::urlbar_delegates::is_owner(6, move |seq| {
        rec(&l2, &format!("isOwner({seq})"));
        true
    });
    rewritten_rust::zen::common::urlbar_delegates::generate_uuidv4(
        move || {
            rec(&l3, "gen");
            8
        },
        move |h| {
            rec(&l4, &format!("str({h})"));
            String::new()
        },
    );
    assert_eq!(
        log.borrow().clone(),
        vec![
            "zen-has-bookmarks|true".to_string(),
            "isOwner(6)".to_string(),
            "gen".to_string(),
            "str(8)".to_string(),
        ]
    );
}
