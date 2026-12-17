// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `_migrateV5()` —
// `src/zen/common/sys/ZenUIMigration.sys.mjs:152`
// (Q0925 — size 3): the closed write —
// setBoolPref("zen.site-data-panel.show-callout", true).
// Citation: ZenUIMigration.sys.mjs:152 — the queue row Q0925
// (own line, exact, no range). Siblings (name-only — the B169
// audit lesson): the migration steps `_migrateV2` /
// `_migrateV3` / `_migrateV4` (their own binaries — the family
// distinctness pin below uses the full-path sibling calls) and
// the `_migrationVersion` accessor pair (its own binaries).
// Pins from probe b180_probe.js C1-C2/P-L/P-T2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::common::ui_migration::migrate_v5;
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the recorded writes (Rc — the clones SHARE
/// the one record; the B178 lesson).
type Rec = Rc<RefCell<Vec<(String, bool)>>>;

fn rec() -> Rec {
    Rc::new(RefCell::new(Vec::new()))
}

/// The seam — records (key, value) writes.
fn seam(r: Rec) -> impl FnOnce(&str, bool) {
    move |k: &str, v: bool| r.borrow_mut().push((k.to_string(), v))
}

/// The IN-TEST reference — the key built from fragments
/// (structurally distinct from the port's literal — the B174
/// fragment-reference template).
fn ref_migrate_v5(out: &mut Vec<(String, bool)>) {
    out.push((
        format!("zen.{}-panel.{}", "site-data", "show-callout"),
        true,
    ));
}

#[test]
fn unit_exactly_one_write() {
    // C1: EXACTLY ONE seam call per invocation — no double
    // write, no zero write.
    let r = rec();
    migrate_v5(seam(r.clone()));
    assert_eq!(r.borrow().len(), 1);
}

#[test]
fn unit_literal_verbatim() {
    // C2/P-T2: the seam receives the DOTTED key VERBATIM
    // (dots NOT underscores) and the boolean true.
    let r = rec();
    migrate_v5(seam(r.clone()));
    assert_eq!(
        *r.borrow(),
        vec![("zen.site-data-panel.show-callout".to_string(), true)]
    );
    assert!(!r.borrow()[0].0.contains('_'));
}

#[test]
fn unit_no_return_value() {
    // R3: the JS expression evaluates to undefined — the port
    // returns `()` (the type-level pin).
    let r: () = migrate_v5(|_k: &str, _v: bool| {});
    let _ = r;
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the
    // fragment-built-key model); the fragment build reproduces
    // the literal EXACTLY.
    assert_eq!(
        format!("zen.{}-panel.{}", "site-data", "show-callout"),
        "zen.site-data-panel.show-callout"
    );
    let r = rec();
    migrate_v5(seam(r.clone()));
    let mut want = Vec::new();
    ref_migrate_v5(&mut want);
    assert_eq!(*r.borrow(), want);
}

#[test]
fn unit_purity_x1000_idempotent() {
    // P-L: 1000 invocations — 1000 BYTE-IDENTICAL writes (the
    // port is stateless and fully closed).
    let r = rec();
    for _ in 0..1000 {
        migrate_v5(seam(r.clone()));
    }
    let writes = r.borrow();
    assert_eq!(writes.len(), 1000);
    assert!(writes
        .iter()
        .all(|t| *t == ("zen.site-data-panel.show-callout".to_string(), true)));
}

#[test]
fn unit_family_keys_pairwise_distinct() {
    // FAMILY pin (full-path sibling calls — the B178
    // precedent): the V3/V4/V5 write targets are ALL distinct
    // (the family steps touch DIFFERENT addresses — no
    // cross-talk).
    let keys = Rc::new(RefCell::new(Vec::new()));
    {
        let k = keys.clone();
        rewritten_rust::zen::common::ui_migration::migrate_v3(
            move |_key: &str, _def: &str| "system".to_string(),
            move |key: &str, _v: &str| {
                k.borrow_mut().push(key.to_string());
            },
        );
    }
    {
        let k = keys.clone();
        rewritten_rust::zen::common::ui_migration::migrate_v4(
            move |_key: &str, def: bool| def,
            move |key: &str, _v: bool| {
                k.borrow_mut().push(key.to_string());
            },
        );
    }
    {
        let k = keys.clone();
        migrate_v5(move |key: &str, _v: bool| {
            k.borrow_mut().push(key.to_string());
        });
    }
    let ks = keys.borrow();
    assert_eq!(ks.len(), 3);
    assert_ne!(ks[0], ks[1]);
    assert_ne!(ks[0], ks[2]);
    assert_ne!(ks[1], ks[2]);
    assert_eq!(ks[0], "zen.theme.accent-color");
    assert_eq!(ks[1], "zen.theme.use-system-colors");
    assert_eq!(ks[2], "zen.site-data-panel.show-callout");
}

#[test]
fn security_seam_only_no_injection_surface() {
    // SECURITY: the port is FULLY CLOSED — its signature has
    // NO data parameter (an injection-shaped value is not even
    // expressible); the seam receives ONLY port-owned literals.
    // The recorded content is a fixed dotted key + true.
    let r = rec();
    migrate_v5(seam(r.clone()));
    let writes = r.borrow();
    assert_eq!(writes[0].0, "zen.site-data-panel.show-callout");
    assert!(!writes[0].0.contains(';') && !writes[0].0.contains('<'));
    assert!(writes[0].1);
}
