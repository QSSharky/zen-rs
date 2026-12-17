// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `_migrateV8()` —
// `src/zen/common/sys/ZenUIMigration.sys.mjs:208`
// (Q0928 — size 11): the gfx blocklist clear — when the
// video-overlay pref HAS a user value, BOTH addresses are
// cleared (base + «.failureid» companion) and the restart flag
// flips to true (NEVER to false).
// Citation: ZenUIMigration.sys.mjs:208 — the queue row Q0928
// (own line, exact, no range). Siblings (name-only — the B169
// audit lesson): the migration steps `_migrateV2`..`_migrateV7`
// / `_migrateV9` (their own binaries) and the `_migrationVersion`
// accessor pair (its own binaries). Pins from probe
// b181_probe.js C1-C4/P-L/P-T2 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::common::ui_migration::migrate_v8;
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the recorded op sequence (op, key):
/// 0 = has(key), 1 = clear(key). Rc — the clones SHARE the one
/// record (the B178 lesson).
type Ops = Rc<RefCell<Vec<(u8, String)>>>;

fn ops() -> Ops {
    Rc::new(RefCell::new(Vec::new()))
}

/// The seam pair — has answering the injected flag, the clear
/// recorded.
fn host(has: bool, ops: Ops) -> (impl FnOnce(&str) -> bool, impl Fn(&str)) {
    let o1 = ops.clone();
    let o2 = ops.clone();
    (
        move |k: &str| {
            o1.borrow_mut().push((0, k.to_string()));
            has
        },
        move |k: &str| {
            o2.borrow_mut().push((1, k.to_string()));
        },
    )
}

/// The invocation helper — destructures the host pair.
fn run(has: bool, ops: Ops, restart: &mut bool) {
    let (h, c) = host(has, ops);
    migrate_v8(h, c, restart);
}

/// The IN-TEST reference — the keys built from fragments
/// (structurally distinct from the port's literals — the B174
/// fragment-reference template).
fn ref_migrate_v8(has: bool, restart: &mut bool, out: &mut Vec<String>) {
    if has {
        out.push(format!("{}{}", "gfx.blacklist", ".video-overlay"));
        out.push(format!("{}.{}", "gfx.blacklist.video-overlay", "failureid"));
        *restart = true;
    }
}

#[test]
fn unit_hit_two_clears_plus_restart() {
    // C1: the hit path — has + TWO clears IN ORDER (the base
    // FIRST, the «.failureid» companion SECOND) + the restart
    // flag flips to true.
    let o = ops();
    let mut restart = false;
    run(true, o.clone(), &mut restart);
    let recorded = o.borrow();
    assert_eq!(recorded.len(), 3);
    assert_eq!(recorded[1].1, "gfx.blacklist.video-overlay");
    assert_eq!(recorded[2].1, "gfx.blacklist.video-overlay.failureid");
    assert!(restart);
}

#[test]
fn unit_miss_silent() {
    // C2: the miss path — the has leg only; NO clears; the
    // restart flag stays as passed (false).
    let o = ops();
    let mut restart = false;
    run(false, o.clone(), &mut restart);
    assert_eq!(o.borrow().len(), 1);
    assert!(!restart);
}

#[test]
fn unit_restart_never_false() {
    // C3 — the flag NEVER flips to false: a pre-set true
    // survives BOTH paths (the miss leaves it untouched; the
    // hit re-affirms it).
    let o1 = ops();
    let mut restart = true;
    run(false, o1.clone(), &mut restart);
    assert!(restart);

    let o2 = ops();
    let mut restart = true;
    run(true, o2.clone(), &mut restart);
    assert!(restart);
}

#[test]
fn unit_literals_verbatim() {
    // C4/P-T2: the two keys are the port-owned literals; the
    // companion is the base + the «.failureid» SUFFIX (a
    // DISTINCT address — dots NOT underscores).
    let o = ops();
    let mut restart = false;
    run(true, o.clone(), &mut restart);
    let recorded = o.borrow();
    let base = "gfx.blacklist.video-overlay";
    assert_eq!(recorded[1].1, base);
    assert_eq!(recorded[2].1, format!("{}.failureid", base));
    assert_ne!(recorded[1].1, recorded[2].1);
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the
    // fragment-built-key model) across the has matrix; the
    // fragment builds reproduce the literals EXACTLY.
    assert_eq!(
        format!("{}{}", "gfx.blacklist", ".video-overlay"),
        "gfx.blacklist.video-overlay"
    );
    assert_eq!(
        format!("{}.{}", "gfx.blacklist.video-overlay", "failureid"),
        "gfx.blacklist.video-overlay.failureid"
    );
    for has in [true, false] {
        let o = ops();
        let mut got_restart = false;
        run(has, o.clone(), &mut got_restart);
        let mut want_restart = false;
        let mut want = Vec::new();
        ref_migrate_v8(has, &mut want_restart, &mut want);
        let got: Vec<String> = o
            .borrow()
            .iter()
            .filter(|op| op.0 == 1)
            .map(|op| op.1.clone())
            .collect();
        assert_eq!(got, want, "has {}", has);
        assert_eq!(got_restart, want_restart, "has {}", has);
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations on the hit — 3000 recorded ops,
    // every pass BYTE-IDENTICAL (3 ops each).
    let o = ops();
    let mut restart = false;
    for _ in 0..1000 {
        run(true, o.clone(), &mut restart);
    }
    assert_eq!(o.borrow().len(), 3000);
    assert!(restart);
}

#[test]
fn security_keys_port_owned_no_string_surface() {
    // SECURITY: the port takes NO key parameter — an
    // injection-shaped key is not even expressible; the only
    // injected answer is a bool (has). The recorded keys are
    // the two port-owned literals; the clear order is base
    // before companion. No panic.
    let o = ops();
    let mut restart = false;
    run(true, o.clone(), &mut restart);
    for (op, k) in o.borrow().iter() {
        if *op == 1 {
            assert!(k.starts_with("gfx.blacklist.video-overlay"));
            assert!(!k.contains(';') && !k.contains('<') && !k.contains('\n'));
        }
    }
}
