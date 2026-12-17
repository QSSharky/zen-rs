// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#openMoveTabsToWorkspacePanel(button)`
// — `src/zen/spaces/ZenSpace.mjs:738` (Q2564): the move-tabs popup
// opener (the rebinding + guard; the FIXED sequence; the
// CONSTRUCTED command/popuphidden handlers; the async command body
// :750 — HOST-CHAINED, open question 28 pattern). Pins from probe
// b134_probe.js P2/P3/P4/P5/P6 (Node v24 host-language
// reimplementation; NOT original-code runs).
// Citation: ZenSpace.mjs:738 — the queue row Q2564 (exact line,
// no ranges).
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use rewritten_rust::zen::spaces::open_move_tabs_to_workspace_panel;

/// Harness state: the effect log + the captured command handlers.
struct Harness {
    log: Rc<RefCell<Vec<String>>>,
    handlers: Rc<RefCell<Vec<Box<dyn Fn()>>>>,
    popuphidden: Rc<RefCell<Vec<Box<dyn Fn()>>>>,
}

impl Harness {
    fn new() -> Self {
        Self {
            log: Rc::new(RefCell::new(Vec::new())),
            handlers: Rc::new(RefCell::new(Vec::new())),
            popuphidden: Rc::new(RefCell::new(Vec::new())),
        }
    }

    fn log_of(&self) -> Vec<String> {
        self.log.borrow().clone()
    }

    /// Fire the command handlers (the "command" events) in order.
    fn fire_commands(&self) {
        let handlers = self.handlers.borrow();
        for handler in handlers.iter() {
            handler();
        }
    }

    /// Fire the popuphidden handler.
    fn fire_popuphidden(&self) {
        let handlers = self.popuphidden.borrow();
        for handler in handlers.iter() {
            handler();
        }
    }
}

/// Run the port; the record lands in the harness.
fn run(h: &Harness, button: u64, closest: Option<u64>, workspaces: Vec<u64>) {
    let log = Rc::clone(&h.log);
    let handlers = Rc::clone(&h.handlers);
    let popuphidden = Rc::clone(&h.popuphidden);
    let log_closest = Rc::clone(&log);
    let log_get = Rc::clone(&log);
    let log_html = Rc::clone(&log);
    let log_ws = Rc::clone(&log);
    let log_gen = Rc::clone(&log);
    let log_add = Rc::clone(&log);
    let log_app = Rc::clone(&log);
    let log_attr = Rc::clone(&log);
    let log_popup = Rc::clone(&log);
    let log_remove = Rc::clone(&log);
    let log_open = Rc::clone(&log);
    let log_run = Rc::clone(&log);
    let run_move = Arc::new(move |ws: u64| {
        log_run.borrow_mut().push(format!("runMove:{ws}"));
    });
    open_move_tabs_to_workspace_panel(
        button,
        move |btn, name| {
            log_closest
                .borrow_mut()
                .push(format!("closest:{btn}:{name}"));
            closest
        },
        move |id| {
            log_get.borrow_mut().push(format!("getElementById:{id}"));
            22 // popup handle (host-resolved)
        },
        move |popup, html| {
            log_html
                .borrow_mut()
                .push(format!("innerHTML:{popup}:{html}"));
        },
        move |sync| {
            log_ws.borrow_mut().push(format!("getWorkspaces:{sync}"));
            workspaces
        },
        move |ws| {
            log_gen.borrow_mut().push(format!("generateMenuItem:{ws}"));
            ws + 1000 // item handle (host-resolved)
        },
        move |item, event, handler| {
            log_add
                .borrow_mut()
                .push(format!("addItemListener:{item}:{event}"));
            handlers.borrow_mut().push(handler);
        },
        move |popup, item| {
            log_app
                .borrow_mut()
                .push(format!("appendChild:{popup}:{item}"));
        },
        move |btn, name, value| {
            log_attr
                .borrow_mut()
                .push(format!("setAttribute:{btn}:{name}:{value}"));
        },
        move |popup, event, handler, once| {
            log_popup
                .borrow_mut()
                .push(format!("addPopupListener:{popup}:{event}:{once}"));
            popuphidden.borrow_mut().push(handler);
        },
        move |btn, name| {
            log_remove
                .borrow_mut()
                .push(format!("removeAttribute:{btn}:{name}"));
        },
        move |popup, btn, anchor, x, y, ctx| {
            log_open
                .borrow_mut()
                .push(format!("openPopup:{popup}:{btn}:{anchor}:{x}:{y}:{ctx}"));
        },
        run_move,
    );
}

