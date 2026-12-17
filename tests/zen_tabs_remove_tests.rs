// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `remove()` —
// `src/zen/tabs/ZenEssentialsPromo.mjs:32` (Q2984 — size 8): the
// element removal with the parent guard and the FAMILY COMPOSE
// tail (the composed `updatePinnedHeight` delegation — Q2982,
// B166, already DONE). Citation: ZenEssentialsPromo.mjs:32 — the
// queue row Q2984 (exact line, no range). Pins from probe
// b167_probe.js R1–R4, P-R (Node v24 host-language
// reimplementation; NOT original-code runs). Siblings (name-only):
// `connected_callback` (Q2983), `create_zen_essentials_promo`
// (Q2985), `update_pinned_height` (Q2982).
use rewritten_rust::zen::tabs::essentials_promo::{
    connected_callback, create_zen_essentials_promo, remove, update_pinned_height,
    PromoCreateOutcome,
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

/// The IN-TEST reference — the removal as an explicit sequence
/// BUILDER over the parent option; distinct code path from the
/// unit (the `is_moving_tab` test template precedent).
fn ref_remove_sequence(element: u64, parent: Option<u64>) -> Vec<String> {
    let mut seq: Vec<String> = Vec::new();
    if let Some(sec) = parent {
        seq.push(format!("sec:delete essentialsPromo({sec})"));
    }
    seq.push(format!("el:super.remove({element})"));
    seq.push("ws:updateTabsContainers".to_string());
    seq
}

/// Run the port over the scenario, logging every seam hop.
fn run_remove(element: u64, parent: Option<u64>, log: &Log) {
    let (a, b, c, d) = (log.clone(), log.clone(), log.clone(), log.clone());
    remove(
        element,
        move |el| {
            rec(&a, &format!("el:parentElement({el})"));
            parent
        },
        move |sec| rec(&b, &format!("sec:delete essentialsPromo({sec})")),
        move |el| rec(&c, &format!("el:super.remove({el})")),
        move || rec(&d, "ws:updateTabsContainers"),
    );
}

#[test]
fn unit_parent_present_full_sequence() {
    // R1: the parent PRESENT → the FULL sequence in the exact
    // order: delete (on the section) → super.remove → the composed
    // updateTabsContainers.
    let log = new_log();
    run_remove(41, Some(55), &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "el:parentElement(41)".to_string(),
            "sec:delete essentialsPromo(55)".to_string(),
            "el:super.remove(41)".to_string(),
            "ws:updateTabsContainers".to_string(),
        ]
    );
}

#[test]
fn unit_parent_absent_skips_delete_only() {
    // R2: the parent ABSENT (None — null) → NO delete hop; the
    // super.remove + update tail STILL runs unconditionally (the
    // guard skips ONLY the delete).
    let log = new_log();
    run_remove(41, None, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "el:parentElement(41)".to_string(),
            "el:super.remove(41)".to_string(),
            "ws:updateTabsContainers".to_string(),
        ]
    );
}

#[test]
fn unit_delete_target_is_parent_handle() {
    // R3: the delete lives on the SECTION (the PARENT handle 55) —
    // the element handle 41 never reaches the delete seam
    // (structural pin via the logged argument).
    let log = new_log();
    run_remove(41, Some(55), &log);
    let tags = log.borrow().clone();
    assert!(tags.contains(&"sec:delete essentialsPromo(55)".to_string()));
    assert!(!tags.iter().any(|t| t.contains("essentialsPromo(41)")));
}

