// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `_migrateV9()` —
// `src/zen/common/sys/ZenUIMigration.sys.mjs:220`
// (Q0929 — size 15): the glance migration — the kept-table loop
// seeds the activation-method «alt» when absent; the
// enabled=false gate OVERWRITES it «none» (the SAME key twice —
// last wins); BOTH glance prefs are CLEARED unconditionally.
// Citation: ZenUIMigration.sys.mjs:220 — the queue row Q0929
// (own line, exact, no range). Siblings (name-only — the B169
// audit lesson): the migration steps `_migrateV2`..`_migrateV8`
// (their own binaries) and the `_migrationVersion` accessor pair
// (its own binaries). Pins from probe b181_probe.js K1-K5/P-L/
// P-T2 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::common::ui_migration::migrate_v9;
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the recorded ops (0 = has, 2 = getBool,
/// 3 = clear), the setString writes, and the getBool default
/// arguments. Rc — the clones SHARE the one record (the B178
/// lesson).
pub struct Rec {
    ops: RefCell<Vec<(u8, String)>>,
    sets: RefCell<Vec<(String, String)>>,
    defaults: RefCell<Vec<bool>>,
}

type Shared = Rc<Rec>;

fn rec() -> Shared {
    Rc::new(Rec {
        ops: RefCell::new(Vec::new()),
        sets: RefCell::new(Vec::new()),
        defaults: RefCell::new(Vec::new()),
    })
}

/// The seam quad — has/getBool answering the injected flags,
/// the writes and clears recorded.
fn host(
    kept_present: bool,
    enabled: bool,
    rec: Shared,
) -> (
    impl Fn(&str) -> bool,
    impl Fn(&str, &str),
    impl FnOnce(&str, bool) -> bool,
    impl Fn(&str),
) {
    let r1 = rec.clone();
    let r2 = rec.clone();
    let r3 = rec.clone();
    let r4 = rec.clone();
    (
        move |k: &str| {
            r1.ops.borrow_mut().push((0, k.to_string()));
            kept_present
        },
        move |k: &str, v: &str| {
            r2.sets.borrow_mut().push((k.to_string(), v.to_string()));
        },
        move |k: &str, d: bool| {
            r3.ops.borrow_mut().push((2, k.to_string()));
            r3.defaults.borrow_mut().push(d);
            enabled
        },
        move |k: &str| {
            r4.ops.borrow_mut().push((3, k.to_string()));
        },
    )
}

/// The invocation helper — destructures the host quad.
fn run(kept_present: bool, enabled: bool, rec: Shared) {
    let (h, s, g, c) = host(kept_present, enabled, rec);
    migrate_v9(h, s, g, c);
}

/// The IN-TEST reference — the kept key built from fragments
/// (structurally distinct from the port's literal — the B174
/// fragment-reference template); models the setString side
/// only (the clears are pinned separately).
fn ref_migrate_v9(kept_present: bool, enabled: bool, out: &mut Vec<(String, String)>) {
    let method_key = format!("zen.glance.{}-method", "activation");
    if !kept_present {
        out.push((method_key.clone(), "alt".to_string()));
    }
    if !enabled {
        out.push((method_key, "none".to_string()));
    }
}

#[test]
fn unit_absent_entry_sets_alt() {
    // K1: the absent kept entry (has=false) seeds «alt»; the
    // enabled default (true) → NO «none»; BOTH clears happen;
    // the enabled read carries the default true.
    let r = rec();
    run(false, true, r.clone());
    assert_eq!(
        *r.sets.borrow(),
        vec![(
            "zen.glance.activation-method".to_string(),
            "alt".to_string()
        )]
    );
    assert_eq!(*r.defaults.borrow(), vec![true]);
    let clears: Vec<String> = r
        .ops
        .borrow()
        .iter()
        .filter(|op| op.0 == 3)
        .map(|op| op.1.clone())
        .collect();
    assert_eq!(clears.len(), 2);
}

#[test]
fn unit_present_entry_silent() {
    // K2: the PRESENT kept entry (has=true) → NO «alt» seed;
    // the enabled default → NO «none»; the clears STILL happen.
    let r = rec();
    run(true, true, r.clone());
    assert!(r.sets.borrow().is_empty());
    let clears: Vec<String> = r
        .ops
        .borrow()
        .iter()
        .filter(|op| op.0 == 3)
        .map(|op| op.1.clone())
        .collect();
    assert_eq!(clears.len(), 2);
}

#[test]
fn unit_enabled_false_alt_then_none() {
    // K3 — the INTERACTION quirk (recorded): enabled=false
    // OVERWRITES the seed — the SAME key is written TWICE
    // («alt» then «none»; last wins: «none»).
    let r = rec();
    run(false, false, r.clone());
    assert_eq!(
        *r.sets.borrow(),
        vec![
            (
                "zen.glance.activation-method".to_string(),
                "alt".to_string()
            ),
            (
                "zen.glance.activation-method".to_string(),
                "none".to_string()
            ),
        ]
    );
}

#[test]
fn unit_clear_order() {
    // K4: the clears are UNCONDITIONAL and ORDERED — glance.
    // enabled FIRST, little-window.enabled SECOND.
    let r = rec();
    run(true, true, r.clone());
    let clears: Vec<String> = r
        .ops
        .borrow()
        .iter()
        .filter(|op| op.0 == 3)
        .map(|op| op.1.clone())
        .collect();
    assert_eq!(
        clears,
        vec![
            "zen.glance.enabled".to_string(),
            "zen.little-window.enabled".to_string()
        ]
    );
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the
    // fragment-built-key model) across the kept×enabled
    // matrix; the fragment build reproduces the literal
    // EXACTLY.
    assert_eq!(
        format!("zen.glance.{}-method", "activation"),
        "zen.glance.activation-method"
    );
    for kept_present in [true, false] {
        for enabled in [true, false] {
            let r = rec();
            run(kept_present, enabled, r.clone());
            let mut want = Vec::new();
            ref_migrate_v9(kept_present, enabled, &mut want);
            assert_eq!(*r.sets.borrow(), want, "{} {}", kept_present, enabled);
        }
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations on the fixed answer (absent +
    // enabled) — 1000 BYTE-IDENTICAL «alt» seeds (the port is
    // stateless; each invocation answers from its own seams).
    let r = rec();
    for _ in 0..1000 {
        run(false, true, r.clone());
    }
    assert_eq!(r.sets.borrow().len(), 1000);
    assert!(r.sets.borrow().iter().all(|t| *t
        == (
            "zen.glance.activation-method".to_string(),
            "alt".to_string()
        )));
}

#[test]
fn security_keys_port_owned_values_port_owned() {
    // SECURITY: the port takes NO key/value parameter — every
    // address is a port-owned literal (the kept key, the
    // enabled key, the little-window key) and every written
    // value is a port-owned literal («alt»/«none»); the only
    // injected answers are bools. No injection surface, no
    // panic.
    let r = rec();
    run(false, false, r.clone());
    for (_, k) in r.ops.borrow().iter() {
        assert!(k.starts_with("zen."));
        assert!(!k.contains(';') && !k.contains('<') && !k.contains('\n'));
    }
    for (_, v) in r.sets.borrow().iter() {
        assert!(v == "alt" || v == "none");
    }
}
