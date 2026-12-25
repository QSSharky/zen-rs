// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `contextChangeContainerTab()` —
// `src/zen/spaces/ZenSpaceManager.mjs:3253` (Q2766 — the tab-ops-
// pair half of B220; the sibling `#deleteAllUnpinnedTabsInWorkspace`
// (Q2713, :1750) is covered by
// zen_spaces_manager_delete_all_unpinned_tabs_in_workspace_tests.rs).
// The name is UNIQUE on the original side — the name-match confirms
// the row. Citations: ZenSpaceManager.mjs:3253 — the queue row
// Q2766 (own line, exact, no range). Pins from probe b220_probe.js
// P2 (Node host-language reimplementation; NOT original-code runs).
// Complexity 13 ≤ 20 — the floor-7 test set (the GOAL §3 rule);
// C1-C9 pins fold into 8 tests.
use rewritten_rust::zen::spaces::{context_change_container_tab, Workspace};
use std::cell::{Cell, RefCell};

fn ws(uuid: &str, ctid: usize) -> Workspace {
    Workspace {
        uuid: uuid.to_string(),
        container_tab_id: ctid,
    }
}

// C1: flag ПЕРВЫЙ — порядок flag -> attr -> parse -> assign -> save
// (:3254 до :3263/:3264).
#[test]
fn c1_flag_first_order() {
    let seq = RefCell::new(Vec::<&'static str>::new());
    let mut workspaces = vec![ws("a", 1)];
    context_change_container_tab(
        "a",
        &mut workspaces,
        |_| {
            seq.borrow_mut().push("attr");
            Some("2".to_string())
        },
        |v| {
            seq.borrow_mut().push("parse");
            v.map(|s| s.parse::<i64>().unwrap_or(0))
        },
        || seq.borrow_mut().push("flag"),
        |_, _| seq.borrow_mut().push("assign"),
        |_| seq.borrow_mut().push("save"),
    );
    assert_eq!(*seq.borrow(), ["flag", "attr", "parse", "assign", "save"]);
}

// C2: flag UNCONDITIONAL — workspace НЕ найден, flag всё равно
// вызван; assign/save НОЛЬ (:3254 + TOTAL-нога).
#[test]
fn c2_flag_unconditional_when_not_found() {
    let flags = Cell::new(0u32);
    let assigns = Cell::new(0u32);
    let saves = Cell::new(0u32);
    let mut workspaces = vec![ws("a", 1)];
    context_change_container_tab(
        "zzz",
        &mut workspaces,
        |_| None,
        |_| None,
        || flags.set(flags.get() + 1),
        |_, _| assigns.set(assigns.get() + 1),
        |_| saves.set(saves.get() + 1),
    );
    assert_eq!(flags.get(), 1);
    assert_eq!(assigns.get(), 0);
    assert_eq!(saves.get(), 0);
}

// C3: find strict uuid — найден -> assign получает (workspace,
// распарсенное значение); save получает workspace (:3258/:3263/
// :3264 — C3+C3b+C7 пины).
#[test]
fn c3_find_strict_assign_and_save() {
    let assign_val = Cell::new(None);
    let saved = RefCell::new(String::new());
    let mut workspaces = vec![ws("a", 1), ws("b", 2)];
    context_change_container_tab(
        "b",
        &mut workspaces,
        |_| Some("42".to_string()),
        |v| v.and_then(|s| s.parse::<i64>().ok()),
        || {},
        |workspace, val| {
            assign_val.set(val);
            workspace.container_tab_id = val.unwrap_or(0) as usize;
        },
        |workspace| {
            saved.replace(workspace.uuid.clone());
        },
    );
    assert_eq!(assign_val.get(), Some(42));
    assert_eq!(*saved.borrow(), "b");
}

// C4: НЕ найден -> чтение атрибута ВСЁ РАВНО происходит (JS-порядок:
// parseInt :3260-3262 ДО throw :3263).
#[test]
fn c4_attribute_read_runs_before_throw_leg() {
    let attr_reads = Cell::new(0u32);
    let mut workspaces = vec![ws("a", 1)];
    context_change_container_tab(
        "zzz",
        &mut workspaces,
        |_| {
            attr_reads.set(attr_reads.get() + 1);
            Some("7".to_string())
        },
        |v| v.map(|s| s.parse::<i64>().unwrap_or(0)),
        || {},
        |_, _| {},
        |_| {},
    );
    assert_eq!(attr_reads.get(), 1);
}

// C5: имя атрибута VERBATIM «data-usercontextid» (:3261).
#[test]
fn c5_attribute_name_verbatim() {
    let name = RefCell::new(String::new());
    let mut workspaces = vec![ws("a", 1)];
    context_change_container_tab(
        "a",
        &mut workspaces,
        |n| {
            name.replace(n.to_string());
            Some("1".to_string())
        },
        |v| v.map(|s| s.parse::<i64>().unwrap_or(0)),
        || {},
        |_, _| {},
        |_| {},
    );
    assert_eq!(*name.borrow(), "data-usercontextid");
}

// C6: parse-шейв получает raw; null-passthrough (атрибут отсутствует
// -> None в parse, :3261 getAttribute null).
#[test]
fn c6_null_attribute_passthrough_to_parse() {
    let parse_got = Cell::new(false);
    let mut workspaces = vec![ws("a", 1)];
    context_change_container_tab(
        "a",
        &mut workspaces,
        |_| None,
        |v| {
            if v.is_none() {
                parse_got.set(true);
            }
            None
        },
        || {},
        |_, _| {},
        |_| {},
    );
    assert!(parse_got.get());
}

// C7: PURE — два прогона идентичны.
#[test]
fn c7_pure_two_runs() {
    let p1 = RefCell::new(Vec::<String>::new());
    let p2 = RefCell::new(Vec::<String>::new());
    let run = |sink: &RefCell<Vec<String>>| {
        let mut workspaces = vec![ws("a", 1)];
        context_change_container_tab(
            "a",
            &mut workspaces,
            |_| Some("3".to_string()),
            |v| v.map(|s| s.parse::<i64>().unwrap_or(0)),
            || sink.borrow_mut().push("f".to_string()),
            |_, v| sink.borrow_mut().push(format!("a{:?}", v)),
            |_| sink.borrow_mut().push("s".to_string()),
        );
    };
    run(&p1);
    run(&p2);
    assert_eq!(*p1.borrow(), *p2.borrow());
}

// C8: пустой список — not-found путь (flag + attr, ноль assign/save).
#[test]
fn c8_empty_list_not_found_path() {
    let flags = Cell::new(0u32);
    let attrs = Cell::new(0u32);
    let assigns = Cell::new(0u32);
    let mut workspaces: Vec<Workspace> = Vec::new();
    context_change_container_tab(
        "a",
        &mut workspaces,
        |_| {
            attrs.set(attrs.get() + 1);
            Some("1".to_string())
        },
        |v| v.map(|s| s.parse::<i64>().unwrap_or(0)),
        || flags.set(flags.get() + 1),
        |_, _| assigns.set(assigns.get() + 1),
        |_| {},
    );
    assert_eq!(flags.get(), 1);
    assert_eq!(attrs.get(), 1);
    assert_eq!(assigns.get(), 0);
}
