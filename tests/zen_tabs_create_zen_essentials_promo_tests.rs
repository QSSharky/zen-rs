// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `createZenEssentialsPromo(container)` —
// `src/zen/tabs/ZenEssentialsPromo.mjs:50` (Q2985 — size 19): the
// promo creation factory. Citation: ZenEssentialsPromo.mjs:50 — the
// queue row Q2985 (exact line, no range). Pins from probe
// b167_probe.js E1–E10, P-E (Node v24 host-language
// reimplementation; NOT original-code runs). Siblings (name-only):
// `connectedCallback` (Q2983), `remove` (Q2984), `updatePinnedHeight`
// (Q2982 — B166, already DONE).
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

/// The IN-TEST reference — the decision logic as a match with
/// guards over the pure scenario inputs; distinct code path from
/// the unit's early-return encoding (the `is_moving_tab` test
/// template precedent). The reference NEVER touches the seams.
fn ref_outcome(
    container: Option<u64>,
    current: u64,
    section: Option<u64>,
    promo: Option<u64>,
    children: u64,
) -> PromoCreateOutcome {
    let _resolved = container.unwrap_or(current);
    match section {
        None => PromoCreateOutcome::Shown,
        Some(_) if promo.is_some() => PromoCreateOutcome::Shown,
        Some(_) if children != 0 => PromoCreateOutcome::False,
        Some(_) => PromoCreateOutcome::Created,
    }
}

/// Run the port over the scenario, logging every seam hop.
fn run_create(
    container: Option<u64>,
    current: u64,
    section: Option<u64>,
    promo: Option<u64>,
    children: u64,
    log: &Log,
) -> PromoCreateOutcome {
    // clone-per-closure: EVERY move seam gets its OWN Rc clone.
    let (l1, l2, l3, l4, l5, l6, l7, l8, l9) = (
        log.clone(),
        log.clone(),
        log.clone(),
        log.clone(),
        log.clone(),
        log.clone(),
        log.clone(),
        log.clone(),
        log.clone(),
    );
    create_zen_essentials_promo(
        container,
        move || {
            rec(&l1, "ws:getCurrentSpaceContainerId");
            current
        },
        move |c| {
            rec(&l2, &format!("ws:getEssentialsSection({c})"));
            section
        },
        move |s| {
            rec(&l3, &format!("sec:read essentialsPromo({s})"));
            promo
        },
        move |s| {
            rec(&l4, &format!("sec:read childrenLength({s})"));
            children
        },
        move |tag| {
            rec(&l5, &format!("doc:createXULElement({tag})"));
            88
        },
        move |s, e| rec(&l6, &format!("sec:appendChild({s},{e})")),
        move |s, e| rec(&l7, &format!("sec:set essentialsPromo({s},{e})")),
        move |s| {
            rec(&l8, &format!("sec:offsetHeight read({s})"));
            100
        },
        move || rec(&l9, "ws:updateTabsContainers"),
    )
}

#[test]
fn unit_default_container_read() {
    // E1: the container DEFAULT — `None` (undefined) → the current
    // space read FIRES and its answer (77) feeds the section fetch;
    // the created path completes with «created».
    let log = new_log();
    let r = run_create(None, 77, Some(55), None, 0, &log);
    assert_eq!(r, PromoCreateOutcome::Created);
    let tags = log.borrow().clone();
    assert_eq!(tags[0], "ws:getCurrentSpaceContainerId");
    assert_eq!(tags[1], "ws:getEssentialsSection(77)");
}

#[test]
fn unit_present_container_skips_default_read() {
    // E2: the container PRESENT (Some(5)) → NO default read fires;
    // the section fetch receives the given container VERBATIM.
    let log = new_log();
    let r = run_create(Some(5), 77, Some(55), None, 0, &log);
    assert_eq!(r, PromoCreateOutcome::Created);
    let tags = log.borrow().clone();
    assert!(!tags.contains(&"ws:getCurrentSpaceContainerId".to_string()));
    assert_eq!(tags[0], "ws:getEssentialsSection(5)");
}

