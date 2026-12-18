// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async receiveBoost(parentWindow, shared,
// author = null)` — `src/zen/boosts/ZenBoostsManager.sys.mjs:836` (Q0564 —
// size 16): the guard on the OPTIONAL-CHAIN value `shared?.domain` (the
// Q0563 DONE is_valid_shared_domain host-wired); the chrome URL literal
// VERBATIM port-side; the ARGS OBJECT out-param mutation — the dialog seam
// returns the FINAL `added` state (the B251 written-state convention); the
// URL template `https://${shared.domain}/` port-side; the SAME written
// state returned. Pins from probe b253_probe.js R1–R8 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::receive_boost;
use std::cell::RefCell;

const XHTML_URL: &str = "chrome://browser/content/zen-components/windows/zen-boost-receive.xhtml";

#[test]
fn unit_guard_false_silent_false() {
    // R2: the invalid domain → the guard → silent false (the dialog NEVER
    // runs, no tab).
    let order = RefCell::new(Vec::<&str>::new());
    let got = receive_boost(
        Some("bad.com"),
        1,
        2,
        Some("author"),
        |_| false,
        |_, _, _, _| {
            order.borrow_mut().push("dialog");
            true
        },
        |_| order.borrow_mut().push("tab"),
    );
    assert!(!got);
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_shared_null_chain_guard() {
    // R6: the null shared — the `?.` chain yields undefined (None rides);
    // the host guard decides (here: false) → the guard path.
    let order = RefCell::new(Vec::<&str>::new());
    let got = receive_boost(
        None,
        1,
        2,
        None,
        |d| d.is_some(),
        |_, _, _, _| {
            order.borrow_mut().push("dialog");
            true
        },
        |_| order.borrow_mut().push("tab"),
    );
    assert!(!got);
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_dialog_url_verbatim() {
    // R3: the chrome URL literal VERBATIM port-side (the exact bytes).
    let seen = RefCell::new(String::new());
    receive_boost(
        Some("ok.com"),
        1,
        2,
        Some("a"),
        |_| true,
        |_, url, _, _| {
            *seen.borrow_mut() = url.to_string();
            false
        },
        |_| (),
    );
    assert_eq!(
        seen.borrow().as_str(),
        "chrome://browser/content/zen-components/windows/zen-boost-receive.xhtml"
    );
}

#[test]
fn unit_args_members_flow() {
    // R7: the args members ride the seam — the parent window handle, the
    // shared handle and the author (the default-null model: None absent).
    let seen = RefCell::new(String::new());
    receive_boost(
        Some("ok.com"),
        11,
        22,
        None,
        |_| true,
        |pw, _, sh, author| {
            *seen.borrow_mut() = format!("{pw}|{sh}|{author:?}");
            false
        },
        |_| (),
    );
    assert_eq!(seen.borrow().as_str(), "11|22|None");
}

#[test]
fn unit_not_added_false_no_tab() {
    // R1: the dialog resolves WITHOUT the added flag → false, NO tab leg.
    let order = RefCell::new(Vec::<&str>::new());
    let got = receive_boost(
        Some("ok.com"),
        1,
        2,
        None,
        |_| true,
        |_, _, _, _| {
            order.borrow_mut().push("dialog");
            false
        },
        |_| order.borrow_mut().push("tab"),
    );
    assert!(!got);
    assert_eq!(*order.borrow(), vec!["dialog"]);
}

#[test]
fn unit_added_tab_and_true() {
    // R4/R5: the dialog mutates args.added → the tab leg runs with the URL
    // template AND the return is true.
    let order = RefCell::new(Vec::<String>::new());
    let got = receive_boost(
        Some("example.com"),
        1,
        2,
        Some("sharer"),
        |_| true,
        |_, _, _, _| {
            order.borrow_mut().push("dialog".to_string());
            true
        },
        |url| order.borrow_mut().push(format!("tab:{url}")),
    );
    assert!(got);
    assert_eq!(*order.borrow(), vec!["dialog", "tab:https://example.com/"]);
}

#[test]
fn unit_guard_receives_chain_value() {
    // R8: the guard receives the OPTIONAL-CHAIN value — Some("d.com") for
    // the present shared domain (the None case rides R6).
    let seen = RefCell::new(String::new());
    receive_boost(
        Some("d.com"),
        1,
        2,
        None,
        |d| {
            *seen.borrow_mut() = format!("{d:?}");
            true
        },
        |_, _, _, _| false,
        |_| (),
    );
    assert_eq!(seen.borrow().as_str(), "Some(\"d.com\")");
}

#[test]
fn unit_lifecycle_matrix_reference() {
    // R8-matrix: the lifecycle matches the independent reference over the
    // (valid × added) spread — the legs AND the return.
    for valid in [false, true] {
        for added in [false, true] {
            let order = RefCell::new(Vec::<&str>::new());
            let got = receive_boost(
                Some("x.com"),
                1,
                2,
                None,
                |_| valid,
                |_, _, _, _| {
                    order.borrow_mut().push("dialog");
                    added
                },
                |_| order.borrow_mut().push("tab"),
            );
            let expect: Vec<&str> = if !valid {
                vec![]
            } else if added {
                vec!["dialog", "tab"]
            } else {
                vec!["dialog"]
            };
            assert_eq!(*order.borrow(), expect, "valid={valid} added={added}");
            assert_eq!(got, valid && added, "valid={valid} added={added}");
        }
    }
}

#[test]
fn purity_1000_lifecycle_matrix() {
    // Purity x1000: the lifecycle answers match the independent reference
    // over the spread — stable answers, no drift.
    for i in 0..1000 {
        let valid = i % 2 == 0;
        let added = i % 3 == 0;
        let domain = format!("d{i}.com");
        let order = RefCell::new(Vec::<String>::new());
        let got = receive_boost(
            Some(&domain),
            1,
            2,
            None,
            |_| valid,
            |_, _, _, _| {
                order.borrow_mut().push("dialog".to_string());
                added
            },
            |url| order.borrow_mut().push(format!("tab:{url}")),
        );
        assert_eq!(got, valid && added, "case {i}");
        let tabs = order
            .borrow()
            .iter()
            .filter(|e| e.starts_with("tab:"))
            .count();
        assert_eq!(tabs, if valid && added { 1 } else { 0 }, "case {i}");
    }
}
