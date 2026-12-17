// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#initEventListeners()` —
// `src/zen/folders/ZenFolders.mjs:224` (Q1118 — size 27): the
// listener wiring (the ELEVEN window listeners + the onNewFolder
// bind-once + the context-menu elements + the promise-then
// dragstart callback). Pins from probe b158_probe.js I1–I8,
// P20–P21 (Node v24 host-language reimplementation; NOT
// original-code runs). Citation: ZenFolders.mjs:224 — the queue
// row Q1118 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::init_event_listeners;

/// The scenario — the element map + the tab container.
#[derive(Debug)]
struct Scen {
    by_id: Vec<(&'static str, u64)>,
    tab_container: u64,
}

/// The stored then-callback (the host fires it).
type StoredCallback = Box<dyn FnOnce()>;

#[allow(clippy::too_many_arguments)]
fn run(
    s: &Scen,
    manager: u64,
    log: &Rc<RefCell<Vec<String>>>,
    stored: &Rc<RefCell<Option<StoredCallback>>>,
) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    let l6 = Rc::clone(log);
    let l8 = Rc::clone(log);
    let stored_for_then = Rc::clone(stored);
    let tab_container = s.tab_container;
    init_event_listeners(
        manager,
        move |m, ev, listener| {
            l1.borrow_mut().push(format!("window-add:{ev}:{listener}"));
            debug_assert_eq!(m, listener);
        },
        move |m| {
            l2.borrow_mut().push("bind-on-new-folder".to_string());
            m.saturating_add(10) // (the bound handle.)
        },
        move |id| {
            let found = s.by_id.iter().find(|(k, _)| *k == id).map(|(_, v)| *v);
            l3.borrow_mut()
                .push(format!("by-id:{id}:{}", found.unwrap_or(0)));
            found.unwrap_or(0)
        },
        move |el, ev, handler| {
            l4.borrow_mut().push(format!("el-add:{el}:{ev}:{handler}"));
        },
        move |m| {
            l5.borrow_mut().push(format!("init-move-tab-to-folder:{m}"));
        },
        move |callback| {
            l6.borrow_mut().push("then-registered".to_string());
            // (store the REAL callback — the test fires it.)
            *stored_for_then.borrow_mut() = Some(callback);
        },
        move |m| m.saturating_add(200),
        move || tab_container,
        move |container, ev, handler| {
            l8.borrow_mut()
                .push(format!("container-add:{container}:{ev}:{handler}"));
        },
    );
}

/// The effect-order reference — a different shape (the sequence
/// built up front).
fn reference(manager: u64, s: &Scen) -> Vec<String> {
    let mut log = Vec::new();
    for ev in [
        "TabGrouped",
        "TabUngrouped",
        "TabGroupCreate",
        "TabPinned",
        "TabUnpinned",
        "TabGroupExpand",
        "TabGroupCollapse",
        "FolderGrouped",
        "FolderUngrouped",
        "TabSelect",
        "TabOpen",
    ] {
        log.push(format!("window-add:{ev}:{manager}"));
    }
    log.push("bind-on-new-folder".to_string());
    let el1 = s
        .by_id
        .iter()
        .find(|(k, _)| *k == "zen-context-menu-new-folder")
        .map(|(_, v)| *v)
        .unwrap_or(0);
    log.push(format!("by-id:zen-context-menu-new-folder:{el1}"));
    log.push(format!("el-add:{el1}:command:{}", manager + 10));
    let el2 = s
        .by_id
        .iter()
        .find(|(k, _)| *k == "zen-context-menu-new-folder-toolbar")
        .map(|(_, v)| *v)
        .unwrap_or(0);
    log.push(format!("by-id:zen-context-menu-new-folder-toolbar:{el2}"));
    log.push(format!("el-add:{el2}:command:{}", manager + 10));
    log.push(format!("init-move-tab-to-folder:{manager}"));
    log.push("then-registered".to_string());
    log
}

fn scen() -> Scen {
    Scen {
        by_id: vec![
            ("zen-context-menu-new-folder", 20),
            ("zen-context-menu-new-folder-toolbar", 21),
        ],
        tab_container: 30,
    }
}

#[test]
fn unit_eleven_window_listeners_verbatim() {
    // I1: the ELEVEN window listeners — literals VERBATIM, IN
    // ORDER, each (manager, manager).
    let s = scen();
    let log = Rc::new(RefCell::new(Vec::new()));
    let stored = Rc::new(RefCell::new(None));
    run(&s, 5, &log, &stored);
    let window_adds: Vec<String> = log
        .borrow()
        .iter()
        .filter(|e| e.starts_with("window-add:"))
        .cloned()
        .collect();
    assert_eq!(window_adds.len(), 11);
    assert_eq!(window_adds[0], "window-add:TabGrouped:5");
    assert_eq!(window_adds[9], "window-add:TabSelect:5");
    assert_eq!(window_adds[10], "window-add:TabOpen:5");
}

