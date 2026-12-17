// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `_migrateV2()` —
// `src/zen/common/sys/ZenUIMigration.sys.mjs:128`
// (Q0922 — size 5): the platform gate — when the platform is
// NOT «linux» the gradient-legacy pref resets to 0.
// Citation: ZenUIMigration.sys.mjs:128 — the queue row Q0922
// (own line, exact, no range). Siblings (name-only — the B169
// audit lesson): the migration steps `_migrateV3` /
// `_migrateV4` / `_migrateV5` (their own binaries) and the
// `_migrationVersion` accessor pair (its own binaries). Pins
// from probe b180_probe.js G1-G3/P-L/P-T2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::common::ui_migration::migrate_v2;
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the recorded writes (Rc — the clones SHARE
/// the one record; the B178 lesson).
type Rec = Rc<RefCell<Vec<(String, i32)>>>;

fn rec() -> Rec {
    Rc::new(RefCell::new(Vec::new()))
}

/// The seam — records (key, value) writes.
fn seam(r: Rec) -> impl FnOnce(&str, i32) {
    move |k: &str, v: i32| r.borrow_mut().push((k.to_string(), v))
}

/// The IN-TEST reference — a match-based model (structurally
/// distinct from the port's `!=` gate).
fn ref_migrate_v2(platform: &str, out: &mut Vec<(String, i32)>) {
    match platform {
        "linux" => {}
        _ => out.push(("zen.theme.gradient-legacy-version".to_string(), 0)),
    }
}

#[test]
fn unit_linux_gate_silent() {
    // G1: the «linux» platform answers SILENCE — the seam is
    // never called.
    let r = rec();
    migrate_v2("linux", seam(r.clone()));
    assert!(r.borrow().is_empty());
    let mut want = Vec::new();
    ref_migrate_v2("linux", &mut want);
    assert!(want.is_empty());
}

#[test]
fn unit_non_linux_fires_verbatim() {
    // G2: every other platform fires EXACTLY ONE write with the
    // port-owned literals («zen.theme.gradient-legacy-version»,
    // 0).
    for platform in ["win", "darwin", "mac", ""] {
        let r = rec();
        migrate_v2(platform, seam(r.clone()));
        assert_eq!(
            *r.borrow(),
            vec![("zen.theme.gradient-legacy-version".to_string(), 0)],
            "platform {}",
            platform
        );
    }
}

#[test]
fn unit_case_sensitive_quirk() {
    // G3 — the EXACT-comparison quirk (recorded, not fixed):
    // «Linux» / «LINUX» are NOT «linux» → the write FIRES.
    for platform in ["Linux", "LINUX", "linux "] {
        let r = rec();
        migrate_v2(platform, seam(r.clone()));
        assert_eq!(r.borrow().len(), 1, "platform {:?}", platform);
    }
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the match-based
    // model) across the platform matrix.
    for platform in ["linux", "win", "darwin", "", "Linux", "mac"] {
        let r = rec();
        migrate_v2(platform, seam(r.clone()));
        let mut want = Vec::new();
        ref_migrate_v2(platform, &mut want);
        assert_eq!(*r.borrow(), want, "platform {}", platform);
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations on «win» — 1000 BYTE-IDENTICAL
    // writes (the port is stateless).
    let r = rec();
    for _ in 0..1000 {
        migrate_v2("win", seam(r.clone()));
    }
    let writes = r.borrow();
    assert_eq!(writes.len(), 1000);
    assert!(writes
        .iter()
        .all(|t| *t == ("zen.theme.gradient-legacy-version".to_string(), 0)));
}

#[test]
fn unit_seam_literals_recorded() {
    // P-T2: the seam receives the DOTTED key VERBATIM (dots NOT
    // underscores) and the integer 0 (i32 domain).
    let r = rec();
    migrate_v2("win", seam(r.clone()));
    let writes = r.borrow();
    assert_eq!(writes.len(), 1);
    assert!(!writes[0].0.contains('_'));
    assert_eq!(writes[0].1, 0);
}

#[test]
fn security_platform_is_data_not_key_steering() {
    // SECURITY: the platform parameter reaches the port ONLY as
    // an immutable comparison operand — an injection-shaped
    // platform string fires the write but CANNOT steer the key
    // (the key is port-owned). No panic, no string escape.
    let r = rec();
    migrate_v2("a;b<%\n", seam(r.clone()));
    let writes = r.borrow();
    assert_eq!(writes.len(), 1); // any non-«linux» fires
    assert_eq!(writes[0].0, "zen.theme.gradient-legacy-version");
    assert_eq!(writes[0].1, 0);
}
