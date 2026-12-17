// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_click(event)` —
// `src/zen/folders/ZenFolder.mjs:275` (Q1106 — size 13): the
// click dispatcher (the identity guard + the live-folder-action
// branch + the super fallback). Pins from probe b156_probe.js
// P10–P15, P20–P21 (Node v24 host-language reimplementation;
// NOT original-code runs). Citation: ZenFolder.mjs:275 — the
// queue row Q1106 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::{on_click, FolderEvent, ZenFolderHandle};

/// The scenario — the resetButton handle + the live-folder set.
#[derive(Debug)]
struct Scen {
    reset_button: u64,
    live_folder_actions: Vec<u64>,
}

fn run(s: &Scen, folder_id: u64, event_id: u64, target: u64, log: &Rc<RefCell<Vec<String>>>) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    let l6 = Rc::clone(log);
    on_click(
        ZenFolderHandle {
            identity: folder_id,
        },
        FolderEvent { identity: event_id },
        target,
        move |f| {
            l1.borrow_mut()
                .push(format!("reset-button-read:{}", f.identity));
            s.reset_button
        },
        move |event| {
            l2.borrow_mut()
                .push(format!("stop-propagation:{}", event.identity));
        },
        move |t, attr| {
            l3.borrow_mut().push(format!("attr:{t}:{attr}"));
            s.live_folder_actions.contains(&t)
        },
        move |event| {
            l4.borrow_mut()
                .push(format!("live-handle-event:{}", event.identity));
        },
        move |f, event| {
            l5.borrow_mut()
                .push(format!("unload-all-tabs:{}:{}", f.identity, event.identity));
        },
        move |event| {
            l6.borrow_mut()
                .push(format!("super-on-click:{}", event.identity));
        },
    );
}

/// The effect-order reference — a different shape (the branch
/// decided up front).
fn reference(s: &Scen, target: u64, event_id: u64) -> Vec<String> {
    let mut log = Vec::new();
    // (the resetButton read is UNCONDITIONAL — the compare needs
    // it even on mismatch.)
    log.push("reset-button-read".to_string());
    if target == s.reset_button {
        log.push(format!("stop-propagation:{event_id}"));
        // (the attribute probe log — the harness seam logs it.)
        log.push(format!("attr:{target}:live-folder-action"));
        if s.live_folder_actions.contains(&target) {
            log.push(format!("live-handle-event:{event_id}"));
        } else {
            log.push(format!("unload-all-tabs:5:{event_id}"));
        }
    } else {
        log.push(format!("super-on-click:{event_id}"));
    }
    log
}

#[test]
fn unit_guard_match_stop_propagation_first() {
    // P10: the guard MATCH → stopPropagation FIRST (the read,
    // then the stop).
    let s = Scen {
        reset_button: 42,
        live_folder_actions: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, 7, 42, &log);
    let rec = log.borrow().clone();
    assert_eq!(rec[0], "reset-button-read:5");
    assert_eq!(rec[1], "stop-propagation:7");
}

#[test]
fn unit_live_folder_action_branch() {
    // P11: the «live-folder-action» match → handleEvent;
    // unloadAllTabs NOT called; super NOT called.
    let s = Scen {
        reset_button: 42,
        live_folder_actions: vec![42],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, 7, 42, &log);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&"live-handle-event:7".to_string()),
        "rec={rec:?}"
    );
    assert!(
        !rec.iter().any(|e| e.starts_with("unload-all-tabs:")),
        "rec={rec:?}"
    );
    assert!(
        !rec.iter().any(|e| e.starts_with("super-on-click:")),
        "rec={rec:?}"
    );
}

#[test]
fn unit_else_branch_unload_all_tabs() {
    // P12: the else branch → unloadAllTabs (the folder + event
    // handles); handleEvent NOT called.
    let s = Scen {
        reset_button: 42,
        live_folder_actions: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, 7, 42, &log);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&"unload-all-tabs:5:7".to_string()),
        "rec={rec:?}"
    );
    assert!(
        !rec.contains(&"live-handle-event:7".to_string()),
        "rec={rec:?}"
    );
}

#[test]
fn unit_guard_mismatch_super() {
    // P13: the guard MISMATCH → super.on_click; stopPropagation
    // NOT called; no unload.
    let s = Scen {
        reset_button: 42,
        live_folder_actions: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, 7, 99, &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"super-on-click:7".to_string()), "rec={rec:?}");
    assert!(
        !rec.iter().any(|e| e.starts_with("stop-propagation:")),
        "rec={rec:?}"
    );
    assert!(
        !rec.iter().any(|e| e.starts_with("unload-all-tabs:")),
        "rec={rec:?}"
    );
}

#[test]
fn unit_literal_live_folder_action_verbatim() {
    // P14: the «live-folder-action» attribute travels VERBATIM
    // through the seam.
    let s = Scen {
        reset_button: 42,
        live_folder_actions: vec![42],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, 7, 42, &log);
    assert!(
        log.borrow()
            .contains(&"attr:42:live-folder-action".to_string()),
        "log={:?}",
        log.borrow()
    );
}

#[test]
fn unit_reset_button_read_unconditional() {
    // P15: the guard reads resetButton EVEN on mismatch (the
    // compare needs it — the read is unconditional).
    let s = Scen {
        reset_button: 42,
        live_folder_actions: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, 7, 99, &log);
    assert_eq!(log.borrow()[0], "reset-button-read:5");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (target × live-set) against the independent
    // reference.
    let targets = vec![42, 99];
    let live_sets = vec![vec![], vec![42], vec![99]];
    for target in targets {
        for live in live_sets.clone() {
            let s = Scen {
                reset_button: 42,
                live_folder_actions: live.clone(),
            };
            let log = Rc::new(RefCell::new(Vec::new()));
            run(&s, 5, 7, target, &log);
            let want = reference(&s, target, 7)
                .into_iter()
                .map(|e| match e.as_str() {
                    "reset-button-read" => "reset-button-read:5".to_string(),
                    other => other.to_string(),
                })
                .collect::<Vec<_>>();
            assert_eq!(*log.borrow(), want, "target={target} live={live:?}");
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical record each time.
    let s = Scen {
        reset_button: 42,
        live_folder_actions: vec![42],
    };
    let want = reference(&s, 42, 7)
        .into_iter()
        .map(|e| match e.as_str() {
            "reset-button-read" => "reset-button-read:5".to_string(),
            other => other.to_string(),
        })
        .collect::<Vec<_>>();
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, 5, 7, 42, &log);
        assert_eq!(*log.borrow(), want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P21-style: the handles are OPAQUE — u64::MAX folder/
    // event/target/resetButton travel verbatim (identities,
    // never arithmetic).
    let s = Scen {
        reset_button: u64::MAX - 1,
        live_folder_actions: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, u64::MAX, u64::MAX - 2, u64::MAX - 1, &log);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&format!("reset-button-read:{}", u64::MAX)),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&format!("stop-propagation:{}", u64::MAX - 2)),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&format!("unload-all-tabs:{}:{}", u64::MAX, u64::MAX - 2)),
        "rec={rec:?}"
    );
}
