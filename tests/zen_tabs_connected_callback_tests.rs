// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `connectedCallback()` —
// `src/zen/tabs/ZenEssentialsPromo.mjs:22` (Q2983 — size 9): the
// custom-element connection callback with the double guard.
// Citation: ZenEssentialsPromo.mjs:22 — the queue row Q2983 (exact
// line, no range). Pins from probe b167_probe.js K1–K6, P-K (Node
// v24 host-language reimplementation; NOT original-code runs).
// Siblings (name-only): `remove` (Q2984), `create_zen_essentials_promo`
// (Q2985), `update_pinned_height` (Q2982 — B166, already DONE).
use rewritten_rust::zen::tabs::essentials_promo::{
    connected_callback, create_zen_essentials_promo, remove, PromoCreateOutcome,
};

/// The shared operation log — every seam call appends its tag; the
/// GLOBAL order is the pin (the probe SEQ model).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rec(log: &Log, tag: &str) {
    log.borrow_mut().push(tag.to_string());
}

/// The IN-TEST reference — the guard logic as an explicit if/else
/// EXPRESSION over the two boolean inputs; distinct code path from
/// the unit's early-return encoding (the `is_moving_tab` test
/// template precedent).
fn ref_connected(has_connected: bool, delay: bool) -> bool {
    if delay || has_connected {
        has_connected
    } else {
        true
    }
}

#[test]
fn unit_delay_guard_early_return() {
    // K1: the delay answer TRUE fires the guard ALONE — ZERO
    // effects: no fragment read, no append, no classList add; the
    // returned field value stays the input FALSE (the guard path
    // leaves the private field UNCHANGED).
    let log = new_log();
    let l2 = log.clone();
    let r = connected_callback(
        41,
        false,
        move |el| {
            rec(&l2, &format!("el:delayConnectedCallback({el})"));
            true
        },
        |_| 66,
        |_, _| {},
        |_, _| {},
    );
    assert_eq!(
        log.borrow().clone(),
        vec!["el:delayConnectedCallback(41)".to_string()]
    );
    assert!(!r, "the guard path returns the UNCHANGED field");
}

#[test]
fn unit_has_connected_guard_early_return() {
    // K2: the private-field guard TRUE (delay FALSE) fires the
    // guard independently — the `||` right operand alone suffices.
    let log = new_log();
    let l2 = log.clone();
    let r = connected_callback(
        41,
        true,
        move |el| {
            rec(&l2, &format!("el:delayConnectedCallback({el})"));
            false
        },
        |_| 66,
        |_, _| {},
        |_, _| {},
    );
    assert_eq!(log.borrow().len(), 1);
    assert!(r, "the guard path returns the UNCHANGED field (TRUE)");
}

#[test]
fn unit_full_path_sequence_and_literal() {
    // K3+K4+K5: both guards FALSE → the FULL path in the exact
    // order: delay → fragment read → appendChild → classList.add
    // with the VERBATIM literal «zen-drop-target»; returns TRUE.
    let log = new_log();
    let (a, b, c, d) = (log.clone(), log.clone(), log.clone(), log.clone());
    let r = connected_callback(
        41,
        false,
        move |el| {
            rec(&a, &format!("el:delayConnectedCallback({el})"));
            false
        },
        move |el| {
            rec(&b, "el:constructor.fragment read");
            66
        },
        move |el, frag| rec(&c, &format!("el:appendChild({el},{frag})")),
        move |el, cls| rec(&d, &format!("el:classList.add({cls})")),
    );
    assert_eq!(
        log.borrow().clone(),
        vec![
            "el:delayConnectedCallback(41)".to_string(),
            "el:constructor.fragment read".to_string(),
            "el:appendChild(41,66)".to_string(),
            "el:classList.add(zen-drop-target)".to_string(),
        ]
    );
    assert!(r);
}

#[test]
fn unit_both_guards_and_short_circuit() {
    // K6: BOTH guards TRUE → the guard path with ONE log entry —
    // the `||` left operand (the delay hop) ALWAYS evaluates, the
    // right operand is the short-circuit winner.
    let log = new_log();
    let l2 = log.clone();
    let r = connected_callback(
        41,
        true,
        move |el| {
            rec(&l2, &format!("el:delayConnectedCallback({el})"));
            true
        },
        |_| 66,
        |_, _| {},
        |_, _| {},
    );
    assert_eq!(log.borrow().len(), 1, "the delay hop fires EXACTLY once");
    assert!(r);
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — 2×2 (has_connected × delay): the port's return
    // equals the IN-TEST reference on EVERY cell.
    let mut combos = 0;
    for &has_connected in &[false, true] {
        for &delay in &[false, true] {
            let log = new_log();
            let l2 = log.clone();
            let got = connected_callback(
                41,
                has_connected,
                move |_| {
                    rec(&l2, "el:delayConnectedCallback");
                    delay
                },
                |_| 66,
                |_, _| {},
                |_, _| {},
            );
            assert_eq!(
                got,
                ref_connected(has_connected, delay),
                "hc={has_connected} delay={delay}"
            );
            combos += 1;
        }
    }
    assert_eq!(combos, 4);
}

