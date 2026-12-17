// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get conflictsEnabled()` —
// `src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:339`
// (Q1313 — size 6): ONE getBoolPref hop — the port-owned
// dotted key + the DEFAULT true; the answer verbatim.
// Citation: ZenKeyboardShortcuts.sys.mjs:339 — the queue row
// Q1313 (own line, exact, no range). Siblings (name-only —
// the B169 audit lesson): `bindingFrom` / `bindingFromLegacy`
// / `getShortcut` (their own binaries) and
// `bindingFromAttributes` (its own early-batch binary). Pins
// from probe b182_probe.js CE1-CE2/P-L/P-T2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::kbs::conflicts_enabled;
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the recorded (key, default) args + the
/// injected answer (Rc — the clones SHARE the one record; the
/// B178 lesson).
type Rec = Rc<RefCell<(Vec<(String, bool)>, bool)>>;

fn rec(answer: bool) -> Rec {
    Rc::new(RefCell::new((Vec::new(), answer)))
}

/// The seam — records (key, default), answers the injected
/// value.
fn seam(r: Rec) -> impl FnOnce(&str, bool) -> bool {
    move |k: &str, d: bool| {
        r.borrow_mut().0.push((k.to_string(), d));
        r.borrow().1
    }
}

/// The IN-TEST reference — the fragment-built key model
/// (structurally distinct from the port's literal — the B174
/// fragment-reference template).
fn ref_seam_args() -> (String, bool) {
    (
        format!(
            "zen.{}.shortcuts.{}-page-{}",
            "keyboard", "override", "shortcuts"
        ),
        true,
    )
}

#[test]
fn unit_seam_args_recorded() {
    // CE1: the seam receives the DOTTED key VERBATIM (dots NOT
    // underscores) and the default TRUE.
    let r = rec(true);
    let answer = conflicts_enabled(seam(r.clone()));
    assert!(answer);
    let recorded = r.borrow();
    assert_eq!(
        recorded.0,
        vec![(ref_seam_args().0, true)],
        "the reference fragment reproduces the key"
    );
}

#[test]
fn unit_answer_verbatim_both_ways() {
    // CE2: the answer passes back VERBATIM both ways (true and
    // false — no coercion, no clamping).
    let r_true = rec(true);
    assert!(conflicts_enabled(seam(r_true)));
    let r_false = rec(false);
    assert!(!conflicts_enabled(seam(r_false)));
}

#[test]
fn unit_key_dots_not_underscores() {
    // P-T2/B173 M4 pin: the key uses DOTS (and dashes) — the
    // underscore variant addresses a DIFFERENT pref.
    let r = rec(true);
    conflicts_enabled(seam(r.clone()));
    let key = r.borrow().0[0].0.clone();
    assert!(key.contains('.'));
    assert!(!key.contains('_'));
    assert!(key.starts_with("zen.keyboard.shortcuts."));
    assert!(key.ends_with("-page-shortcuts"));
}

#[test]
fn unit_no_data_parameters() {
    // The port takes ONLY the seam — no data parameter exists
    // (an injection-shaped key is not even expressible); the
    // call shape IS the pin.
    let r = rec(true);
    let answer = conflicts_enabled(seam(r.clone()));
    assert!(answer);
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the
    // fragment-built-key model); the fragment build reproduces
    // the literal EXACTLY.
    assert_eq!(
        ref_seam_args().0,
        "zen.keyboard.shortcuts.override-page-shortcuts"
    );
    let r = rec(false);
    let answer = conflicts_enabled(seam(r.clone()));
    assert_eq!(r.borrow().0, vec![ref_seam_args()]);
    assert_eq!(answer, r.borrow().1);
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations — the SAME args every time, the
    // answer stable (the port is stateless).
    let r = rec(true);
    for _ in 0..1000 {
        assert!(conflicts_enabled(seam(r.clone())));
    }
    let recorded = r.borrow();
    assert_eq!(recorded.0.len(), 1000);
    assert!(recorded.0.iter().all(|t| *t
        == (
            "zen.keyboard.shortcuts.override-page-shortcuts".to_string(),
            true
        )));
}

#[test]
fn security_seam_only_no_injection_surface() {
    // SECURITY: the port is FULLY CLOSED — its signature has
    // NO data parameter; the seam receives ONLY port-owned
    // literals (the dotted key + true). No injection surface,
    // no panic.
    let r = rec(true);
    conflicts_enabled(seam(r.clone()));
    let key = r.borrow().0[0].0.clone();
    assert!(!key.contains(';') && !key.contains('<') && !key.contains('\n'));
}
