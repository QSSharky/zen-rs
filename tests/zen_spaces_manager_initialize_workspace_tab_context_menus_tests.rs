// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#initializeWorkspaceTabContextMenus()`
// — `src/zen/spaces/ZenSpaceManager.mjs:3348` (Q2772 — the
// setup-pair half of B219; the sibling `#setupAppCommandHandlers`
// (Q2665, :629) is covered by
// zen_spaces_manager_setup_app_command_handlers_tests.rs). The name
// is UNIQUE on the original side — the name-match confirms the row.
// Citations: ZenSpaceManager.mjs:3348 — the queue row Q2772 (own
// line, exact, no range). Pins from probe b219_probe.js P2 (Node
// host-language reimplementation; NOT original-code runs).
// Complexity 15 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::spaces::initialize_workspace_tab_context_menus;

// M1: guard FALSE -> ноль lookup'ов, ноль setAttribute (:3349).
#[test]
fn m1_guard_false_zero_calls() {
    let lookups = std::cell::Cell::new(0u32);
    let sets = std::cell::Cell::new(0u32);
    initialize_workspace_tab_context_menus(
        false,
        |_cmd| {
            lookups.set(lookups.get() + 1);
            Some(1)
        },
        |_e, _a, _v| sets.set(sets.get() + 1),
    );
    assert_eq!(lookups.get(), 0);
    assert_eq!(sets.get(), 0);
}

// M2: guard TRUE -> ВСЕ ТРИ id VERBATIM в порядке списка
// (:3350-3356).
#[test]
fn m2_command_list_verbatim_in_order() {
    let ids = std::cell::RefCell::new(Vec::<String>::new());
    initialize_workspace_tab_context_menus(
        true,
        |cmd| {
            ids.borrow_mut().push(cmd.to_string());
            None
        },
        |_e, _a, _v| {},
    );
    assert_eq!(
        *ids.borrow(),
        [
            "cmd_zenOpenFolderCreation",
            "cmd_zenOpenWorkspaceCreation",
            "zen-context-menu-new-folder-toolbar"
        ]
    );
}

// M3: element NULL -> skip setAttribute; цикл ПРОДОЛЖАЕТСЯ
// (:3357 guard).
#[test]
fn m3_null_element_skipped_loop_continues() {
    let seen = std::cell::RefCell::new(Vec::<u64>::new());
    initialize_workspace_tab_context_menus(
        true,
        |cmd| {
            if cmd == "cmd_zenOpenWorkspaceCreation" {
                None
            } else {
                Some(1)
            }
        },
        |e, _a, _v| seen.borrow_mut().push(e),
    );
    assert_eq!(*seen.borrow(), [1u64, 1]);
}

// M4: setAttribute("disabled", true) VERBATIM (:3358) — в КАЖДОМ вызове.
#[test]
fn m4_set_attribute_verbatim_x3() {
    let attrs = std::cell::RefCell::new(Vec::<String>::new());
    initialize_workspace_tab_context_menus(
        true,
        |_cmd| Some(5),
        |e, a, v| attrs.borrow_mut().push(format!("{e}:{a}:{v}")),
    );
    assert_eq!(
        *attrs.borrow(),
        ["5:disabled:true", "5:disabled:true", "5:disabled:true"]
    );
}

// M5: РОВНО ОДИН setAttribute на найденный элемент (три команды —
// все найдены -> три вызова, без дублей на команду).
#[test]
fn m5_one_set_per_found() {
    let sets = std::cell::Cell::new(0u32);
    initialize_workspace_tab_context_menus(
        true,
        |_cmd| Some(1),
        |_e, _a, _v| sets.set(sets.get() + 1),
    );
    assert_eq!(sets.get(), 3);
}

// M6: PURE — два прогона идентичны.
#[test]
fn m6_pure_two_runs() {
    let p1 = std::cell::RefCell::new(Vec::<String>::new());
    let p2 = std::cell::RefCell::new(Vec::<String>::new());
    let run = |sink: &std::cell::RefCell<Vec<String>>| {
        initialize_workspace_tab_context_menus(
            true,
            |cmd| {
                sink.borrow_mut().push(format!("g:{cmd}"));
                Some(1)
            },
            |e, a, v| sink.borrow_mut().push(format!("s:{e}:{a}:{v}")),
        );
    };
    run(&p1);
    run(&p2);
    assert_eq!(*p1.borrow(), *p2.borrow());
}

// M7: список ПОЛОН — три команды, точные строки (:3351-3353).
#[test]
fn m7_list_complete_exact_strings() {
    let all = std::cell::RefCell::new(Vec::<String>::new());
    initialize_workspace_tab_context_menus(
        true,
        |cmd| {
            all.borrow_mut().push(cmd.to_string());
            None
        },
        |_e, _a, _v| {},
    );
    let cmds = all.borrow();
    assert_eq!(cmds.len(), 3);
    assert!(cmds
        .iter()
        .all(|c| c.starts_with("cmd_") || c.starts_with("zen-")));
}
