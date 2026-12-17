// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `_migrateV4()` —
// `src/zen/common/sys/ZenUIMigration.sys.mjs:144`
// (Q0924 — size 7): the spelling fix — the value of the
// MISSPELLED key («zen.theme.use-sysyem-colors» — the typo is
// in the ORIGINAL, recorded not fixed) is written to the
// CORRECTED key («zen.theme.use-system-colors»).
// Citation: ZenUIMigration.sys.mjs:144 — the queue row Q0924
// (own line, exact, no range). Siblings (name-only — the B169
// audit lesson): the migration steps `_migrateV2` /
// `_migrateV3` / `_migrateV5` (their own binaries) and the
// `_migrationVersion` accessor pair (its own binaries). Pins
// from probe b180_probe.js T1-T3/P-L/P-T2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::common::ui_migration::migrate_v4;
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the recorded op sequence (is_set, key,
/// value) — the ORDER is observable (Rc — the clones SHARE the
/// one record; the B178 lesson).
type Seq = Rc<RefCell<Vec<(bool, String, bool)>>>;

fn seq() -> Seq {
    Rc::new(RefCell::new(Vec::new()))
}

/// The seam pair — the recorded read (answering the stored
/// value or the default) and the recorded write.
fn host(
    stored: Option<bool>,
    seq: Seq,
) -> (impl FnOnce(&str, bool) -> bool, impl FnOnce(&str, bool)) {
    let s1 = seq.clone();
    let s2 = seq.clone();
    (
        move |k: &str, d: bool| {
            s1.borrow_mut().push((false, k.to_string(), d));
            stored.unwrap_or(d)
        },
        move |k: &str, v: bool| {
            s2.borrow_mut().push((true, k.to_string(), v));
        },
    )
}

/// The IN-TEST reference — the keys built from fragments
/// (structurally distinct from the port's literals — the B174
/// fragment-reference template).
fn ref_migrate_v4(stored: Option<bool>, out: &mut Vec<(String, bool)>) {
    let read_key = format!("zen.theme.use-{}-colors", "sysyem");
    let value = stored.unwrap_or(false);
    out.push((read_key, false)); // the read (default recorded)
    out.push(("zen.theme.use-system-colors".to_string(), value));
}

#[test]
fn unit_true_reads_true_writes() {
    // T1: a stored true READS true and WRITES true to the
    // corrected key.
    let s = seq();
    let (g, st) = host(Some(true), s.clone());
    migrate_v4(g, st);
    assert_eq!(
        s.borrow()[1],
        (true, "zen.theme.use-system-colors".to_string(), true)
    );
}

#[test]
fn unit_unconditional_write() {
    // T3 — the UNCONDITIONAL write (recorded quirk): a MISSING
    // read (the false default) still WRITES false to the
    // corrected key; so does a stored false.
    for stored in [None, Some(false)] {
        let s = seq();
        let (g, st) = host(stored, s.clone());
        migrate_v4(g, st);
        assert_eq!(
            s.borrow()[1],
            (true, "zen.theme.use-system-colors".to_string(), false),
            "stored {:?}",
            stored
        );
    }
}

#[test]
fn unit_typo_key_and_order() {
    // T2 — the read key carries the ORIGINAL typo EXACTLY
    // («sysyem» — the y BEFORE the e; recorded, not fixed) with
    // the false default, and the JS evaluation order holds:
    // the read happens FIRST, the write SECOND.
    let s = seq();
    let (g, st) = host(Some(true), s.clone());
    migrate_v4(g, st);
    let ops = s.borrow();
    assert_eq!(
        ops[0],
        (false, "zen.theme.use-sysyem-colors".to_string(), false)
    );
    assert!(ops[0].1.contains("sysyem"));
    assert!(!ops[0].1.contains("system"));
    // the ORDER: op 0 is the READ (is_set=false), op 1 the WRITE.
    assert!(!ops[0].0);
    assert!(ops[1].0);
}

#[test]
fn unit_corrected_key_distinct() {
    // The WRITE key is the CORRECTED spelling (no typo) and
    // differs from the read key (the fix targets a DIFFERENT
    // address — the typo address is only ever READ).
    let s = seq();
    let (g, st) = host(Some(true), s.clone());
    migrate_v4(g, st);
    let ops = s.borrow();
    assert_eq!(ops[1].1, "zen.theme.use-system-colors");
    assert_ne!(ops[0].1, ops[1].1);
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the
    // fragment-built-key model) across the value matrix; the
    // fragment build reproduces the typo'd key EXACTLY.
    assert_eq!(
        format!("zen.theme.use-{}-colors", "sysyem"),
        "zen.theme.use-sysyem-colors"
    );
    for stored in [Some(true), Some(false), None] {
        let s = seq();
        let (g, st) = host(stored, s.clone());
        migrate_v4(g, st);
        let got: Vec<(String, bool)> = s.borrow().iter().map(|(_, k, v)| (k.clone(), *v)).collect();
        let mut want = Vec::new();
        ref_migrate_v4(stored, &mut want);
        // Both legs compared: the read records its DEFAULT
        // (false), the write carries the stored value.
        assert_eq!(got, want, "stored {:?}", stored);
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations — 2000 recorded ops (get+set pairs,
    // in order), every write BYTE-IDENTICAL.
    let s = seq();
    for _ in 0..1000 {
        let (g, st) = host(Some(true), s.clone());
        migrate_v4(g, st);
    }
    let ops = s.borrow();
    assert_eq!(ops.len(), 2000);
    for i in (0..1000).map(|i| i * 2) {
        assert!(!ops[i].0, "read first at {}", i);
        assert!(ops[i + 1].0, "set second at {}", i + 1);
        assert_eq!(ops[i + 1].2, true);
    }
}

#[test]
fn security_keys_port_owned_bool_surface() {
    // SECURITY: the value surface is BOOL-only (no string can
    // flow through it); both keys are port-owned literals — an
    // injection-shaped key is not even expressible (the port
    // takes no key parameter).
    let s = seq();
    let (g, st) = host(Some(true), s.clone());
    migrate_v4(g, st);
    for (_, k, _) in s.borrow().iter() {
        assert!(k.starts_with("zen.theme.use-"));
        assert!(!k.contains(';') && !k.contains('<') && !k.contains('\n'));
    }
}
