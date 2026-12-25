// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `checkForModChanges()` —
// `src/zen/mods/ZenMods.mjs:661` (Q2038 — size 19): the getMods +
// Object.entries walk (the falsy-guard continue) + the per-entry
// try/catch (the exists leg; installMod NEVER throws — the
// internal catch owns every failure) + the UNCONDITIONAL trigger
// tail. Citation: ZenMods.mjs:661 — the queue row Q2038 (own
// line, exact, no range). Pins from probe b202_probe.js P4 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::mods::check_for_mod_changes;
use std::cell::RefCell;

type Entry = (String, Option<u64>);
type ExistsFact = (String, Result<bool, String>);

fn run_check(
    order: &RefCell<Vec<String>>,
    handle: u64,
    entries_spec: Vec<Entry>,
    exists_facts: Vec<ExistsFact>,
) {
    check_for_mod_changes(
        move || {
            order.borrow_mut().push("get_mods".to_string());
            handle
        },
        move |_| {
            order.borrow_mut().push("entries".to_string());
            entries_spec.clone()
        },
        move |id: &str| {
            order.borrow_mut().push(format!("folder:{id}"));
            format!("/chrome/zen-themes/{id}")
        },
        move |path: &str| {
            order.borrow_mut().push(format!("exists:{path}"));
            let found = exists_facts
                .iter()
                .find(|(p, _)| p == path)
                .map(|(_, v)| v.clone());
            found.expect("the exists fact is wired for the queried path")
        },
        move |h: u64| {
            order.borrow_mut().push(format!("install:{h}"));
        },
        move |template: &str, detail: String| {
            order
                .borrow_mut()
                .push(format!("error:{template}|{detail}"));
        },
        move || {
            order.borrow_mut().push("trigger".to_string());
        },
    );
}

fn reference_check(
    order: &RefCell<Vec<String>>,
    entries_spec: &[Entry],
    exists_facts: &[ExistsFact],
) {
    // Independent test reference for the original body
    // (ZenMods.mjs:661-679): getMods -> the entries walk (the
    // falsy guard continues WITHOUT legs) -> the per-entry
    // folder + exists (Err -> the catch logs the VERBATIM
    // template + the detail) -> the UNCONDITIONAL trigger.
    order.borrow_mut().push("get_mods".to_string());
    order.borrow_mut().push("entries".to_string());
    for (mod_id, mod_entry) in entries_spec {
        let entry_handle = match mod_entry {
            Some(h) => *h,
            None => continue,
        };
        let folder = format!("/chrome/zen-themes/{mod_id}");
        order.borrow_mut().push(format!("folder:{mod_id}"));
        order.borrow_mut().push(format!("exists:{folder}"));
        let fact = exists_facts
            .iter()
            .find(|(p, _)| p == &folder)
            .map(|(_, v)| v.clone())
            .expect("the exists fact is wired for the queried path");
        match fact {
            Ok(true) => {}
            Ok(false) => order.borrow_mut().push(format!("install:{entry_handle}")),
            Err(detail) => order.borrow_mut().push(format!(
                "error:[ZenMods]: Error checking for mod changes|{detail}"
            )),
        }
    }
    order.borrow_mut().push("trigger".to_string());
}