#[test]
fn unit_absent_section_shown() {
    // E3: the section ABSENT (None) → «shown»; the promo read
    // NEVER runs (the `||` SHORT-CIRCUIT), no children read, no
    // create, no update.
    let log = new_log();
    let r = run_create(Some(5), 77, None, None, 0, &log);
    assert_eq!(r, PromoCreateOutcome::Shown);
    assert_eq!(
        log.borrow().clone(),
        vec!["ws:getEssentialsSection(5)".to_string()]
    );
}

#[test]
fn unit_promo_exists_shown() {
    // E4: the promo EXISTS (Some) → «shown»; NO children read, NO
    // create (the second guard of the `||` chain).
    let log = new_log();
    let r = run_create(Some(5), 77, Some(55), Some(99), 0, &log);
    assert_eq!(r, PromoCreateOutcome::Shown);
    let tags = log.borrow().clone();
    assert_eq!(
        tags,
        vec![
            "ws:getEssentialsSection(5)".to_string(),
            "sec:read essentialsPromo(55)".to_string(),
        ]
    );
}

#[test]
fn unit_not_empty_returns_false() {
    // E5 — THE MIXED-RETURN PIN: the section NOT EMPTY (children
    // length > 0) → the JS `false` value — the enum's False
    // variant, NOT «shown» and NOT «created» (the third guard).
    let log = new_log();
    let r = run_create(Some(5), 77, Some(55), None, 2, &log);
    assert_eq!(r, PromoCreateOutcome::False);
    assert_ne!(r, PromoCreateOutcome::Shown);
    assert_ne!(r, PromoCreateOutcome::Created);
    let tags = log.borrow().clone();
    assert_eq!(
        tags,
        vec![
            "ws:getEssentialsSection(5)".to_string(),
            "sec:read essentialsPromo(55)".to_string(),
            "sec:read childrenLength(55)".to_string(),
        ]
    );
}

#[test]
fn unit_tag_name_literal() {
    // E6+E7 — THE TAG_NAME PIN: `createXULElement` receives
    // EXACTLY «zen-essentials-promo» (the module const :5 —
    // port-owned VERBATIM literal; the Q1140 literal family).
    let log = new_log();
    run_create(Some(5), 77, Some(55), None, 0, &log);
    assert!(log
        .borrow()
        .contains(&"doc:createXULElement(zen-essentials-promo)".to_string()));
}

#[test]
fn unit_created_path_order_and_reflow() {
    // E8+E9: the created path order — section → promo read →
    // children read → create → append → set promo → the `void
    // offsetHeight` FORCED-REFLOW bare read (the value DISCARDED —
    // the B162 precedent; EXACTLY ONCE) → the composed update.
    let log = new_log();
    run_create(Some(5), 77, Some(55), None, 0, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "ws:getEssentialsSection(5)".to_string(),
            "sec:read essentialsPromo(55)".to_string(),
            "sec:read childrenLength(55)".to_string(),
            "doc:createXULElement(zen-essentials-promo)".to_string(),
            "sec:appendChild(55,88)".to_string(),
            "sec:set essentialsPromo(55,88)".to_string(),
            "sec:offsetHeight read(55)".to_string(),
            "ws:updateTabsContainers".to_string(),
        ]
    );
    let reflows = log
        .borrow()
        .iter()
        .filter(|t| t.starts_with("sec:offsetHeight"))
        .count();
    assert_eq!(reflows, 1, "the reflow read fires EXACTLY once");
}

#[test]
fn unit_guard_paths_never_update() {
    // E10 — FAMILY COMPOSE PIN: `updateTabsContainers` fires ZERO
    // times on EVERY guard path (absent section / existing promo /
    // not-empty section) — only the created path updates.
    for scenario in [
        (None, None, 0u64),
        (Some(55), Some(99), 0),
        (Some(55), None, 1),
    ] {
        let log = new_log();
        run_create(Some(5), 77, scenario.0, scenario.1, scenario.2, &log);
        assert!(
            !log.borrow().iter().any(|t| *t == "ws:updateTabsContainers"),
            "guard path {scenario:?} must NOT update"
        );
    }
}