#[test]
fn unit_element_forwarded_verbatim() {
    // The element handle reaches the guard seam EXACTLY as passed —
    // 0, 41 and u64::MAX all forward untouched (the port adds no
    // transformation).
    let log = new_log();
    for el in [0u64, 41, u64::MAX] {
        let l2 = log.clone();
        connected_callback(
            el,
            false,
            move |e| {
                rec(&l2, &format!("el:delay({e})"));
                true
            },
            |_| 66,
            |_, _| {},
            |_, _| {},
        );
    }
    assert_eq!(
        log.borrow().clone(),
        vec![
            "el:delay(0)".to_string(),
            "el:delay(41)".to_string(),
            "el:delay(18446744073709551615)".to_string(),
        ]
    );
}

#[test]
fn unit_purity_x1000() {
    // P-K: 1000 interleaved runs (guard / full) — the results
    // never deviate and the log grows by EXACTLY the expected
    // entries per scenario (the port holds no state).
    for i in 0..1000 {
        let log = new_log();
        let l2 = log.clone();
        let guard = connected_callback(
            41,
            false,
            move |_| {
                rec(&l2, "el:delay");
                true
            },
            |_| 66,
            |_, _| {},
            |_, _| {},
        );
        assert!(!guard);
        assert_eq!(log.borrow().len(), 1);
        let log2 = new_log();
        let (a, b, c, d) = (log2.clone(), log2.clone(), log2.clone(), log2.clone());
        let full = connected_callback(
            41,
            false,
            move |_| {
                rec(&a, "el:delay");
                false
            },
            move |_| {
                rec(&b, "el:frag");
                66
            },
            move |_, _| rec(&c, "el:append"),
            move |_, _| rec(&d, "el:cls"),
        );
        assert!(full);
        assert_eq!(log2.borrow().len(), 4);
        let _ = i;
    }
}

#[test]
fn unit_security_inert_payloads() {
    // Inert payloads labeled: `<script>alert(1)</script>`,
    // `javascript:alert(1)`, `; rm -rf /` — represented as the
    // ELEMENT handle: the port forwards it verbatim to every seam;
    // the class-list literal stays the port-owned VERBATIM string
    // (the payload never reaches it).
    let payloads: [u64; 3] = [0xDEADBEEF, 0x534352495054, 0x726D2072662F];
    for p in &payloads {
        let log = new_log();
        let (a, b, c, d) = (log.clone(), log.clone(), log.clone(), log.clone());
        let r = connected_callback(
            *p,
            false,
            move |el| {
                rec(&a, &format!("el:delay({el})"));
                false
            },
            move |el| {
                rec(&b, &format!("el:frag({el})"));
                66
            },
            move |el, frag| rec(&c, &format!("el:append({el},{frag})")),
            move |_, cls| rec(&d, &format!("el:cls({cls})")),
        );
        assert!(r);
        // the literal pin holds regardless of the payload handle:
        assert!(log.borrow().iter().any(|t| t == "el:cls(zen-drop-target)"));
    }
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The trio siblings `remove` (ZenEssentialsPromo.mjs:32 — Q2984
    // in its own binary) and `create_zen_essentials_promo`
    // (ZenEssentialsPromo.mjs:50 — Q2985 in its own binary) plus
    // `update_pinned_height` (Q2982 — B166, DONE): the units share
    // NO state — an adversarial interleaving never cross-wires.
    let log = new_log();
    let (a, b, c, d) = (log.clone(), log.clone(), log.clone(), log.clone());
    connected_callback(
        41,
        false,
        move |el| {
            rec(&a, &format!("el:delay({el})"));
            false
        },
        move |el| {
            rec(&b, &format!("el:frag({el})"));
            66
        },
        move |el, frag| rec(&c, &format!("el:append({el},{frag})")),
        move |_, cls| rec(&d, &format!("el:cls({cls})")),
    );
    // (the connected_callback closures consumed a–d; the remove and
    // create seams get FRESH clones — the clone-per-closure lesson.)
    let (e, f, g) = (log.clone(), log.clone(), log.clone());
    remove(
        41,
        |_| Some(55),
        move |_| rec(&e, "sec:delete"),
        move |_| rec(&f, "el:super"),
        move || rec(&g, "ws:update"),
    );
    let (h, i, j) = (log.clone(), log.clone(), log.clone());
    let outcome = create_zen_essentials_promo(
        Some(5),
        || 77,
        |_| Some(55),
        |_| None,
        |_| 0,
        |_| 88,
        move |_, _| rec(&h, "sec:append"),
        move |_, _| rec(&i, "sec:set"),
        |_| 100,
        move || rec(&j, "ws:update"),
    );
    let tags = log.borrow().clone();
    // the guard seam, fragment, append and the class literal…
    assert!(tags.contains(&"el:delay(41)".to_string()));
    assert!(tags.contains(&"el:cls(zen-drop-target)".to_string()));
    // …the remove tail fired the composed delegation EXACTLY…
    assert_eq!(tags.iter().filter(|t| *t == "ws:update").count(), 2);
    // …and the create factory answered «created» through it.
    assert_eq!(outcome, PromoCreateOutcome::Created);
}
