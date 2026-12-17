// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_TabGroupCreate(event)` —
// `src/zen/folders/ZenFolders.mjs:458` (Q1128): the
// group-CREATE handler (the tabs are read BEFORE the pinned
// guard; then each tab carrying "zen-pinned-changed" gets the
// attribute swap — remove THEN set "had-zen-pinned-changed").
// Family import: on_tab_ungrouped (Q1127 — the attribute-pair
// exchange; the B128 family-pair scheme). Pins from probe
// b142_probe.js P5/P6/P7/P8 (Node v24 host-language
// reimplementation; NOT original-code runs). QUEUE-COLLISION
// NOTE: a ZenWindowSync counterpart exists (Q2158 — name-only
// per the B138 lesson); the citation confirms the ZenFolders
// row ONLY. Citation: ZenFolders.mjs:458 — the queue row
// Q1128 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::{on_tab_group_create, on_tab_ungrouped};

/// Run the port; the record lands in `log` (the tabs-read is
/// logged FIRST — before the pinned guard).
fn run(target: u64, pinned: bool, tabs: Vec<(u64, bool)>, log: &Rc<RefCell<Vec<String>>>) {
    let log_t = Rc::clone(log);
    let log_p = Rc::clone(log);
    let log_has = Rc::clone(log);
    let log_rm = Rc::clone(log);
    let log_s = Rc::clone(log);
    let marked: std::collections::HashMap<u64, bool> = tabs.iter().cloned().collect();
    let handles: Vec<u64> = tabs.iter().map(|(t, _)| *t).collect();
    on_tab_group_create(
        target,
        move |_| {
            log_t.borrow_mut().push("readTabs".to_string());
            handles.clone()
        },
        move |g| {
            log_p.borrow_mut().push(format!("pinned:{g}"));
            pinned
        },
        move |tab, attr| {
            log_has.borrow_mut().push(format!("has:{tab}:{attr}"));
            marked.get(&tab).copied().unwrap_or(false)
        },
        move |tab, attr| {
            log_rm.borrow_mut().push(format!("rm:{tab}:{attr}"));
        },
        move |tab, attr, v| {
            log_s.borrow_mut().push(format!("set:{tab}:{attr}:{v}"));
        },
    );
}

/// Independent reference (ZenFolders.mjs:459-468): the
/// read-before-guard formulation — the tabs-read FIRES even
/// when the pinned guard fails; then each MARKED tab gets the
/// remove-then-set swap in order.
fn reference(target: u64, pinned: bool, tabs: &[(u64, bool)]) -> Vec<String> {
    let mut rec = vec!["readTabs".to_string()];
    rec.push(format!("pinned:{target}"));
    if !pinned {
        return rec;
    }
    for (tab, marked) in tabs {
        rec.push(format!("has:{tab}:zen-pinned-changed"));
        if *marked {
            rec.push(format!("rm:{tab}:zen-pinned-changed"));
            rec.push(format!("set:{tab}:had-zen-pinned-changed:true"));
        }
    }
    rec
}

#[test]
fn unit_full_path() {
    // P5a: the marked tab -> remove THEN set; the unmarked
    // tab is skipped (only its "has" read).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(40, true, vec![(30, true), (31, false)], &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "readTabs",
            "pinned:40",
            "has:30:zen-pinned-changed",
            "rm:30:zen-pinned-changed",
            "set:30:had-zen-pinned-changed:true",
            "has:31:zen-pinned-changed"
        ]
    );
}

#[test]
fn unit_not_pinned() {
    // P5b: the guard RETURN — but the tabs were READ first.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(40, false, vec![(30, true)], &log);
    assert_eq!(log.borrow().clone(), vec!["readTabs", "pinned:40"]);
}

#[test]
fn unit_read_before_guard() {
    // P5c: the tabs-read FIRES even when the guard fails (the
    // FIXED order — the read precedes the guard).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(40, false, vec![], &log);
    let rec = log.borrow().clone();
    assert_eq!(rec[0], "readTabs");
    assert_eq!(rec.len(), 2); // readTabs + pinned; no loop
}

#[test]
fn unit_order_remove_before_set() {
    // P5d: per marked tab — remove BEFORE set.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(40, true, vec![(30, true)], &log);
    let rec = log.borrow().clone();
    assert_eq!(rec[3], "rm:30:zen-pinned-changed");
    assert_eq!(rec[4], "set:30:had-zen-pinned-changed:true");
}

