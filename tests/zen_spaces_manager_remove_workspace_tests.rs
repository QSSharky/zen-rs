// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `removeWorkspace(windowID)` —
// `src/zen/spaces/ZenSpaceManager.mjs:1502` (Q2700 — the
// padding/delete pair half of B224; the sibling
// `#updatePaddingTopOnTabs()` (Q2734, :2133) is covered by
// zen_spaces_manager_update_padding_top_on_tabs_tests.rs).
// Citation: ZenSpaceManager.mjs:1502 — the queue row Q2700 (own
// line, exact, no range). Pins from probe b224_probe.js P2 (Node
// host-language reimplementation; NOT original-code runs). The
// promise RETURN is HOST-SIDE (the change_workspace :2634
// precedent — the port returns (); the sole caller :3310 ignores
// the return value — fire-and-forget quirk RECORDED in the port
// doc). The resolve handle rides `Rc<Cell<u32>>` — the port bound
// `+ 'static` forbids borrowing locals.
// Complexity 20 ≤ 20 — ровно на границе пол-7 (the GOAL §3 rule);
// R1-R9 pins fold into 8 tests.
use rewritten_rust::zen::spaces::{remove_workspace, Workspace};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

type FrameBox = Box<dyn FnOnce()>;

fn ws(uuid: &str) -> Workspace {
    Workspace {
        uuid: uuid.to_string(),
        container_tab_id: 0,
    }
}

fn make_resolve() -> (Rc<Cell<u32>>, impl FnOnce()) {
    let cnt = Rc::new(Cell::new(0u32));
    let c = cnt.clone();
    (cnt, move || c.set(c.get() + 1))
}

// R1: полная последовательность (:1503-1520) — delete, listener,
// propagate (filtered), invalidate; return promise HOST-SIDE.
#[test]
fn r1_full_sequence() {
    let log = RefCell::new(Vec::<String>::new());
    let frame = RefCell::new(None::<FrameBox>);
    let (cnt, resolve) = make_resolve();
    let workspaces = vec![ws("W"), ws("X")];
    let f = &frame;
    remove_workspace(
        "W",
        &workspaces,
        resolve,
        |id| log.borrow_mut().push(format!("delete:{id}")),
        |name, cb, once| {
            log.borrow_mut().push(format!("listener:{name}:{once}"));
            *f.borrow_mut() = Some(cb);
        },
        |data| {
            log.borrow_mut().push(format!(
                "prop:{}",
                data.iter()
                    .map(|w| w.uuid.clone())
                    .collect::<Vec<String>>()
                    .join("|")
            ));
        },
        || log.borrow_mut().push("inv".to_string()),
    );
    assert_eq!(
        log.borrow().join(","),
        "delete:W,listener:ZenWorkspacesUIUpdate:true,prop:X,inv"
    );
    assert_eq!(cnt.get(), 0, "resolve not fired by the port itself");
}

// R2: filter STRICT !== — uuid «W» выкинут, «w» (регистр) НЕ
// выкинут (:1508-1510).
#[test]
fn r2_strict_inequality_filter() {
    let log = RefCell::new(Vec::<String>::new());
    let workspaces = vec![ws("W"), ws("w"), ws("X")];
    remove_workspace(
        "W",
        &workspaces,
        make_resolve().1,
        |_| {},
        |_, _, _| {},
        |data| {
            log.borrow_mut().push(
                data.iter()
                    .map(|w| w.uuid.clone())
                    .collect::<Vec<String>>()
                    .join(","),
            );
        },
        || {},
    );
    assert_eq!(log.borrow().join(""), "w,X", "case-sensitive filter");
}

// R3: listener — имя VERBATIM «ZenWorkspacesUIUpdate» + once:true
// VERBATIM (:1512/:1516).
#[test]
fn r3_listener_args_verbatim() {
    let name = RefCell::new(String::new());
    let once = Cell::new(false);
    let n = &name;
    remove_workspace(
        "W",
        &[],
        make_resolve().1,
        |_| {},
        |nm, _cb, on| {
            *n.borrow_mut() = nm.to_string();
            once.set(on);
        },
        |_| {},
        || {},
    );
    assert_eq!(name.borrow().as_str(), "ZenWorkspacesUIUpdate");
    assert!(once.get(), "once: true VERBATIM");
}

