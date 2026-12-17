// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async on_TabUngrouped(event)` —
// `src/zen/folders/ZenFolders.mjs:443` (Q1127): the
// tab-UNGROUP handler (the TRIPLE && guard — the attribute-pair
// swap when all pass; then the UNCONDITIONAL animateUnload
// with the B133 linearization). Family import:
// on_tab_group_create (Q1128 — the attribute-pair exchange;
// the B128 family-pair scheme). Pins from probe b142_probe.js
// P4/P6/P7/P8 (Node v24 host-language reimplementation; NOT
// original-code runs). QUEUE-COLLISION NOTE: a ZenWindowSync
// counterpart exists (Q2162 — name-only per the B138 lesson);
// the citation confirms the ZenFolders row ONLY. Citation:
// ZenFolders.mjs:443 — the queue row Q1127 (exact line, no
// ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::{on_tab_group_create, on_tab_ungrouped};

/// Run the port; the record lands in `log` (guard reads
/// included, in the && SHORT-CIRCUIT order).
fn run(
    detail: u64,
    target: u64,
    pinned: bool,
    grp_attr: bool,
    tab_attr: bool,
    log: &Rc<RefCell<Vec<String>>>,
) {
    let log_p = Rc::clone(log);
    let log_g = Rc::clone(log);
    let log_t = Rc::clone(log);
    let log_s = Rc::clone(log);
    let log_r = Rc::clone(log);
    let log_a = Rc::clone(log);
    on_tab_ungrouped(
        detail,
        target,
        move |t| {
            log_p.borrow_mut().push(format!("pin:{t}"));
            pinned
        },
        move |g, attr| {
            log_g.borrow_mut().push(format!("grpAttr:{g}:{attr}"));
            grp_attr
        },
        move |t, attr| {
            log_t.borrow_mut().push(format!("tabAttr:{t}:{attr}"));
            tab_attr
        },
        move |t, attr, v| {
            log_s.borrow_mut().push(format!("set:{t}:{attr}:{v}"));
        },
        move |t, attr| {
            log_r.borrow_mut().push(format!("rm:{t}:{attr}"));
        },
        move |g, t, b| {
            log_a.borrow_mut().push(format!("anim:{g}:{t}:{b}"));
        },
    );
}

/// Independent reference (ZenFolders.mjs:444-455): the explicit
/// short-circuit formulation — the guard reads happen in the
/// && order (pin, then grpAttr, then tabAttr); the swap fires
/// ONLY when all three pass; the animate runs UNCONDITIONALLY
/// (last — the B133 linearization of the await).
fn reference(
    detail: u64,
    target: u64,
    pinned: bool,
    grp_attr: bool,
    tab_attr: bool,
) -> Vec<String> {
    let mut rec = vec![format!("pin:{detail}")];
    let mut guard = pinned;
    if guard {
        rec.push(format!("grpAttr:{target}:split-view-group"));
        guard = grp_attr;
    }
    if guard {
        rec.push(format!("tabAttr:{detail}:had-zen-pinned-changed"));
        guard = tab_attr;
    }
    if guard {
        rec.push(format!("set:{detail}:zen-pinned-changed:true"));
        rec.push(format!("rm:{detail}:had-zen-pinned-changed"));
    }
    rec.push(format!("anim:{target}:{detail}:true"));
    rec
}

#[test]
fn unit_full_path() {
    // P4a: the triple guard passes -> the attribute swap THEN
    // the animate.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(30, 40, true, true, true, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "pin:30",
            "grpAttr:40:split-view-group",
            "tabAttr:30:had-zen-pinned-changed",
            "set:30:zen-pinned-changed:true",
            "rm:30:had-zen-pinned-changed",
            "anim:40:30:true"
        ]
    );
}

#[test]
fn unit_not_pinned_short_circuit() {
    // P4b: tab.pinned FALSE -> the && SHORT-CIRCUITS (grpAttr/
    // tabAttr NOT read, NO swap) — BUT the animate STILL runs
    // (unconditional).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(30, 40, false, true, true, &log);
    assert_eq!(log.borrow().clone(), vec!["pin:30", "anim:40:30:true"]);
}

#[test]
fn unit_no_group_attr() {
    // The group attribute FALSE -> NO tabAttr read, NO swap;
    // the animate still runs.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(30, 40, true, false, true, &log);
    assert_eq!(
        log.borrow().clone(),
        vec!["pin:30", "grpAttr:40:split-view-group", "anim:40:30:true"]
    );
}

#[test]
fn unit_no_tab_attr() {
    // P4c: the tab attribute FALSE -> NO swap; the animate
    // still runs.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(30, 40, true, true, false, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "pin:30",
            "grpAttr:40:split-view-group",
            "tabAttr:30:had-zen-pinned-changed",
            "anim:40:30:true"
        ]
    );
}

