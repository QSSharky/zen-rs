// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#afterLoadInit()` —
// `src/zen/spaces/ZenSpaceManager.mjs:226` (Q2636 — the gate-pair
// half of B221; the sibling `get shouldHaveWorkspaces()` (Q2673,
// :759) is covered by
// zen_spaces_manager_should_have_workspaces_tests.rs). The name is
// UNIQUE on the original side — the name-match confirms the row.
// Citations: ZenSpaceManager.mjs:226 — the queue row Q2636 (own
// line, exact, no range). Pins from probe b221_probe.js P1 (Node
// host-language reimplementation; NOT original-code runs).
// Complexity 13 ≤ 20 — the floor-7 test set (the GOAL §3 rule);
// A1-A8 pins fold into 7 tests.
use rewritten_rust::zen::spaces::after_load_init;
use std::cell::{Cell, RefCell};

// A1: меню delegate ПЕРВЫЙ — до pref-чтения (:227 до :231).
#[test]
fn a1_menus_first_order() {
    let seq = RefCell::new(Vec::<String>::new());
    after_load_init(
        || seq.borrow_mut().push("m".to_string()),
        |n, d| {
            seq.borrow_mut().push(format!("pref{n}:{d}"));
            false
        },
        true,
        false,
        || seq.borrow_mut().push("c".to_string()),
        || seq.borrow_mut().push("n".to_string()),
    );
    assert_eq!(
        *seq.borrow(),
        [
            "m".to_string(),
            "prefzen.workspaces.swipe-actions:false".to_string()
        ]
    );
}

// A2: pref FALSE -> construct/nav НЕ вызваны (гейт, :230-234).
#[test]
fn a2_pref_false_gate_blocks() {
    let c = Cell::new(0u32);
    let n = Cell::new(0u32);
    after_load_init(
        || {},
        |_, _| false,
        true,
        false,
        || c.set(c.get() + 1),
        || n.set(n.get() + 1),
    );
    assert_eq!(c.get(), 0);
    assert_eq!(n.get(), 0);
}

// A3: гейт PASSED -> construct ПЕРЕД nav (:235 до :236).
#[test]
fn a3_gate_passed_construct_before_navigate() {
    let order = RefCell::new(Vec::<&'static str>::new());
    after_load_init(
        || {},
        |_, _| true,
        true,
        false,
        || order.borrow_mut().push("c"),
        || order.borrow_mut().push("n"),
    );
    assert_eq!(*order.borrow(), ["c", "n"]);
}

// A4: workspaceEnabled FALSE -> construct/nav НОЛЬ (даже pref TRUE).
#[test]
fn a4_disabled_blocks() {
    let c = Cell::new(0u32);
    let n = Cell::new(0u32);
    after_load_init(
        || {},
        |_, _| true,
        false,
        false,
        || c.set(c.get() + 1),
        || n.set(n.get() + 1),
    );
    assert_eq!(c.get(), 0);
    assert_eq!(n.get(), 0);
}

// A5: isPrivateWindow TRUE -> construct/nav НОЛЬ.
#[test]
fn a5_private_blocks() {
    let c = Cell::new(0u32);
    let n = Cell::new(0u32);
    after_load_init(
        || {},
        |_, _| true,
        true,
        true,
        || c.set(c.get() + 1),
        || n.set(n.get() + 1),
    );
    assert_eq!(c.get(), 0);
    assert_eq!(n.get(), 0);
}

// A6: pref-шейв получает VERBATIM имя + default false (:231).
#[test]
fn a6_pref_name_default_verbatim() {
    let name = RefCell::new(String::new());
    let default = Cell::new(true);
    after_load_init(
        || {},
        |n, d| {
            name.replace(n.to_string());
            default.set(d);
            true
        },
        true,
        false,
        || {},
        || {},
    );
    assert_eq!(*name.borrow(), "zen.workspaces.swipe-actions");
    assert!(!default.get());
}

// A7: PURE — два прогона идентичны + меню вызывается ВСЕГДА
// (A7+A8 пины).
#[test]
fn a7_pure_and_menus_unconditional() {
    let p1 = RefCell::new(Vec::<String>::new());
    let p2 = RefCell::new(Vec::<String>::new());
    let run = |sink: &RefCell<Vec<String>>, pref: bool| {
        after_load_init(
            || sink.borrow_mut().push("m".to_string()),
            |_, _| pref,
            true,
            false,
            || sink.borrow_mut().push("c".to_string()),
            || sink.borrow_mut().push("n".to_string()),
        );
    };
    run(&p1, true);
    run(&p2, true);
    assert_eq!(*p1.borrow(), *p2.borrow());
    // меню вызывается и при FALSE-гейте (A8):
    let menus = Cell::new(0u32);
    after_load_init(
        || menus.set(menus.get() + 1),
        |_, _| false,
        false,
        true,
        || {},
        || {},
    );
    assert_eq!(menus.get(), 1);
}
