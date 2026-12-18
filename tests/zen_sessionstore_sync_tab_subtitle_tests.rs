// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#syncTabSubtitle(aWindow,
// aOriginalItem, aTargetItem)` —
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:595` (Q2115 —
// size 9): the getAttribute/querySelector legs + the element
// TRUTHINESS guard + the `|| "zen-default-pinned"` fallback —
// 2/3 legs. Citation: ZenWindowSync.sys.mjs:595 — the queue row
// Q2115 (own line, exact, no range). Pins from probe
// b236_probe.js P2 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::sessionstore::sync_tab_subtitle;
use std::cell::RefCell;

fn run_sts(
    order: &RefCell<Vec<String>>,
    win: u64,
    orig: u64,
    target: u64,
    sub_label: Option<String>,
    target_label: Option<u64>,
) {
    sync_tab_subtitle(
        win,
        orig,
        target,
        |handle, attr| {
            order
                .borrow_mut()
                .push(format!("getAttribute:{handle}:{attr}"));
            sub_label.clone()
        },
        |handle, selector| {
            order
                .borrow_mut()
                .push(format!("querySelector:{handle}:{selector}"));
            target_label
        },
        |window, label, key, value| {
            order
                .borrow_mut()
                .push(format!("setArgs:{window}:{label}:{value}:{key}"));
        },
    );
}

fn reference_sts(
    order: &RefCell<Vec<String>>,
    win: u64,
    orig: u64,
    target: u64,
    sub_label: Option<String>,
    target_label: Option<u64>,
) {
    // Independent test reference for the original body
    // (ZenWindowSync.sys.mjs:595-603): the two read legs + the
    // guard + the TRUTHINESS fallback.
    order
        .borrow_mut()
        .push(format!("getAttribute:{orig}:zen-show-sublabel"));
    order
        .borrow_mut()
        .push(format!("querySelector:{target}:.zen-tab-sublabel"));
    if target_label.is_some() {
        let value = match &sub_label {
            Some(label) if !label.is_empty() => label.clone(),
            _ => "zen-default-pinned".to_string(),
        };
        order
            .borrow_mut()
            .push(format!("setArgs:{win}:{target}:{value}:tabSubtitle"));
    }
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (all arms).
    let port = RefCell::new(Vec::new());
    let reference = RefCell::new(Vec::new());
    run_sts(&port, 1, 11, 22, Some("sub".to_string()), Some(22));
    reference_sts(&reference, 1, 11, 22, Some("sub".to_string()), Some(22));
    assert_eq!(*port.borrow(), *reference.borrow());
    run_sts(&port, 1, 11, 22, None, Some(22));
    reference_sts(&reference, 1, 11, 22, None, Some(22));
    assert_eq!(*port.borrow(), *reference.borrow());
    run_sts(&port, 1, 11, 22, Some("s".to_string()), None);
    reference_sts(&reference, 1, 11, 22, Some("s".to_string()), None);
    assert_eq!(*port.borrow(), *reference.borrow());
}

#[test]
fn full_path_legs() {
    // The FULL arm — 3 legs in the EXACT JS order: getAttribute
    // (ORIGINAL) → querySelector (TARGET) → setArgs (the probe
    // P2 full witness).
    let order = RefCell::new(Vec::new());
    run_sts(&order, 1, 11, 22, Some("sub".to_string()), Some(22));
    assert_eq!(
        *order.borrow(),
        vec![
            "getAttribute:11:zen-show-sublabel".to_string(),
            "querySelector:22:.zen-tab-sublabel".to_string(),
            "setArgs:1:22:sub:tabSubtitle".to_string(),
        ]
    );
}

#[test]
fn verbatim_literals_pin() {
    // The VERBATIM literals ride the port side: «zen-show-
    // sublabel» (attribute), «.zen-tab-sublabel» (selector),
    // «tabSubtitle» (key).
    let order = RefCell::new(Vec::new());
    run_sts(&order, 1, 11, 22, Some("s".to_string()), Some(22));
    let legs = order.borrow();
    assert_eq!(legs[0], "getAttribute:11:zen-show-sublabel");
    assert_eq!(legs[1], "querySelector:22:.zen-tab-sublabel");
    assert!(legs[2].ends_with(":tabSubtitle"));
}

#[test]
fn fallback_null() {
    // The NULL fallback: subLabel None (the JS null) → the
    // VERBATIM «zen-default-pinned» default (the probe P2
    // fallback witness).
    let order = RefCell::new(Vec::new());
    run_sts(&order, 1, 11, 22, None, Some(22));
    assert_eq!(
        order.borrow()[2],
        "setArgs:1:22:zen-default-pinned:tabSubtitle"
    );
}

#[test]
fn fallback_empty_string() {
    // The EMPTY-STRING fallback: JS «» is falsy → the default
    // (the probe P2 empty-fallback witness).
    let order = RefCell::new(Vec::new());
    run_sts(&order, 1, 11, 22, Some(String::new()), Some(22));
    assert_eq!(
        order.borrow()[2],
        "setArgs:1:22:zen-default-pinned:tabSubtitle"
    );
}

#[test]
fn zero_string_truthy() {
    // The JS truthiness family: «0» is a NON-EMPTY string →
    // TRUTHY → the value flows UNCHANGED (NOT the default).
    let order = RefCell::new(Vec::new());
    run_sts(&order, 1, 11, 22, Some("0".to_string()), Some(22));
    assert_eq!(order.borrow()[2], "setArgs:1:22:0:tabSubtitle");
}

#[test]
fn guard_arm() {
    // The GUARD arm (targetLabel None = the JS null) — 2 legs
    // ONLY: the setArgs leg NEVER runs (the probe P2 guard
    // witness).
    let order = RefCell::new(Vec::new());
    run_sts(&order, 1, 11, 22, Some("sub".to_string()), None);
    assert_eq!(
        *order.borrow(),
        vec![
            "getAttribute:11:zen-show-sublabel".to_string(),
            "querySelector:22:.zen-tab-sublabel".to_string(),
        ]
    );
}

#[test]
fn literal_leg_counts() {
    // The counts: the guard 2; the full 3.
    let guard = RefCell::new(Vec::new());
    run_sts(&guard, 1, 1, 2, None, None);
    assert_eq!(guard.borrow().len(), 2);
    let full = RefCell::new(Vec::new());
    run_sts(&full, 1, 1, 2, Some("s".to_string()), Some(2));
    assert_eq!(full.borrow().len(), 3);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let full = RefCell::new(Vec::new());
        run_sts(&full, i, i + 1, i + 2, Some(format!("s{i}")), Some(i + 2));
        assert_eq!(full.borrow().len(), 3, "iteration {i}");
        assert_eq!(
            full.borrow()[2],
            format!("setArgs:{i}:{}:s{i}:tabSubtitle", i + 2),
            "iteration {i}"
        );
        let guard = RefCell::new(Vec::new());
        run_sts(&guard, i, i + 1, i + 2, None, None);
        assert_eq!(guard.borrow().len(), 2, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles + a 4096-char subtitle flow verbatim.
    let long = "z".repeat(4096);
    let order = RefCell::new(Vec::new());
    run_sts(
        &order,
        u64::MAX,
        u64::MAX,
        u64::MAX,
        Some(long.clone()),
        Some(u64::MAX),
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 3);
    assert!(legs[2].ends_with(&format!(":{long}:tabSubtitle")));
}