#[test]
fn unit_literals_verbatim() {
    // P4d: the VERBATIM attribute names.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(30, 40, true, true, true, &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"grpAttr:40:split-view-group".to_string()));
    assert!(rec.contains(&"tabAttr:30:had-zen-pinned-changed".to_string()));
    assert!(rec.contains(&"set:30:zen-pinned-changed:true".to_string()));
    assert!(rec.contains(&"rm:30:had-zen-pinned-changed".to_string()));
}

#[test]
fn unit_animate_last_unconditional() {
    // P4e: the animate runs LAST and UNCONDITIONALLY (every
    // guard side).
    for (pinned, grp, tab) in [
        (false, false, false),
        (true, false, false),
        (true, true, false),
    ] {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(30, 40, pinned, grp, tab, &log);
        let rec = log.borrow().clone();
        assert_eq!(
            rec.last().expect("non-empty"),
            &format!("anim:40:30:true"),
            "guard=({pinned},{grp},{tab})"
        );
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The full guard matrix against the independent
    // reference (the && short-circuit order pinned).
    for pinned in [false, true] {
        for grp_attr in [false, true] {
            for tab_attr in [false, true] {
                let log = Rc::new(RefCell::new(Vec::new()));
                run(30, 40, pinned, grp_attr, tab_attr, &log);
                assert_eq!(
                    log.borrow().clone(),
                    reference(30, 40, pinned, grp_attr, tab_attr),
                    "pinned={pinned} grp={grp_attr} tab={tab_attr}"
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
        run(30, 40, true, true, true, &log);
        assert_eq!(
            log.borrow().clone(),
            reference(30, 40, true, true, true),
            "i={i}"
        );
    }
}

#[test]
fn security_handles_opaque_literal_fixed() {
    // P7a/P7b: the detail/target handles are OPAQUE (u64::MAX
    // travels verbatim); the attribute names are FIXED
    // literals (the port owns them).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(u64::MAX, u64::MAX, true, true, true, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            format!("pin:{}", u64::MAX),
            format!("grpAttr:{}:split-view-group", u64::MAX),
            format!("tabAttr:{}:had-zen-pinned-changed", u64::MAX),
            format!("set:{}:zen-pinned-changed:true", u64::MAX),
            format!("rm:{}:had-zen-pinned-changed", u64::MAX),
            format!("anim:{}:{}:true", u64::MAX, u64::MAX)
        ]
    );
}

#[test]
fn family_link_group_create_attribute_round_trip() {
    // P8a: the attribute-pair exchange with on_tab_group_create
    // (Q1128). A tab carrying "zen-pinned-changed" passes
    // through a pinned group CREATE (Q1128 swaps it to
    // "had-zen-pinned-changed"); a LATER ungroup (this port)
    // consumes "had-zen-pinned-changed" and restores
    // "zen-pinned-changed" — the round-trip completes. A
    // shared attribute store wires the real ports together.
    use std::collections::HashSet;
    let attrs: Rc<RefCell<HashSet<(u64, String)>>> = Rc::new(RefCell::new(HashSet::new()));
    attrs
        .borrow_mut()
        .insert((30, "zen-pinned-changed".to_string()));

    // STEP 1: Q1128 on_tab_group_create (pinned group, tab 30).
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
    // after Q1128: the mark flipped to "had-zen-pinned-changed".
    assert!(!attrs
        .borrow()
        .contains(&(30, "zen-pinned-changed".to_string())));
    assert!(attrs
        .borrow()
        .contains(&(30, "had-zen-pinned-changed".to_string())));

    // STEP 2: Q1127 on_tab_ungrouped (this port consumes the
    // mark).
    {
        let a = Rc::clone(&attrs);
        let a2 = Rc::clone(&attrs);
        let a3 = Rc::clone(&attrs);
        on_tab_ungrouped(
            30,          // detail (tab)
            40,          // target (group)
            |_| true,    // tab.pinned
            |_, _| true, // group.hasAttribute("split-view-group")
            move |tab, attr| a.borrow().contains(&(tab, attr.to_string())),
            move |tab, attr, _v| {
                a2.borrow_mut().insert((tab, attr.to_string()));
            },
            move |tab, attr| {
                a3.borrow_mut().remove(&(tab, attr.to_string()));
            },
            |_, _, _| {}, // animate_unload (no-op here)
        );
    }
    // after Q1127: the round-trip restored "zen-pinned-changed".
    assert!(attrs
        .borrow()
        .contains(&(30, "zen-pinned-changed".to_string())));
    assert!(!attrs
        .borrow()
        .contains(&(30, "had-zen-pinned-changed".to_string())));
}