/// Independent reference (ZenSpace.mjs:739-767): the guard + the
/// fixed order.
fn reference(button: u64, closest: Option<u64>, workspaces: &[u64]) -> Vec<String> {
    let mut rec = vec![format!("closest:{button}:toolbarbutton")];
    let button = match closest {
        Some(found) => found,
        None => {
            // JS: if (!button) { return; } — ZERO effects after.
            return rec;
        }
    };
    rec.push("getElementById:zenMoveTabsToSyncedWorkspacePopup".to_string());
    rec.push("innerHTML:22:".to_string());
    rec.push("getWorkspaces:true".to_string());
    for ws in workspaces {
        rec.push(format!("generateMenuItem:{ws}"));
        rec.push(format!("addItemListener:{}:command", ws + 1000));
        rec.push(format!("appendChild:22:{}", ws + 1000));
    }
    rec.push(format!("setAttribute:{button}:open:true"));
    rec.push("addPopupListener:22:popuphidden:true".to_string());
    rec.push(format!("openPopup:22:{button}:after_start:0:0:true"));
    rec
}

#[test]
fn unit_guard_closest_null_zero_effects() {
    // P2a/P2b: closest null → the closest call FIRES (the
    // rebinding), then ZERO effects after (the guard return).
    let h = Harness::new();
    run(&h, 7, None, vec![101, 102]);
    assert_eq!(h.log_of(), vec!["closest:7:toolbarbutton"]);
}

#[test]
fn unit_full_sequence_order() {
    // P2c: the FIXED order — closest → getElementById →
    // innerHTML → getWorkspaces → (generate → addItemListener →
    // appendChild)×2 → setAttribute → addPopupListener → openPopup.
    let h = Harness::new();
    run(&h, 7, Some(11), vec![101, 102]);
    assert_eq!(
        h.log_of(),
        vec![
            "closest:7:toolbarbutton",
            "getElementById:zenMoveTabsToSyncedWorkspacePopup",
            "innerHTML:22:",
            "getWorkspaces:true",
            "generateMenuItem:101",
            "addItemListener:1101:command",
            "appendChild:22:1101",
            "generateMenuItem:102",
            "addItemListener:1102:command",
            "appendChild:22:1102",
            "setAttribute:11:open:true",
            "addPopupListener:22:popuphidden:true",
            "openPopup:22:11:after_start:0:0:true",
        ]
    );
}

#[test]
fn unit_literals_verbatim() {
    // P3a-P3e: the VERBATIM literals — popup id; the EMPTY
    // innerHTML; getWorkspaces(true); "open"/"true" (the STRING);
    // "popuphidden"; { once: true }; "after_start"/0/0/true.
    let h = Harness::new();
    run(&h, 7, Some(11), vec![101]);
    let rec = h.log_of();
    assert!(rec.contains(&"getElementById:zenMoveTabsToSyncedWorkspacePopup".to_string()));
    assert!(rec.contains(&"innerHTML:22:".to_string()));
    assert!(rec.contains(&"getWorkspaces:true".to_string()));
    assert!(rec.contains(&"setAttribute:11:open:true".to_string()));
    assert!(rec.contains(&"addPopupListener:22:popuphidden:true".to_string()));
    assert!(rec.contains(&"openPopup:22:11:after_start:0:0:true".to_string()));
}

#[test]
fn unit_rebind_closest_button() {
    // P6d: the LATER effects use the CLOSEST'ed button (11), NOT
    // the original param (7) — the rebinding is observable in
    // setAttribute/openPopup AND in the popuphidden handler.
    let h = Harness::new();
    run(&h, 7, Some(11), vec![]);
    let rec = h.log_of();
    assert!(rec.contains(&"setAttribute:11:open:true".to_string()));
    assert!(rec.contains(&"openPopup:22:11:after_start:0:0:true".to_string()));
    // the popuphidden handler removes "open" from the CLOSEST'ed
    // button — fire it and check.
    h.fire_popuphidden();
    assert!(h.log_of().contains(&"removeAttribute:11:open".to_string()));
}

