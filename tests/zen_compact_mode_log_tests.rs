// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B230 (2026-12-27): backs queue Q0957 log —
// original src/zen/compact-mode/ZenCompactMode.mjs:151. Ground truth:
// probe b230_probe.js 13/13 (pins P2.1-P2.6). The commit sibling
// (Q0955 preInit) is covered by zen_compact_mode_pre_init_tests.rs.
// Complexity 6 <= 20 — the floor-7 test set (the GOAL §3 rule);
// the 6 P2 pins fold into 7 tests. Plain &mut Vec payload log
// (no aliasing — Rc/RefCell NOT needed).
use rewritten_rust::zen::compact_mode::startup_debug::log;

// P2.1: guard FALSE -> TOTAL SILENCE (no emit call at all).
#[test]
fn t1_guard_false_silence() {
    let sink = std::cell::RefCell::new(Vec::<Vec<String>>::new());
    log(false, &["a"], |p| sink.borrow_mut().push(p));
    assert!(sink.borrow().is_empty(), "disabled guard emits NOTHING");
}

// P2.2: guard TRUE + args -> emit [prefix, ...args].
#[test]
fn t2_emit_payload() {
    let sink = std::cell::RefCell::new(Vec::<Vec<String>>::new());
    log(true, &["a", "b"], |p| sink.borrow_mut().push(p));
    assert_eq!(
        *sink.borrow(),
        vec![vec![
            "[Zen Compact Mode]".to_string(),
            "a".to_string(),
            "b".to_string()
        ]]
    );
}

// P2.3: prefix VERBATIM — SPACES, NO trailing colon (the family
// prefixes "ZenWindowSync:" / "[gZenWorkspaces]:" have colons —
// THIS one does NOT; independent copy).
#[test]
fn t3_prefix_verbatim() {
    let sink = std::cell::RefCell::new(Vec::<Vec<String>>::new());
    log(true, &[], |p| sink.borrow_mut().push(p));
    let prefix = &sink.borrow()[0][0];
    assert_eq!(prefix, "[Zen Compact Mode]");
    assert!(
        !prefix.ends_with(':'),
        "NO trailing colon (family contrast)"
    );
    assert!(prefix.contains(' '), "SPACES inside the brackets");
}

// P2.4: EMPTY args -> payload = [prefix] ONLY (the spread of zero
// args adds nothing).
#[test]
fn t4_empty_args_prefix_only() {
    let sink = std::cell::RefCell::new(Vec::<Vec<String>>::new());
    log(true, &[], |p| sink.borrow_mut().push(p));
    let payloads = sink.borrow().clone();
    assert_eq!(payloads.len(), 1);
    assert_eq!(payloads[0].len(), 1, "the payload is the prefix alone");
}

// P2.5: SPREAD ORDER preserved (multi-arg sequence in/out).
#[test]
fn t5_spread_order() {
    let sink = std::cell::RefCell::new(Vec::<Vec<String>>::new());
    log(true, &["z", "y", "x"], |p| sink.borrow_mut().push(p));
    let tail: Vec<String> = sink.borrow()[0][1..].to_vec();
    assert_eq!(
        tail,
        vec!["z".to_string(), "y".to_string(), "x".to_string()]
    );
}

// P2.6: PURE — two identical runs equal.
#[test]
fn t6_pure() {
    let run = || {
        let sink = std::cell::RefCell::new(Vec::<Vec<String>>::new());
        log(true, &["a", "b"], |p| sink.borrow_mut().push(p));
        // bind-first (the E0597 tail-temp lesson — b224-b229):
        let cloned = sink.borrow().clone();
        cloned
    };
    assert_eq!(run(), run(), "PURE — two identical runs equal");
}

// The family-shape witness: the compact-mode prefix is DISTINCT
// from the sibling ports' prefixes (manager_getters "[gZenWorkspaces]:",
// zen_window_sync "ZenWindowSync:") — three shapes, three families.
#[test]
fn t7_family_prefix_contrast() {
    let sink = std::cell::RefCell::new(Vec::<Vec<String>>::new());
    log(true, &[], |p| sink.borrow_mut().push(p));
    let mine = sink.borrow()[0][0].clone();
    assert_ne!(
        mine, "ZenWindowSync:",
        "distinct from the window-sync family"
    );
    assert_ne!(mine, "[gZenWorkspaces]:", "distinct from the spaces family");
    assert_ne!(mine, "[Zen Compact Mode]x", "exact literal, no drift");
}