#[test]
fn unit_family_compose_update_exactly_once() {
    // R4 — FAMILY COMPOSE: the composed `updatePinnedHeight()` tail
    // (the Q2982 delegation port, called DIRECTLY by the unit)
    // fires `updateTabsContainers` EXACTLY ONCE per removal — the
    // composition adds no extra hop.
    let log = new_log();
    run_remove(41, Some(55), &log);
    let updates = log
        .borrow()
        .iter()
        .filter(|t| *t == "ws:updateTabsContainers")
        .count();
    assert_eq!(updates, 1);
    // the zero-arg delegation itself: the seam receives NOTHING.
    let bare = new_log();
    let b2 = bare.clone();
    update_pinned_height(move || rec(&b2, "ws:updateTabsContainers"));
    assert_eq!(bare.borrow().len(), 1);
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — 2 element handles × 2 parent options = 4
    // combinations: the port's log equals the IN-TEST reference
    // sequence on EVERY cell (the reference omits the
    // parentElement read — the guard-seam hop itself).
    let elements: [u64; 2] = [0, u64::MAX];
    let parents: [Option<u64>; 2] = [Some(55), None];
    let mut combos = 0;
    for el in &elements {
        for &parent in &parents {
            let log = new_log();
            run_remove(*el, parent, &log);
            let got: Vec<String> = log
                .borrow()
                .iter()
                .filter(|t| !t.starts_with("el:parentElement"))
                .cloned()
                .collect();
            assert_eq!(
                got,
                ref_remove_sequence(*el, parent),
                "el={el} parent={parent:?}"
            );
            combos += 1;
        }
    }
    assert_eq!(combos, 4);
}

#[test]
fn unit_purity_x1000() {
    // P-R: 1000 interleaved runs (parent present / absent) — the
    // log lengths never deviate (3 / 2 entries; the port holds no
    // state).
    for i in 0..1000 {
        let log_a = new_log();
        run_remove(41, Some(55), &log_a);
        assert_eq!(log_a.borrow().len(), 4);
        let log_b = new_log();
        run_remove(41, None, &log_b);
        assert_eq!(log_b.borrow().len(), 3);
        let _ = i;
    }
}

#[test]
fn unit_security_inert_payloads() {
    // Inert payloads labeled: `<script>alert(1)</script>`,
    // `javascript:alert(1)`, `; rm -rf /` — represented as handles
    // on BOTH sides (element AND parent): the port never inspects
    // them; both forward verbatim to their seams.
    let payloads: [u64; 3] = [0xDEADBEEF, 0x534352495054, 0x726D2072662F];
    for p in &payloads {
        let log = new_log();
        run_remove(*p, Some(*p), &log);
        let tags = log.borrow().clone();
        assert!(tags.contains(&format!("el:parentElement({p})")));
        assert!(tags.contains(&format!("sec:delete essentialsPromo({p})")));
        assert!(tags.contains(&format!("el:super.remove({p})")));
    }
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The trio siblings `connectedCallback` (ZenEssentialsPromo.mjs:22
    // — Q2983 in its own binary) and `createZenEssentialsPromo`
    // (ZenEssentialsPromo.mjs:50 — Q2985 in its own binary) plus
    // `updatePinnedHeight` (Q2982 — B166, DONE): the units share
    // NO state — an adversarial interleaving never cross-wires.
    let log = new_log();
    let seq: Vec<String> = (0..10)
        .map(|i| {
            let (a, b, c, d) = (log.clone(), log.clone(), log.clone(), log.clone());
            remove(
                i,
                move |el| {
                    rec(&a, &format!("el:parent({el})"));
                    if i % 2 == 0 {
                        Some(55)
                    } else {
                        None
                    }
                },
                move |sec| rec(&b, &format!("sec:delete({sec})")),
                move |el| rec(&c, &format!("el:super({el})")),
                move || rec(&d, "ws:update"),
            );
            format!("iter:{i}")
        })
        .collect();
    assert_eq!(seq.iter().filter(|s| s.starts_with("iter:")).count(), 10);
    let tags = log.borrow().clone();
    // the delete fired on the EVEN iterations only (5)…
    assert_eq!(
        tags.iter().filter(|t| t.starts_with("sec:delete")).count(),
        5
    );
    // …the composed update fired on EVERY iteration (10)…
    assert_eq!(tags.iter().filter(|t| *t == "ws:update").count(), 10);
    // …and the create factory stayed independent of it all.
    let outcome = create_zen_essentials_promo(
        None,
        || 77,
        |_| None,
        |_| None,
        |_| 0,
        |_| 88,
        |_, _| {},
        |_, _| {},
        |_| 100,
        || {},
    );
    assert_eq!(outcome, PromoCreateOutcome::Shown);
    // …the callback guard port likewise.
    let l2 = log.clone();
    connected_callback(
        41,
        true,
        move |_| {
            rec(&l2, "el:delay");
            true
        },
        |_| 66,
        |_, _| {},
        |_, _| {},
    );
    assert!(log.borrow().contains(&"el:delay".to_string()));
}