#[test]
fn unit_bind_once_same_handle() {
    // I2: the onNewFolder bind ONCE — the SAME bound handle for
    // BOTH elements.
    let s = scen();
    let log = Rc::new(RefCell::new(Vec::new()));
    let stored = Rc::new(RefCell::new(None));
    run(&s, 5, &log, &stored);
    let rec = log.borrow().clone();
    assert_eq!(rec.iter().filter(|e| *e == "bind-on-new-folder").count(), 1);
    assert!(
        rec.contains(&"el-add:20:command:15".to_string()),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&"el-add:21:command:15".to_string()),
        "rec={rec:?}"
    );
}

#[test]
fn unit_by_id_literals_verbatim() {
    // I3: the by-id literals VERBATIM, IN ORDER.
    let s = scen();
    let log = Rc::new(RefCell::new(Vec::new()));
    let stored = Rc::new(RefCell::new(None));
    run(&s, 5, &log, &stored);
    let rec = log.borrow().clone();
    let i1 = rec
        .iter()
        .position(|e| e == "by-id:zen-context-menu-new-folder:20")
        .expect("i1");
    let i2 = rec
        .iter()
        .position(|e| e == "by-id:zen-context-menu-new-folder-toolbar:21")
        .expect("i2");
    assert!(i1 < i2, "rec={rec:?}");
}

#[test]
fn unit_command_event_verbatim() {
    // I4: the «command» event VERBATIM.
    let s = scen();
    let log = Rc::new(RefCell::new(Vec::new()));
    let stored = Rc::new(RefCell::new(None));
    run(&s, 5, &log, &stored);
    assert!(
        log.borrow().contains(&"el-add:20:command:15".to_string()),
        "log={:?}",
        log.borrow()
    );
}

#[test]
fn unit_init_move_after_commands() {
    // I5: initMoveTabToFolder AFTER the two command
    // registrations.
    let s = scen();
    let log = Rc::new(RefCell::new(Vec::new()));
    let stored = Rc::new(RefCell::new(None));
    run(&s, 5, &log, &stored);
    let rec = log.borrow().clone();
    let idx_move = rec
        .iter()
        .position(|e| e == "init-move-tab-to-folder:5")
        .expect("move");
    let idx_last_cmd = rec
        .iter()
        .rposition(|e| e.starts_with("el-add:"))
        .expect("cmd");
    assert!(idx_move > idx_last_cmd, "rec={rec:?}");
}

#[test]
fn unit_then_callback_fire_time() {
    // I6+I7: the callback REGISTERED now; the REAL closure
    // runs at FIRE time (the «dragstart» literal VERBATIM; the
    // bind formula mirrors the harness seam m + 200).
    let s = scen();
    let log = Rc::new(RefCell::new(Vec::new()));
    let stored = Rc::new(RefCell::new(None));
    run(&s, 5, &log, &stored);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"then-registered".to_string()), "rec={rec:?}");
    assert!(
        !rec.iter().any(|e| e.starts_with("container-add:")),
        "rec={rec:?}"
    );
    // (the host fires the promise — the REAL stored callback.)
    let callback = stored.borrow_mut().take().expect("stored");
    callback();
    let rec2 = log.borrow().clone();
    assert!(
        rec2.iter().any(|e| e == "container-add:30:dragstart:205"),
        "rec2={rec2:?}"
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (manager handles) against the independent
    // reference.
    for manager in [5u64, 7u64] {
        let s = scen();
        let log = Rc::new(RefCell::new(Vec::new()));
        let stored = Rc::new(RefCell::new(None));
        run(&s, manager, &log, &stored);
        assert_eq!(*log.borrow(), reference(manager, &s), "manager={manager}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical record each time.
    let s = scen();
    let want = reference(5, &s);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        let stored = Rc::new(RefCell::new(None));
        run(&s, 5, &log, &stored);
        assert_eq!(*log.borrow(), want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P21-style: the handles are OPAQUE — u64::MAX manager
    // travels verbatim (identities, never arithmetic).
    let s = Scen {
        by_id: vec![
            ("zen-context-menu-new-folder", u64::MAX - 1),
            ("zen-context-menu-new-folder-toolbar", u64::MAX - 2),
        ],
        tab_container: u64::MAX - 3,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let stored = Rc::new(RefCell::new(None));
    run(&s, u64::MAX, &log, &stored);
    let rec = log.borrow().clone();
    assert_eq!(rec[0], format!("window-add:TabGrouped:{}", u64::MAX));
    assert!(
        rec.contains(&format!(
            "by-id:zen-context-menu-new-folder:{}",
            u64::MAX - 1
        )),
        "rec={rec:?}"
    );
}
