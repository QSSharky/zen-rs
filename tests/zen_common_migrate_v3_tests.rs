// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `_migrateV3()` —
// `src/zen/common/sys/ZenUIMigration.sys.mjs:134`
// (Q0923 — size 9): the accent-color gate — when the stored
// value starts with «system» the SAME key is rewritten to
// «AccentColor».
// Citation: ZenUIMigration.sys.mjs:134 — the queue row Q0923
// (own line, exact, no range). Siblings (name-only — the B169
// audit lesson): the migration steps `_migrateV2` /
// `_migrateV4` / `_migrateV5` (their own binaries) and the
// `_migrationVersion` accessor pair (its own binaries). Pins
// from probe b180_probe.js S1-S4/P-L/P-T2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::common::ui_migration::migrate_v3;
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the recorded reads and writes (Rc — the
/// clones SHARE the one record; the B178 lesson).
pub struct Rec {
    reads: RefCell<Vec<(String, String)>>,
    writes: RefCell<Vec<(String, String)>>,
}

type Shared = Rc<Rec>;

fn rec() -> Shared {
    Rc::new(Rec {
        reads: RefCell::new(Vec::new()),
        writes: RefCell::new(Vec::new()),
    })
}

/// The seam pair — the recorded read (key, default) answering
/// the stored value (or the default on miss — the JS
/// getStringPref contract) and the recorded write.
fn host(
    stored: Option<String>,
    rec: Shared,
) -> (impl FnOnce(&str, &str) -> String, impl FnOnce(&str, &str)) {
    let r1 = rec.clone();
    let r2 = rec.clone();
    (
        move |k: &str, d: &str| {
            r1.reads.borrow_mut().push((k.to_string(), d.to_string()));
            match &stored {
                Some(v) => v.clone(),
                None => d.to_string(),
            }
        },
        move |k: &str, v: &str| {
            r2.writes.borrow_mut().push((k.to_string(), v.to_string()));
        },
    )
}

/// The IN-TEST reference — the key built from TWO fragments
/// (structurally distinct from the port's literal — the B174
/// fragment-reference template).
fn ref_migrate_v3(stored: Option<&str>, out: &mut Vec<(String, String)>) {
    let value = stored.unwrap_or("");
    if value.starts_with("system") {
        out.push((
            format!("{}.{}", "zen.theme", "accent-color"),
            "AccentColor".to_string(),
        ));
    }
}

#[test]
fn unit_system_fires_write() {
    // S1: the stored «system» fires EXACTLY ONE write — the
    // SAME key rewritten to «AccentColor».
    let r = rec();
    let (g, s) = host(Some("system".to_string()), r.clone());
    migrate_v3(g, s);
    assert_eq!(
        *r.writes.borrow(),
        vec![(
            "zen.theme.accent-color".to_string(),
            "AccentColor".to_string()
        )]
    );
}

#[test]
fn unit_prefix_not_equality() {
    // S2 — the startsWith PREFIX quirk (recorded, not fixed):
    // «systemAccent» FIRES; «xsystem» (prefix miss) and
    // «System» (case) stay SILENT.
    let r1 = rec();
    let (g1, s1) = host(Some("systemAccent".to_string()), r1.clone());
    migrate_v3(g1, s1);
    assert_eq!(r1.writes.borrow().len(), 1);

    for v in ["xsystem", "System", "SYSTEM"] {
        let r = rec();
        let (g, s) = host(Some(v.to_string()), r.clone());
        migrate_v3(g, s);
        assert!(r.writes.borrow().is_empty(), "value {}", v);
    }
}

#[test]
fn unit_silent_values() {
    // S3/S4: non-system values and a MISSING key (the empty
    // default) stay SILENT — read-only.
    for v in [Some("custom".to_string()), Some(String::new()), None] {
        let r = rec();
        let (g, s) = host(v.clone(), r.clone());
        migrate_v3(g, s);
        assert!(r.writes.borrow().is_empty(), "stored {:?}", v);
        assert_eq!(r.reads.borrow().len(), 1);
    }
}

#[test]
fn unit_read_literals_recorded() {
    // S1 read-side: the read seam receives the DOTTED key
    // VERBATIM (dots NOT underscores) and the EMPTY-STRING
    // default (the JS literal "").
    let r = rec();
    let (g, s) = host(Some("custom".to_string()), r.clone());
    migrate_v3(g, s);
    assert_eq!(
        *r.reads.borrow(),
        vec![("zen.theme.accent-color".to_string(), String::new())]
    );
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the
    // fragment-built-key model) across the matrix; the fragment
    // build reproduces the literal EXACTLY.
    assert_eq!(
        format!("{}.{}", "zen.theme", "accent-color"),
        "zen.theme.accent-color"
    );
    let cases: Vec<Option<&str>> = vec![
        Some("system"),
        Some("systemAccent"),
        Some("custom"),
        Some(""),
        Some("System"),
        None,
    ];
    for stored in cases {
        let r = rec();
        let (g, s) = host(stored.map(|v| v.to_string()), r.clone());
        migrate_v3(g, s);
        let mut want = Vec::new();
        ref_migrate_v3(stored, &mut want);
        assert_eq!(*r.writes.borrow(), want, "stored {:?}", stored);
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations on the fixed «system» answer —
    // 1000 reads + 1000 BYTE-IDENTICAL writes (the port is
    // stateless; each invocation answers from its own seam).
    let r = rec();
    for _ in 0..1000 {
        let (g, s) = host(Some("system".to_string()), r.clone());
        migrate_v3(g, s);
    }
    assert_eq!(r.reads.borrow().len(), 1000);
    let writes = r.writes.borrow();
    assert_eq!(writes.len(), 1000);
    assert!(writes.iter().all(|t| *t
        == (
            "zen.theme.accent-color".to_string(),
            "AccentColor".to_string()
        )));
}

#[test]
fn security_write_value_port_owned() {
    // SECURITY: the written VALUE is the port-owned literal
    // «AccentColor» — an injection-shaped READ value that
    // passes the prefix gate («system; rm -rf /») NEVER flows
    // into the write. No string escape, no panic.
    let r = rec();
    let (g, s) = host(Some("system; rm -rf /".to_string()), r.clone());
    migrate_v3(g, s);
    assert_eq!(
        *r.writes.borrow(),
        vec![(
            "zen.theme.accent-color".to_string(),
            "AccentColor".to_string()
        )]
    );
}