// R4: resolve НЕ вызван при регистрации; по инвокации captured-
// callback'а — РОВНО один раз (:1513-1515).
#[test]
fn r4_resolve_once_via_listener() {
    let frame = RefCell::new(None::<FrameBox>);
    let (cnt, resolve) = make_resolve();
    let f = &frame;
    remove_workspace(
        "W",
        &[],
        resolve,
        |_| {},
        |_, cb, _| *f.borrow_mut() = Some(cb),
        |_| {},
        || {},
    );
    assert_eq!(cnt.get(), 0, "resolve not called at registration");
    let cb = frame.borrow_mut().take();
    if let Some(cb) = cb {
        cb();
    }
    assert_eq!(cnt.get(), 1, "resolve once on listener fire");
}

// R5: ИСХОДНЫЙ слайс getWorkspaces() НЕ мутирован — propagate
// получил ОТФИЛЬТРОВАННУЮ копию (:1506-1510).
#[test]
fn r5_original_slice_not_mutated() {
    let prop = RefCell::new(Vec::<String>::new());
    let workspaces = vec![ws("W"), ws("X")];
    let p = &prop;
    remove_workspace(
        "W",
        &workspaces,
        make_resolve().1,
        |_| {},
        |_, _, _| {},
        |data| {
            p.borrow_mut().push(
                data.iter()
                    .map(|w| w.uuid.clone())
                    .collect::<Vec<String>>()
                    .join(","),
            );
        },
        || {},
    );
    assert_eq!(workspaces.len(), 2, "original NOT mutated");
    assert_eq!(prop.borrow().join(","), "X");
}

// R6: delete получает windowID (:1504) + invalidate ФИНАЛ —
// последний лег последовательности (:1519).
#[test]
fn r6_delete_arg_and_invalidate_last() {
    let log = RefCell::new(Vec::<String>::new());
    remove_workspace(
        "ID-7",
        &[],
        make_resolve().1,
        |id| log.borrow_mut().push(format!("d:{id}")),
        |_, _, _| {},
        |_| {},
        || log.borrow_mut().push("inv".to_string()),
    );
    assert_eq!(log.borrow()[0], "d:ID-7");
    assert_eq!(log.borrow()[log.borrow().len() - 1], "inv");
}

// R7: пустой вход — ВСЕ леги БЕЗУСЛОВНО (delete/listener/invalidate
// не зависят от содержимого кэша; :1504-1519).
#[test]
fn r7_empty_workspaces_unconditional_legs() {
    let log = RefCell::new(Vec::<String>::new());
    remove_workspace(
        "W",
        &[],
        make_resolve().1,
        |_| log.borrow_mut().push("d".to_string()),
        |_, _, _| log.borrow_mut().push("l".to_string()),
        |data| log.borrow_mut().push(format!("p:{}", data.len())),
        || log.borrow_mut().push("i".to_string()),
    );
    assert_eq!(log.borrow().join(","), "d,l,p:0,i");
}

// R8: PURE — два идентичных прогона (join-discipline).
#[test]
fn r8_pure() {
    let p1 = RefCell::new(Vec::<String>::new());
    let p2 = RefCell::new(Vec::<String>::new());
    let run = |sink: &RefCell<Vec<String>>| {
        let workspaces = vec![ws("W"), ws("X")];
        let s = sink;
        remove_workspace(
            "W",
            &workspaces,
            make_resolve().1,
            |id| s.borrow_mut().push(format!("d:{id}")),
            |name, _, on| s.borrow_mut().push(format!("l:{name}:{on}")),
            |data| {
                s.borrow_mut().push(format!(
                    "p:{}",
                    data.iter()
                        .map(|w| w.uuid.clone())
                        .collect::<Vec<String>>()
                        .join("|")
                ));
            },
            || s.borrow_mut().push("i".to_string()),
        );
    };
    run(&p1);
    run(&p2);
    assert_eq!(p1.borrow().join(","), p2.borrow().join(","));
    assert_eq!(
        p1.borrow().join(","),
        "d:W,l:ZenWorkspacesUIUpdate:true,p:X,i"
    );
}
