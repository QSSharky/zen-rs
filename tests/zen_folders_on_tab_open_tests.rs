// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_TabOpen(event)` —
// `src/zen/folders/ZenFolders.mjs:428` (Q1126): the tab-OPEN
// handler (the `!group?.isZenFolder || tab.pinned` guard — the
// absent group short-circuits; then the pref gate
// "zen.folders.owned-tabs-in-folder" → pinTab THEN addTabs).
// Family import: on_tab_group_create (Q1128 — the sibling
// synchronous handler; the B128 family-pair scheme). Pins from
// probe b142_probe.js P3/P6/P7/P8 (Node v24 host-language
// reimplementation; NOT original-code runs). QUEUE-COLLISION
// NOTE: on_TabOpen has a ZenWindowSync counterpart (Q2143 —
// name-only per the B138 lesson); the citation confirms the
// ZenFolders row ONLY. Citation: ZenFolders.mjs:428 — the
// queue row Q1126 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::{on_tab_group_create, on_tab_open};

/// Run the port; the record lands in `log`.
fn run(
    target: u64,
    group: Option<u64>,
    is_zen: Option<bool>,
    pinned: bool,
    pref: bool,
    log: &Rc<RefCell<Vec<String>>>,
) {
    let log_g = Rc::clone(log);
    let log_p = Rc::clone(log);
    let log_pref = Rc::clone(log);
    let log_pin = Rc::clone(log);
    let log_add = Rc::clone(log);
    on_tab_open(
        target,
        move |_| group,
        move |g| {
            log_g.borrow_mut().push(format!("isZen:{g}"));
            is_zen
        },
        move |t| {
            log_p.borrow_mut().push(format!("pinned:{t}"));
            pinned
        },
        move |name| {
            log_pref.borrow_mut().push(format!("pref:{name}"));
            pref
        },
        move |t| {
            log_pin.borrow_mut().push(format!("pinTab:{t}"));
        },
        move |g, tabs| {
            log_add.borrow_mut().push(format!("addTabs:{g}:{tabs:?}"));
        },
    );
}

/// Independent reference (ZenFolders.mjs:429-440): the
/// guard-then-pref formulation with the && / || SHORT-CIRCUIT
/// order — the absent group returns before ANY read; the
/// non-folder group returns before the pinned read; the pinned
/// tab returns before the pref read.
fn reference(
    target: u64,
    group: Option<u64>,
    is_zen: Option<bool>,
    pinned: bool,
    pref: bool,
) -> Vec<String> {
    let mut rec = Vec::new();
    let group = match group {
        Some(g) => g,
        None => return rec, // absent group: NO isZen read
    };
    rec.push(format!("isZen:{group}"));
    if is_zen != Some(true) {
        return rec; // short-circuit: pinned NOT read
    }
    rec.push(format!("pinned:{target}"));
    if pinned {
        return rec;
    }
    rec.push("pref:zen.folders.owned-tabs-in-folder".to_string());
    if pref {
        rec.push(format!("pinTab:{target}"));
        rec.push(format!("addTabs:{group}:[{target}]"));
    }
    rec
}

#[test]
fn unit_full_path() {
    // P3a/P3f: folder + unpinned + pref -> pinTab THEN addTabs.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(9, Some(20), Some(true), false, true, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "isZen:20",
            "pinned:9",
            "pref:zen.folders.owned-tabs-in-folder",
            "pinTab:9",
            "addTabs:20:[9]"
        ]
    );
}

#[test]
fn unit_no_group_guard() {
    // P3b: the absent group -> guard RETURN; the pref is NOT
    // read (and neither is isZen — the optional chain yields
    // undefined before any seam).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(9, None, Some(true), false, true, &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_not_folder_guard() {
    // P3c: a non-folder group -> RETURN before the pinned read
    // (the || short-circuits).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(9, Some(20), Some(false), false, true, &log);
    assert_eq!(log.borrow().clone(), vec!["isZen:20"]);
}

#[test]
fn unit_pinned_guard() {
    // P4: the pinned tab -> RETURN before the pref read.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(9, Some(20), Some(true), true, true, &log);
    assert_eq!(log.borrow().clone(), vec!["isZen:20", "pinned:9"]);
}