#[test]
fn unit_literals_verbatim() {
    // The VERBATIM attribute names.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(40, true, vec![(30, true)], &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"has:30:zen-pinned-changed".to_string()));
    assert!(rec.contains(&"rm:30:zen-pinned-changed".to_string()));
    assert!(rec.contains(&"set:30:had-zen-pinned-changed:true".to_string()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The target × pinned × tabs matrix against the
    // independent reference.
    for target in [40_u64, u64::MAX] {
        for pinned in [false, true] {
            for tabs in [
                vec![],
                vec![(30_u64, true)],
                vec![(30, false)],
                vec![(30, true), (31, false), (32, true)],
            ] {
                let log = Rc::new(RefCell::new(Vec::new()));
                run(target, pinned, tabs.clone(), &log);
                assert_eq!(
                    log.borrow().clone(),
                    reference(target, pinned, &tabs),
                    "target={target} pinned={pinned} tabs={tabs:?}"
                );
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P6: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(40, true, vec![(30, true)], &log);
        assert_eq!(
            log.borrow().clone(),
            reference(40, true, &[(30, true)]),
            "i={i}"
        );
    }
}

#[test]
fn security_handles_opaque_literal_fixed() {
    // P7a/P7b: the target/tab handles are OPAQUE (u64::MAX
    // travels verbatim); the attribute names are FIXED
    // literals (the port owns them).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(u64::MAX, true, vec![(u64::MAX, true)], &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "readTabs".to_string(),
            format!("pinned:{}", u64::MAX),
            format!("has:{}:zen-pinned-changed", u64::MAX),
            format!("rm:{}:zen-pinned-changed", u64::MAX),
            format!("set:{}:had-zen-pinned-changed:true", u64::MAX)
        ]
    );
}

#[test]
fn family_link_ungrouped_attribute_round_trip() {
    // P8a: the attribute-pair exchange with on_tab_ungrouped
    // (Q1127) — told from THIS port's side: a pinned group
    // CREATE marks each "zen-pinned-changed" tab into
    // "had-zen-pinned-changed"; a LATER ungroup consumes that
    // mark and restores "zen-pinned-changed". A shared
    // attribute store wires the real ports together.
    use std::collections::HashSet;
    let attrs: Rc<RefCell<HashSet<(u64, String)>>> = Rc::new(RefCell::new(HashSet::new()));
    attrs
        .borrow_mut()
        .insert((30, "zen-pinned-changed".to_string()));

    // STEP 1: THIS port (Q1128) marks the tab.
    {
        let a = Rc::clone(&attrs);
        let a2 = Rc::clone(&attrs);
        let a3 = Rc::clone(&attrs);
        on_tab_group_create(
            40,
            |_| vec![30],
            |_| true,
            move |tab, attr| a.borrow().contains(&(tab, attr.to_string())),
            move |tab, attr| {
                a2.borrow_mut().remove(&(tab, attr.to_string()));
            },
            move |tab, attr, _v| {
                a3.borrow_mut().insert((tab, attr.to_string()));
            },
        );
    }
    assert!(!attrs
        .borrow()
        .contains(&(30, "zen-pinned-changed".to_string())));
    assert!(attrs
        .borrow()
        .contains(&(30, "had-zen-pinned-changed".to_string())));

    // STEP 2: Q1127 on_tab_ungrouped restores the mark.
    {
        let a = Rc::clone(&attrs);
        let a2 = Rc::clone(&attrs);
        let a3 = Rc::clone(&attrs);
        on_tab_ungrouped(
            30,
            40,
            |_| true,
            |_, _| true,
            move |tab, attr| a.borrow().contains(&(tab, attr.to_string())),
            move |tab, attr, _v| {
                a2.borrow_mut().insert((tab, attr.to_string()));
            },
            move |tab, attr| {
                a3.borrow_mut().remove(&(tab, attr.to_string()));
            },
            |_, _, _| {},
        );
    }
    assert!(attrs
        .borrow()
        .contains(&(30, "zen-pinned-changed".to_string())));
    assert!(!attrs
        .borrow()
        .contains(&(30, "had-zen-pinned-changed".to_string())));
}
