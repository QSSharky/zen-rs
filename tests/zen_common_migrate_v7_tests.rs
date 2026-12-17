// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `_migrateV7()` —
// `src/zen/common/sys/ZenUIMigration.sys.mjs:194`
// (Q0927 — size 13): the macOS vibrancy gate — platform
// «macosx» + the blend-mode pref has a user value + its value
// is FALSE → the window-vibrancy pref is written false.
// Citation: ZenUIMigration.sys.mjs:194 — the queue row Q0927
// (own line, exact, no range). Siblings (name-only — the B169
// audit lesson): the migration steps `_migrateV2`..`_migrateV6`
// / `_migrateV8` / `_migrateV9` (their own binaries) and the
// `_migrationVersion` accessor pair (its own binaries). Pins
// from probe b181_probe.js W1-W5/P-L/P-T2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::common::ui_migration::migrate_v7;
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the recorded op sequence (op, key, value):
/// 0 = has(key), 1 = get(key), 2 = set(key, value). Rc — the
/// clones SHARE the one record (the B178 lesson).
type Ops = Rc<RefCell<Vec<(u8, String, bool)>>>;

fn ops() -> Ops {
    Rc::new(RefCell::new(Vec::new()))
}

/// The seam triple — has/get answering the injected flags, the
/// write recorded.
fn host(
    has: bool,
    stored: bool,
    ops: Ops,
) -> (
    impl FnOnce(&str) -> bool,
    impl FnOnce(&str) -> bool,
    impl FnOnce(&str, bool),
) {
    let o1 = ops.clone();
    let o2 = ops.clone();
    let o3 = ops.clone();
    (
        move |k: &str| {
            o1.borrow_mut().push((0, k.to_string(), has));
            has
        },
        move |k: &str| {
            o2.borrow_mut().push((1, k.to_string(), stored));
            stored
        },
        move |k: &str, v: bool| {
            o3.borrow_mut().push((2, k.to_string(), v));
        },
    )
}

/// The invocation helper — destructures the host triple.
fn run(platform: &str, has: bool, stored: bool, ops: Ops) {
    let (h, g, s) = host(has, stored, ops);
    migrate_v7(platform, h, g, s);
}

/// The IN-TEST reference — a triple-match model (structurally
/// distinct from the port's gated `&&` chain).
fn ref_migrate_v7(platform: &str, has: bool, stored: bool, out: &mut Vec<(String, bool)>) {
    match (platform, has, stored) {
        ("macosx", true, false) => {
            out.push(("zen.widget.macos.window-vibrancy".to_string(), false))
        }
        _ => {}
    }
}

#[test]
fn unit_full_gate_fires() {
    // W1: the full gate (macosx + has + !stored) fires EXACTLY
    // ONE write — («zen.widget.macos.window-vibrancy», false).
    let o = ops();
    run("macosx", true, false, o.clone());
    let recorded = o.borrow();
    assert_eq!(recorded.len(), 3);
    assert_eq!(
        recorded[2],
        (2, "zen.widget.macos.window-vibrancy".to_string(), false)
    );
}

#[test]
fn unit_platform_exact_gate() {
    // W2 — the EXACT platform comparison: «win»/«linux»/
    // «Macosx»/«macosx » are SILENT — and the && short-circuit
    // means the has leg is NEVER called.
    for platform in ["win", "linux", "Macosx", "macosx "] {
        let o = ops();
        run(platform, true, false, o.clone());
        assert!(o.borrow().is_empty(), "platform {:?}", platform);
    }
}

#[test]
fn unit_has_miss_short_circuits() {
    // W3: has=false short-circuits — getBoolPref is NEVER
    // called (exactly ONE recorded op).
    let o = ops();
    run("macosx", false, true, o.clone());
    let recorded = o.borrow();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].0, 0); // the has leg only
}

#[test]
fn unit_get_true_silent() {
    // W4: has=true + stored=true → !stored fails → SILENT
    // (two reads, no write).
    let o = ops();
    run("macosx", true, true, o.clone());
    let recorded = o.borrow();
    assert_eq!(recorded.len(), 2);
    assert!(recorded.iter().all(|op| op.0 != 2));
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the triple-match
    // model) across the matrix.
    let writes = Rc::new(RefCell::new(Vec::new()));
    for platform in ["macosx", "win", ""] {
        for has in [true, false] {
            for stored in [true, false] {
                let o = ops();
                run(platform, has, stored, o.clone());
                for op in o.borrow().iter().filter(|op| op.0 == 2) {
                    writes.borrow_mut().push((op.1.clone(), op.2));
                }
                let mut want = Vec::new();
                ref_migrate_v7(platform, has, stored, &mut want);
                let got: Vec<(String, bool)> = o
                    .borrow()
                    .iter()
                    .filter(|op| op.0 == 2)
                    .map(|op| (op.1.clone(), op.2))
                    .collect();
                assert_eq!(got, want, "{} {} {}", platform, has, stored);
            }
        }
    }
    assert_eq!(writes.borrow().len(), 1); // only (macosx, true, false)
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations on the fixed hit — 1000
    // BYTE-IDENTICAL writes.
    let o = ops();
    for _ in 0..1000 {
        run("macosx", true, false, o.clone());
    }
    let recorded = o.borrow();
    assert_eq!(recorded.len(), 3000);
    assert!(recorded
        .iter()
        .filter(|op| op.0 == 2)
        .all(|op| *op == (2, "zen.widget.macos.window-vibrancy".to_string(), false)));
}

#[test]
fn security_keys_port_owned_platform_is_data() {
    // SECURITY: the platform parameter reaches the port ONLY as
    // an immutable comparison operand — an injection-shaped
    // «macosx» variant is SILENT (the === exactness); the
    // recorded keys are the port-owned literals (the read key
    // TWICE — has + get — one literal source). No panic.
    let o = ops();
    run("macosx; rm -rf /", true, false, o.clone());
    assert!(o.borrow().is_empty()); // not the exact «macosx»

    let o2 = ops();
    run("macosx", true, false, o2.clone());
    let recorded = o2.borrow();
    assert_eq!(
        recorded[0].1,
        "widget.macos.sidebar-blend-mode.behind-window"
    );
    assert_eq!(
        recorded[1].1,
        "widget.macos.sidebar-blend-mode.behind-window"
    );
    assert_eq!(recorded[2].1, "zen.widget.macos.window-vibrancy");
}