fn fact(path: &str, value: Result<bool, String>) -> ExistsFact {
    (format!("/chrome/zen-themes/{path}"), value)
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (the five
    // probe P4 scenarios).
    let cases: Vec<(u64, Vec<Entry>, Vec<ExistsFact>)> = vec![
        (7, vec![], vec![]),
        (7, vec![("mod-a".into(), None)], vec![]),
        (
            7,
            vec![("mod-a".into(), Some(7))],
            vec![fact("mod-a", Ok(true))],
        ),
        (
            7,
            vec![("mod-a".into(), Some(7))],
            vec![fact("mod-a", Ok(false))],
        ),
        (
            7,
            vec![("mod-a".into(), Some(7))],
            vec![fact("mod-a", Err("EEXISTS".to_string()))],
        ),
    ];
    for (handle, entries_spec, exists_facts) in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_check(&port, handle, entries_spec.clone(), exists_facts.clone());
        reference_check(&reference, &entries_spec, &exists_facts);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn empty_entries() {
    // The empty map: get_mods + entries + trigger — 3 legs
    // (probe P4 «empty»).
    let order = RefCell::new(Vec::new());
    run_check(&order, 7, vec![], vec![]);
    assert_eq!(
        *order.borrow(),
        vec![
            "get_mods".to_string(),
            "entries".to_string(),
            "trigger".to_string(),
        ]
    );
}

#[test]
fn falsy_entry_continue() {
    // The falsy guard: a null entry continues WITHOUT the
    // folder/exists legs (probe P4 «falsy» — 3 legs).
    let order = RefCell::new(Vec::new());
    run_check(&order, 7, vec![("mod-a".into(), None)], vec![]);
    assert_eq!(
        *order.borrow(),
        vec![
            "get_mods".to_string(),
            "entries".to_string(),
            "trigger".to_string(),
        ]
    );
}

#[test]
fn present_entry_no_install() {
    // The present entry (exists OK-true): NO install leg — 5 legs
    // (probe P4 «present»).
    let order = RefCell::new(Vec::new());
    run_check(
        &order,
        7,
        vec![("mod-a".into(), Some(7))],
        vec![fact("mod-a", Ok(true))],
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "get_mods".to_string(),
            "entries".to_string(),
            "folder:mod-a".to_string(),
            "exists:/chrome/zen-themes/mod-a".to_string(),
            "trigger".to_string(),
        ]
    );
}

#[test]
fn absent_entry_installs() {
    // The absent entry (exists OK-false): the install leg carries
    // the entry handle — 6 legs (probe P4 «absent»).
    let order = RefCell::new(Vec::new());
    run_check(
        &order,
        7,
        vec![("mod-a".into(), Some(7))],
        vec![fact("mod-a", Ok(false))],
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 6);
    assert_eq!(legs[4], "install:7");
    assert_eq!(legs[5], "trigger");
}

#[test]
fn throw_logs_error() {
    // The throwing exists leg: the catch arm logs the VERBATIM
    // template + the detail; NO install leg (probe P4
    // «throwing»).
    let order = RefCell::new(Vec::new());
    run_check(
        &order,
        7,
        vec![("mod-a".into(), Some(7))],
        vec![fact("mod-a", Err("EEXISTS".to_string()))],
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 6);
    assert_eq!(
        legs[4],
        "error:[ZenMods]: Error checking for mod changes|EEXISTS"
    );
    assert_eq!(legs[5], "trigger");
}

#[test]
fn trigger_unconditional() {
    // The trigger fires UNCONDITIONALLY — last leg in EVERY
    // scenario (probe P4 all-scenarios witness).
    let scenarios: Vec<(Vec<Entry>, Vec<ExistsFact>)> = vec![
        (vec![], vec![]),
        (vec![("m".into(), None)], vec![]),
        (vec![("m".into(), Some(1))], vec![fact("m", Ok(false))]),
        (
            vec![("m".into(), Some(1))],
            vec![fact("m", Err("E".into()))],
        ),
    ];
    for (entries_spec, exists_facts) in scenarios {
        let order = RefCell::new(Vec::new());
        run_check(&order, 1, entries_spec, exists_facts);
        let legs = order.borrow();
        assert_eq!(legs.last().map(String::as_str), Some("trigger"));
    }
}

#[test]
fn insertion_order_witness() {
    // The entries seam delivers the ORDERED slice — the folder
    // legs preserve the insertion order (probe P4 order witness;
    // the kbs Object.entries precedent).
    let order = RefCell::new(Vec::new());
    run_check(
        &order,
        9,
        vec![
            ("zeta".into(), Some(1)),
            ("alpha".into(), Some(2)),
            ("mid".into(), Some(3)),
        ],
        vec![
            fact("zeta", Ok(true)),
            fact("alpha", Ok(true)),
            fact("mid", Ok(true)),
        ],
    );
    let legs = order.borrow();
    assert_eq!(legs[2], "folder:zeta");
    assert_eq!(legs[4], "folder:alpha");
    assert_eq!(legs[6], "folder:mid");
}

#[test]
fn literal_leg_counts() {
    // The counts: 3 (empty / falsy) / 5 (present) / 6 (absent /
    // throwing) — probe P4 leg-count witnesses.
    let empty = RefCell::new(Vec::new());
    run_check(&empty, 7, vec![], vec![]);
    assert_eq!(empty.borrow().len(), 3);
    let present = RefCell::new(Vec::new());
    run_check(
        &present,
        7,
        vec![("m".into(), Some(1))],
        vec![fact("m", Ok(true))],
    );
    assert_eq!(present.borrow().len(), 5);
    let absent = RefCell::new(Vec::new());
    run_check(
        &absent,
        7,
        vec![("m".into(), Some(1))],
        vec![fact("m", Ok(false))],
    );
    assert_eq!(absent.borrow().len(), 6);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the leg count stable per scenario
    // (no drift).
    for i in 0..1000u64 {
        let (entries_spec, exists_facts, expect) = if i % 2 == 0 {
            (
                vec![("m".into(), Some(i))],
                vec![fact("m", Ok(true))],
                5usize,
            )
        } else {
            (vec![("m".into(), None)], vec![], 3usize)
        };
        let order = RefCell::new(Vec::new());
        run_check(&order, i, entries_spec, exists_facts);
        assert_eq!(order.borrow().len(), expect, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX entry handle + a 4096-char mod_id — the extremes
    // flow verbatim.
    let long = "z".repeat(4096);
    let order = RefCell::new(Vec::new());
    run_check(
        &order,
        u64::MAX,
        vec![(long.clone(), Some(u64::MAX))],
        vec![(format!("/chrome/zen-themes/{long}"), Ok(false))],
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 6);
    assert_eq!(legs[2], format!("folder:{long}"));
    assert_eq!(legs[4], format!("install:{}", u64::MAX));
}
