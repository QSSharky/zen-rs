// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#setupAppCommandHandlers()` —
// `src/zen/spaces/ZenSpaceManager.mjs:629` (Q2665 — the setup-pair
// half of B219; the sibling `#initializeWorkspaceTabContextMenus`
// (Q2772, :3348) is covered by
// zen_spaces_manager_initialize_workspace_tab_context_menus_tests.rs).
// The name is UNIQUE on the original side — the name-match confirms
// the row. Citations: ZenSpaceManager.mjs:629 — the queue row Q2665
// (own line, exact, no range). Pins from probe b219_probe.js P1
// (Node host-language reimplementation; NOT original-code runs).
// Complexity 14 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::spaces::setup_app_command_handlers;

// S1: ПОРЯДОК — remove ПЕРВЫЙ, own ВТОРОЙ, readd ТРЕТИЙ
// (:631/:634/:641 — комментарий :630).
#[test]
fn s1_order_remove_own_readd() {
    let seq = std::cell::RefCell::new(Vec::<&'static str>::new());
    setup_app_command_handlers(
        |_, _| seq.borrow_mut().push("r"),
        |_, _| seq.borrow_mut().push("o"),
        |_, _| seq.borrow_mut().push("a"),
    );
    assert_eq!(*seq.borrow(), ["r", "o", "a"]);
}

// S2: «AppCommand» VERBATIM во ВСЕХ ТРЁХ вызовах (:631/:635/:641).
#[test]
fn s2_event_name_verbatim_x3() {
    let names = std::cell::RefCell::new(Vec::<String>::new());
    setup_app_command_handlers(
        |n, _| names.borrow_mut().push(n.to_string()),
        |n, _| names.borrow_mut().push(n.to_string()),
        |n, _| names.borrow_mut().push(n.to_string()),
    );
    assert_eq!(*names.borrow(), ["AppCommand"; 3]);
}

// S3: capture === true VERBATIM во ВСЕХ ТРЁХ (:631/:637/:641).
#[test]
fn s3_capture_true_x3() {
    let caps = std::cell::RefCell::new(Vec::<bool>::new());
    setup_app_command_handlers(
        |_, c| caps.borrow_mut().push(c),
        |_, c| caps.borrow_mut().push(c),
        |_, c| caps.borrow_mut().push(c),
    );
    assert_eq!(*caps.borrow(), [true, true, true]);
}

// S4: РОВНО ОДИН remove + РОВНО ДВА add (:631/:634/:641).
#[test]
fn s4_one_remove_two_adds() {
    let r = std::cell::Cell::new(0u32);
    let a = std::cell::Cell::new(0u32);
    setup_app_command_handlers(
        |_, _| r.set(r.get() + 1),
        |_, _| a.set(a.get() + 1),
        |_, _| a.set(a.get() + 1),
    );
    assert_eq!(r.get(), 1);
    assert_eq!(a.get(), 2);
}

// S5: own handler ДО readd original (:633-634 — «Add our handler first»).
#[test]
fn s5_own_before_readd() {
    let order = std::cell::RefCell::new(Vec::<&'static str>::new());
    setup_app_command_handlers(
        |_, _| order.borrow_mut().push("r"),
        |_, _| order.borrow_mut().push("o"),
        |_, _| order.borrow_mut().push("a"),
    );
    let o = order.borrow();
    assert_eq!(o[1], "o");
}

// S6: PURE — два прогона идентичны.
#[test]
fn s6_pure_two_runs() {
    let p1 = std::cell::RefCell::new(Vec::<&'static str>::new());
    let p2 = std::cell::RefCell::new(Vec::<&'static str>::new());
    setup_app_command_handlers(
        |_, _| p1.borrow_mut().push("r"),
        |_, _| p1.borrow_mut().push("o"),
        |_, _| p1.borrow_mut().push("a"),
    );
    setup_app_command_handlers(
        |_, _| p2.borrow_mut().push("r"),
        |_, _| p2.borrow_mut().push("o"),
        |_, _| p2.borrow_mut().push("a"),
    );
    assert_eq!(*p1.borrow(), *p2.borrow());
}

// S7: БЕЗУСЛОВНО — все ТРИ операции ВСЕГДА (нет guard-путей).
#[test]
fn s7_unconditional_three_ops() {
    let total = std::cell::Cell::new(0u32);
    setup_app_command_handlers(
        |_, _| total.set(total.get() + 1),
        |_, _| total.set(total.get() + 1),
        |_, _| total.set(total.get() + 1),
    );
    assert_eq!(total.get(), 3);
}