#[test]
fn unit_command_handlers_event_time() {
    // P2e: the command handlers run at EVENT time (NOT at
    // construction) — each captures its workspace handle; the
    // fired order is the call order (out-of-order events fire in
    // the order fired).
    let h = Harness::new();
    run(&h, 7, Some(11), vec![101, 102]);
    let rec_before = h.log_of();
    assert!(!rec_before.iter().any(|e| e.starts_with("runMove")));
    h.fire_commands();
    let rec_after = h.log_of();
    assert_eq!(
        &rec_after[rec_before.len()..],
        &["runMove:101".to_string(), "runMove:102".to_string()]
    );
}

#[test]
fn unit_loop_per_workspace() {
    // P2f: per workspace — generate + addItemListener +
    // appendChild (2 workspaces → 2 of each); the item handle
    // derives from the workspace (host-side resolution).
    let h = Harness::new();
    run(&h, 7, Some(11), vec![5, 6, 7]);
    let rec = h.log_of();
    assert_eq!(
        rec.iter()
            .filter(|e| e.starts_with("generateMenuItem"))
            .count(),
        3
    );
    assert_eq!(
        rec.iter()
            .filter(|e| e.starts_with("addItemListener"))
            .count(),
        3
    );
    assert_eq!(
        rec.iter().filter(|e| e.starts_with("appendChild")).count(),
        3
    );
    assert!(rec.contains(&"appendChild:22:1007".to_string()));
}

#[test]
fn unit_empty_workspaces_sequence() {
    // The empty-workspaces edge: the loop body never fires, but
    // the surrounding sequence (popup setup, setAttribute,
    // listener, openPopup) STILL runs (the JS for...of over an
    // empty list).
    let h = Harness::new();
    run(&h, 7, Some(11), vec![]);
    let rec = h.log_of();
    assert_eq!(rec.len(), 7);
    assert!(rec.contains(&"openPopup:22:11:after_start:0:0:true".to_string()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The guard × rebind × workspace-count matrix against the
    // independent reference.
    for button in [7_u64, u64::MAX] {
        for closest in [None, Some(11_u64), Some(u64::MAX - 1)] {
            for ws in [vec![], vec![101_u64], vec![101, 102, 103]] {
                let h = Harness::new();
                run(&h, button, closest, ws.clone());
                assert_eq!(
                    h.log_of(),
                    reference(button, closest, &ws),
                    "button={button} closest={closest:?} ws={ws:?}"
                );
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P4: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let h = Harness::new();
        run(&h, 7, Some(11), vec![101, 102]);
        assert_eq!(h.log_of(), reference(7, Some(11), &[101, 102]), "i={i}");
    }
}

#[test]
fn security_handles_travel_as_data() {
    // P5: the handles (button/popup/workspace/item) are OPAQUE
    // DATA (u64) — no interpretation in-port; the popup id is a
    // FIXED literal (never user data). The hostile u64::MAX
    // handles travel verbatim into the record.
    let h = Harness::new();
    run(&h, u64::MAX, Some(u64::MAX - 1), vec![42]);
    let rec = h.log_of();
    assert_eq!(rec[0], format!("closest:{}:toolbarbutton", u64::MAX));
    assert!(rec.contains(&format!("setAttribute:{}:open:true", u64::MAX - 1)));
    assert!(rec.contains(&format!(
        "openPopup:22:{}:after_start:0:0:true",
        u64::MAX - 1
    )));
    assert!(rec.contains(&"generateMenuItem:42".to_string()));
    assert!(rec.contains(&"appendChild:22:1042".to_string()));
}

#[test]
fn family_link_q2550_q2545_async_pattern() {
    // P6b/P6c: the :750 async lambda — B079 covering side (the
    // body lives in the port's constructed handler; the FFI
    // importESModule + moveTabsToSyncedWorkspace + window —
    // HOST-CHAINED; async linearization — the open question 28
    // pattern). The event-name literals ("command", "popuphidden")
    // are VERBATIM and live IN the port (B115/B118/B119 precedent;
    // the Q2550 addEventListener family).
    let h = Harness::new();
    run(&h, 7, Some(11), vec![101]);
    let rec = h.log_of();
    assert!(rec.contains(&"addItemListener:1101:command".to_string()));
    assert!(rec.contains(&"addPopupListener:22:popuphidden:true".to_string()));
}
