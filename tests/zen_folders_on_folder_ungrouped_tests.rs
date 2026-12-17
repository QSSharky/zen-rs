// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_FolderUngrouped(event)` —
// `src/zen/folders/ZenFolders.mjs:392` (Q1124): the
// folder-UNGROUP handler (the session-restore guard returns
// with ZERO effects; otherwise each folder tab gets
// animateUnload(parent, tab, true) — the Q1189 seam). Family
// import: on_tab_ungrouped (Q1127 — the shared animate_unload
// seam; the B128 family-pair scheme). Pins from probe
// b142_probe.js P2/P6/P7/P8 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenFolders.mjs:392 — the queue row Q1124 (exact line, no
// ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::{on_folder_ungrouped, on_tab_ungrouped};

/// Run the port; the record lands in `log`.
fn run(
    target: u64,
    detail: u64,
    session_restoring: bool,
    tabs: Vec<u64>,
    log: &Rc<RefCell<Vec<String>>>,
) {
    let log_a = Rc::clone(log);
    on_folder_ungrouped(
        target,
        detail,
        session_restoring,
        move |_| tabs.clone(),
        move |p, t, b| {
            log_a
                .borrow_mut()
                .push(format!("animateUnload:{p}:{t}:{b}"));
        },
    );
}

/// Independent reference (ZenFolders.mjs:393-399): the
/// guard-then-loop formulation — the session-restore guard
/// returns with ZERO effects; otherwise EVERY tab gets
/// animateUnload(target, tab, true) in order.
fn reference(target: u64, session_restoring: bool, tabs: &[u64]) -> Vec<String> {
    let mut rec = Vec::new();
    if session_restoring {
        return rec;
    }
    for tab in tabs {
        rec.push(format!("animateUnload:{target}:{tab}:true"));
    }
    rec
}

#[test]
fn unit_full_path() {
    // P2a: each tab -> animateUnload(parent, tab, true).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(10, 20, false, vec![30, 31], &log);
    assert_eq!(
        log.borrow().clone(),
        vec!["animateUnload:10:30:true", "animateUnload:10:31:true"]
    );
}

#[test]
fn unit_session_restoring_zero_effects() {
    // P2b: the session-restore guard -> RETURN, ZERO effects.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(10, 20, true, vec![30, 31], &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_empty_tabs() {
    // P2c: an empty tab list -> NO animate calls (the guard
    // passed; the loop body never runs).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(10, 20, false, vec![], &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_literal_true() {
    // P2d: the animateUnload 3rd-arg literal TRUE (verbatim).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(10, 20, false, vec![30], &log);
    assert!(log.borrow()[0].ends_with(":true"));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The target × restoring × tabs matrix against the
    // independent reference.
    for target in [1_u64, 10, u64::MAX] {
        for session_restoring in [false, true] {
            for tabs in [vec![], vec![30_u64], vec![30, 31], vec![7, 8, 9]] {
                let log = Rc::new(RefCell::new(Vec::new()));
                run(target, 20, session_restoring, tabs.clone(), &log);
                assert_eq!(
                    log.borrow().clone(),
                    reference(target, session_restoring, &tabs),
                    "target={target} restoring={session_restoring} tabs={tabs:?}"
                );
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P6: 1000 calls — the identical record each time (both
    // guard sides).
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(10, 20, false, vec![30, 31], &log);
        assert_eq!(
            log.borrow().clone(),
            vec!["animateUnload:10:30:true", "animateUnload:10:31:true"],
            "i={i}"
        );
        let log = Rc::new(RefCell::new(Vec::new()));
        run(10, 20, true, vec![30, 31], &log);
        assert!(log.borrow().is_empty(), "i={i}");
    }
}

#[test]
fn security_handles_opaque_literal_fixed() {
    // P7a/P7b: the target/detail/tab handles are OPAQUE
    // (u64::MAX travels verbatim); the 3rd-arg literal is
    // FIXED (the port owns it).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(u64::MAX, u64::MAX, false, vec![u64::MAX], &log);
    assert_eq!(
        log.borrow().clone(),
        vec![format!("animateUnload:{}:{}:true", u64::MAX, u64::MAX)]
    );
}

#[test]
fn family_link_ungrouped_shared_seam() {
    // P8a/P8b: the sibling on_tab_ungrouped (Q1127) shares the
    // animate_unload seam (Q1189) with the SAME literal-true
    // 3rd arg. Both ports coexist; both emit animateUnload
    // with the verbatim true.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(10, 20, false, vec![30], &log);
    let log_s = Rc::clone(&log);
    let log_rm = Rc::clone(&log);
    let log_a = Rc::clone(&log);
    on_tab_ungrouped(
        31,          // event_detail (tab)
        20,          // event_target (group)
        |_| true,    // tab.pinned
        |_, _| true, // group.hasAttribute("split-view-group")
        |_, _| true, // tab.hasAttribute("had-zen-pinned-changed")
        move |t, attr, v| {
            log_s
                .borrow_mut()
                .push(format!("setAttribute:{t}:{attr}:{v}"));
        },
        move |t, attr| {
            log_rm
                .borrow_mut()
                .push(format!("removeAttribute:{t}:{attr}"));
        },
        move |g, t, b| {
            log_a
                .borrow_mut()
                .push(format!("animateUnload:{g}:{t}:{b}"));
        },
    );
    let rec = log.borrow().clone();
    // the folder-ungroup half:
    assert_eq!(rec[0], "animateUnload:10:30:true");
    // the tab-ungroup half: the swap + the shared seam (true):
    assert_eq!(rec[1], "setAttribute:31:zen-pinned-changed:true");
    assert_eq!(rec[2], "removeAttribute:31:had-zen-pinned-changed");
    assert_eq!(rec[3], "animateUnload:20:31:true");
}
