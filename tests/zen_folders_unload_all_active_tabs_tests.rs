// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async #unloadAllActiveTabs(event,
// noClose)` — `src/zen/folders/ZenFolder.mjs:265` (Q1105 — size
// 9): the unload worker (the close-shortcut await + the empty
// activeTabs write + the collapsed write). Pins from probe
// b156_probe.js P5–P9, P20–P21 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenFolder.mjs:265 — the queue row Q1105 (exact line, no
// ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::{unload_all_active_tabs, FolderEvent, ZenFolderHandle};

/// The scenario — the folder + the tabs list.
#[derive(Debug)]
struct Scen {
    tabs: Vec<u64>,
}

fn run(s: &Scen, folder_id: u64, event_id: u64, no_close: bool, log: &Rc<RefCell<Vec<String>>>) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    unload_all_active_tabs(
        ZenFolderHandle {
            identity: folder_id,
        },
        FolderEvent { identity: event_id },
        no_close,
        move |f| {
            l1.borrow_mut().push(format!("tabs-read:{}", f.identity));
            s.tabs.clone()
        },
        move |event, tabs, no_close_arg, always_unload, folder| {
            l2.borrow_mut().push(format!(
                "close:{}:noClose={}:alwaysUnload={}:folder={}:tabs={}",
                event.identity,
                no_close_arg,
                always_unload,
                folder.identity,
                tabs.iter()
                    .map(|t| t.to_string())
                    .collect::<Vec<_>>()
                    .join(","),
            ));
        },
        move |f, tabs| {
            l3.borrow_mut().push(format!("active-tabs:{}", tabs.len()));
        },
        move |f, collapsed| {
            l4.borrow_mut()
                .push(format!("collapsed:{}:{}", f.identity, collapsed));
        },
    );
}

/// The effect-order reference — a different shape (the sequence
/// built up front).
fn reference(s: &Scen, folder_id: u64, no_close: bool) -> Vec<String> {
    vec![
        format!("tabs-read:{folder_id}"),
        format!(
            "close:ev:noClose={no_close}:alwaysUnload=true:folder={folder_id}:tabs={}",
            s.tabs
                .iter()
                .map(|t| t.to_string())
                .collect::<Vec<_>>()
                .join(","),
        ),
        "active-tabs:0".to_string(),
        format!("collapsed:{folder_id}:true"),
    ]
}

#[test]
fn unit_order_close_then_writes() {
    // P5: the ORDER — the close-shortcut FIRST, then
    // activeTabs=[], then collapsed=true.
    let s = Scen { tabs: vec![1, 2] };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, 7, false, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "tabs-read:5".to_string(),
            "close:7:noClose=false:alwaysUnload=true:folder=5:tabs=1,2".to_string(),
            "active-tabs:0".to_string(),
            "collapsed:5:true".to_string(),
        ]
    );
}

#[test]
fn unit_always_unload_verbatim_independent_of_noclose() {
    // P6: alwaysUnload:true VERBATIM — INDEPENDENT of noClose
    // (the seam receives true on BOTH noClose values).
    let s = Scen { tabs: vec![] };
    let log_false = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, 7, false, &log_false);
    assert!(
        log_false
            .borrow()
            .iter()
            .any(|e| e.contains("alwaysUnload=true")),
        "log={:?}",
        log_false.borrow()
    );
    let log_true = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, 7, true, &log_true);
    assert!(
        log_true
            .borrow()
            .iter()
            .any(|e| e.contains("alwaysUnload=true")),
        "log={:?}",
        log_true.borrow()
    );
}

#[test]
fn unit_no_close_passes_through() {
    // P7: the noClose parameter passes through VERBATIM.
    let s = Scen { tabs: vec![] };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, 7, true, &log);
    assert!(
        log.borrow().iter().any(|e| e.contains("noClose=true")),
        "log={:?}",
        log.borrow()
    );
}

#[test]
fn unit_folder_to_unload_verbatim() {
    // P8: folderToUnload = the folder handle VERBATIM (the seam
    // receives the SAME handle).
    let s = Scen { tabs: vec![] };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 7, 9, false, &log);
    assert!(
        log.borrow().iter().any(|e| e.contains("folder=7")),
        "log={:?}",
        log.borrow()
    );
}

#[test]
fn unit_tabs_read_at_call_time() {
    // P9: the tabs read happens AT CALL TIME and passes
    // VERBATIM to the close seam (the order: read BEFORE close).
    let s = Scen {
        tabs: vec![3, 1, 2],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, 7, false, &log);
    let rec = log.borrow().clone();
    assert_eq!(rec[0], "tabs-read:5");
    assert!(rec[1].contains("tabs=3,1,2"), "rec={rec:?}");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (tabs × noClose) against the independent
    // reference.
    let tab_sets = vec![vec![], vec![1], vec![3, 1, 2]];
    for tabs in tab_sets {
        for no_close in [false, true] {
            let s = Scen { tabs: tabs.clone() };
            let log = Rc::new(RefCell::new(Vec::new()));
            run(&s, 5, 7, no_close, &log);
            // (the reference uses the fixed event id 7 — the
            // log entry carries it.)
            let want = reference(&s, 5, no_close)
                .into_iter()
                .map(|e| e.replace("close:ev:", "close:7:"))
                .collect::<Vec<_>>();
            assert_eq!(*log.borrow(), want, "tabs={tabs:?} no_close={no_close}");
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical record each time.
    let s = Scen { tabs: vec![1, 2] };
    let want = reference(&s, 5, false)
        .into_iter()
        .map(|e| e.replace("close:ev:", "close:7:"))
        .collect::<Vec<_>>();
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, 5, 7, false, &log);
        assert_eq!(*log.borrow(), want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P21-style: the handles are OPAQUE — u64::MAX folder/event/
    // tabs travel verbatim (identities, never arithmetic).
    let s = Scen {
        tabs: vec![u64::MAX - 1],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, u64::MAX, u64::MAX - 2, false, &log);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&format!("tabs-read:{}", u64::MAX)),
        "rec={rec:?}"
    );
    assert!(
        rec.iter()
            .any(|e| e.contains(&format!("folder={}", u64::MAX))),
        "rec={rec:?}"
    );
    assert!(
        rec.iter()
            .any(|e| e.contains(&format!("tabs={}", u64::MAX - 1))),
        "rec={rec:?}"
    );
}