#[test]
fn unit_pref_false_no_effects() {
    // P3e: the pref FALSE -> NO pinTab/addTabs.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(9, Some(20), Some(true), false, false, &log);
    let rec = log.borrow().clone();
    assert!(!rec.iter().any(|e| e.starts_with("pinTab")));
    assert!(!rec.iter().any(|e| e.starts_with("addTabs")));
    assert!(rec.contains(&"pref:zen.folders.owned-tabs-in-folder".to_string()));
}

#[test]
fn unit_pref_name_verbatim() {
    // P3f: the VERBATIM pref name — the seam receives EXACTLY
    // "zen.folders.owned-tabs-in-folder".
    let log = Rc::new(RefCell::new(Vec::new()));
    run(9, Some(20), Some(true), false, true, &log);
    assert!(log
        .borrow()
        .contains(&"pref:zen.folders.owned-tabs-in-folder".to_string()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The group × isZen × pinned × pref matrix against the
    // independent reference.
    for group in [None, Some(20_u64)] {
        for is_zen in [Some(true), Some(false), None] {
            for pinned in [false, true] {
                for pref in [false, true] {
                    let log = Rc::new(RefCell::new(Vec::new()));
                    run(9, group, is_zen, pinned, pref, &log);
                    assert_eq!(
                        log.borrow().clone(),
                        reference(9, group, is_zen, pinned, pref),
                        "group={group:?} is_zen={is_zen:?} pinned={pinned} pref={pref}"
                    );
                }
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P6: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(9, Some(20), Some(true), false, true, &log);
        assert_eq!(
            log.borrow().clone(),
            vec![
                "isZen:20",
                "pinned:9",
                "pref:zen.folders.owned-tabs-in-folder",
                "pinTab:9",
                "addTabs:20:[9]"
            ],
            "i={i}"
        );
    }
}

#[test]
fn security_handles_opaque_literal_fixed() {
    // P7a/P7b: the target/group handles are OPAQUE (u64::MAX
    // travels verbatim); the pref name is a FIXED literal.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(u64::MAX, Some(u64::MAX), Some(true), false, true, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            format!("isZen:{}", u64::MAX),
            format!("pinned:{}", u64::MAX),
            "pref:zen.folders.owned-tabs-in-folder".to_string(),
            format!("pinTab:{}", u64::MAX),
            format!("addTabs:{}:[{}]", u64::MAX, u64::MAX)
        ]
    );
}

#[test]
fn family_link_group_create_sibling() {
    // P8a: the sibling on_tab_group_create (Q1128) is the SAME
    // synchronous-handler shape (a pinned guard + per-tab
    // effects). Both ports coexist; both read a "pinned"
    // guard. The traces differ (this port: pref-gated pinTab/
    // addTabs; the sibling: attribute swap).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(9, Some(20), Some(true), false, true, &log);
    let log_t = Rc::clone(&log);
    let log_p = Rc::clone(&log);
    let log_has = Rc::clone(&log);
    let log_rm = Rc::clone(&log);
    let log_s = Rc::clone(&log);
    on_tab_group_create(
        40, // event_target (group)
        move |_| {
            log_t.borrow_mut().push("readTabs".to_string());
            vec![30]
        },
        move |g| {
            log_p.borrow_mut().push(format!("pinned:{g}"));
            true // group.pinned
        },
        move |tab, attr| {
            log_has.borrow_mut().push(format!("has:{tab}:{attr}"));
            true // the tab carries "zen-pinned-changed"
        },
        move |tab, attr| {
            log_rm.borrow_mut().push(format!("rm:{tab}:{attr}"));
        },
        move |tab, attr, v| {
            log_s.borrow_mut().push(format!("set:{tab}:{attr}:{v}"));
        },
    );
    let rec = log.borrow().clone();
    // the on_tab_open half:
    assert_eq!(rec[0], "isZen:20");
    // the on_tab_group_create half:
    assert_eq!(rec[5], "readTabs");
    assert_eq!(rec[6], "pinned:40");
    assert_eq!(rec[7], "has:30:zen-pinned-changed");
    assert_eq!(rec[8], "rm:30:zen-pinned-changed");
    assert_eq!(rec[9], "set:30:had-zen-pinned-changed:true");
}