#[test]
fn unit_matrix_outcomes() {
    // The MATRIX — 2 containers × 2 sections × 2 promos × 2
    // children = 16 combinations: the port equals the IN-TEST
    // reference on EVERY cell (the default-read side effect is
    // excluded from the comparison — the reference is seam-free).
    let containers: [Option<u64>; 2] = [None, Some(5)];
    let sections: [Option<u64>; 2] = [None, Some(55)];
    let promos: [Option<u64>; 2] = [None, Some(99)];
    let childrens: [u64; 2] = [0, 2];
    let mut combos = 0;
    for &container in &containers {
        for &section in &sections {
            for &promo in &promos {
                for &children in &childrens {
                    let log = new_log();
                    let got = run_create(container, 77, section, promo, children, &log);
                    assert_eq!(
                        got,
                        ref_outcome(container, 77, section, promo, children),
                        "c={container:?} s={section:?} p={promo:?} ch={children}"
                    );
                    combos += 1;
                }
            }
        }
    }
    assert_eq!(combos, 16);
}

#[test]
fn unit_purity_x1000() {
    // P-E: 1000 interleaved runs (created / shown scenarios) —
    // the results never deviate and the log grows by EXACTLY the
    // expected entries per scenario (8 / 1; the port holds no
    // state).
    for i in 0..1000 {
        let log_a = new_log();
        let a = run_create(Some(5), 77, Some(55), None, 0, &log_a);
        assert_eq!(a, PromoCreateOutcome::Created);
        assert_eq!(log_a.borrow().len(), 8);
        let log_b = new_log();
        let b = run_create(Some(5), 77, None, None, 0, &log_b);
        assert_eq!(b, PromoCreateOutcome::Shown);
        assert_eq!(log_b.borrow().len(), 1);
        let _ = i;
    }
}

#[test]
fn unit_security_inert_payloads() {
    // Inert payloads labeled: `<script>alert(1)</script>`,
    // `javascript:alert(1)`, `; rm -rf /` — represented as handles
    // on EVERY side (container answer, section, promo, children):
    // the port never inspects them; all forward verbatim and the
    // TAG_NAME literal stays the port-owned VERBATIM string.
    let payloads: [u64; 3] = [0xDEADBEEF, 0x534352495054, 0x726D2072662F];
    for p in &payloads {
        let log = new_log();
        let r = run_create(Some(*p), *p, Some(*p), None, 0, &log);
        assert_eq!(r, PromoCreateOutcome::Created);
        assert!(log
            .borrow()
            .contains(&"doc:createXULElement(zen-essentials-promo)".to_string()));
    }
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The trio siblings `connectedCallback` (ZenEssentialsPromo.mjs:22
    // — Q2983 in its own binary) and `remove` (ZenEssentialsPromo.mjs:32
    // — Q2984 in its own binary) plus `updatePinnedHeight` (Q2982 —
    // B166, DONE): the units share NO state — an adversarial
    // interleaving never cross-wires.
    let log = new_log();
    let (a, b) = (log.clone(), log.clone());
    let outcome = create_zen_essentials_promo(
        None,
        move || {
            rec(&a, "ws:getCurrentSpaceContainerId");
            77
        },
        |_| Some(55),
        |_| None,
        |_| 0,
        |_| 88,
        |_, _| {},
        |_, _| {},
        |_| 100,
        move || rec(&b, "ws:updateTabsContainers"),
    );
    assert_eq!(outcome, PromoCreateOutcome::Created);
    // the remove sibling fired its own composed update…
    let c = log.clone();
    remove(
        41,
        |_| None,
        move |_| {},
        move |_| {},
        move || rec(&c, "ws:removeUpdate"),
    );
    assert_eq!(
        log.borrow()
            .iter()
            .filter(|t| *t == "ws:removeUpdate")
            .count(),
        1
    );
    // …the callback guard port stayed independent…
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
    // …and the create default-read fired EXACTLY once (the None
    // container path only).
    assert_eq!(
        log.borrow()
            .iter()
            .filter(|t| *t == "ws:getCurrentSpaceContainerId")
            .count(),
        1
    );
    assert_eq!(
        log.borrow()
            .iter()
            .filter(|t| *t == "ws:updateTabsContainers")
            .count(),
        1
    );
    assert!(log.borrow().contains(&"el:delay".to_string()));
}
