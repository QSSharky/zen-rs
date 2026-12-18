// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `clearZapSelectorsForActive()` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:454` (Q0547 — size 22,
// SYNC): the B251 add/remove SIBLING — the same falsy guard with
// the ZAP_ACTIVE_NULL_ERROR constant, the mode-gated double clear
// and the pure filter computation. Pins from probe b265_probe.js
// X1–X7 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::{clear_zap_selectors_for_active, ClearZapOutcome};
use std::cell::RefCell;

fn run(
    mode: Option<&str>,
    selectors: Option<Vec<String>>,
    zap_now: Option<Vec<String>>,
    focus_now: Option<Vec<String>>,
    load_result: Option<u64>,
    log: &RefCell<Vec<String>>,
) -> Option<ClearZapOutcome> {
    clear_zap_selectors_for_active(
        Some("d1"),
        mode,
        selectors,
        zap_now,
        focus_now,
        |msg| log.borrow_mut().push(format!("error:{msg}")),
        |domain| {
            log.borrow_mut()
                .push(format!("load:{}", domain.expect("harness: domain present")));
            load_result
        },
        |_| log.borrow_mut().push("update".to_string()),
    )
}

fn v(items: &[&str]) -> Option<Vec<String>> {
    Some(items.iter().map(|s| s.to_string()).collect())
}

#[test]
fn unit_full_chain_mode_null() {
    // X1: mode=null — BOTH gates fire; selectors=null → both lists
    // EMPTY; the update leg LAST; the outcome carries both keys.
    let log = RefCell::new(Vec::<String>::new());
    let outcome = run(None, None, v(&["a"]), v(&["b"]), Some(1), &log);
    assert_eq!(
        *log.borrow(),
        vec!["load:d1".to_string(), "update".to_string()]
    );
    let outcome = outcome.expect("guard: boost present");
    assert_eq!(outcome.zap_selectors, Some(vec![]));
    assert_eq!(outcome.focus_selectors, Some(vec![]));
}

#[test]
fn unit_mode_gate_focus() {
    // X2: mode="focus" — the zap key SKIPPED (the gate
    // `mode !== "focus"` false); the focus key cleared.
    let log = RefCell::new(Vec::<String>::new());
    let outcome = run(Some("focus"), None, v(&["a"]), v(&["b"]), Some(1), &log)
        .expect("guard: boost present");
    assert_eq!(outcome.zap_selectors, None);
    assert_eq!(outcome.focus_selectors, Some(vec![]));
}

#[test]
fn unit_mode_gate_zap() {
    // X3: mode="zap" — the zap key cleared; the focus key SKIPPED.
    let log = RefCell::new(Vec::<String>::new());
    let outcome =
        run(Some("zap"), None, v(&["a"]), v(&["b"]), Some(1), &log).expect("guard: boost present");
    assert_eq!(outcome.zap_selectors, Some(vec![]));
    assert_eq!(outcome.focus_selectors, None);
}

#[test]
fn unit_filter_membership() {
    // X4: the filter is MEMBERSHIP-based — EVERY occurrence of a
    // selector is removed (duplicates included); a non-selector
    // entry on the OTHER key stays (per-key independent).
    let log = RefCell::new(Vec::<String>::new());
    let outcome = run(
        None,
        v(&["a"]),
        v(&["a", "b", "a", "c"]),
        v(&["x"]),
        Some(1),
        &log,
    )
    .expect("guard: boost present");
    assert_eq!(
        outcome.zap_selectors,
        Some(vec!["b".to_string(), "c".to_string()])
    );
    assert_eq!(outcome.focus_selectors, Some(v(&["x"]).expect("harness")));
}

#[test]
fn unit_nullish_default() {
    // X5: the `?? []` nullish — an undefined current field (None)
    // defaults to the EMPTY list; selectors=null → both keys empty
    // regardless of the current.
    let log = RefCell::new(Vec::<String>::new());
    let outcome = run(None, None, None, None, Some(1), &log).expect("guard");
    assert_eq!(outcome.zap_selectors, Some(vec![]));
    assert_eq!(outcome.focus_selectors, Some(vec![]));
    // current undefined + selectors ["x"] → filter on [] → [].
    let log2 = RefCell::new(Vec::<String>::new());
    let outcome2 = run(None, v(&["x"]), None, None, Some(1), &log2).expect("guard");
    assert_eq!(outcome2.zap_selectors, Some(vec![]));
}

#[test]
fn behavioral_guard_silent_return() {
    // X6: the falsy guard — the load leg FIRES first, then the
    // console.error with the VERBATIM message; the outcome is None
    // (the JS return;); NO update leg.
    let log = RefCell::new(Vec::<String>::new());
    let outcome = run(None, None, v(&["a"]), v(&["b"]), None, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "load:d1".to_string(),
            "error:[ZenBoostsManager] Active boost is null".to_string(),
        ]
    );
    assert!(outcome.is_none());
}

#[test]
fn purity_1000_matrix() {
    // X7: the mode × selectors × current matrix ×1000 against the
    // INDEPENDENT reference (the gates + the filter spelled out).
    let modes: [Option<&str>; 4] = [None, Some("focus"), Some("zap"), Some("other")];
    let sels: [Option<Vec<String>>; 3] = [None, Some(vec![]), v(&["a"])];
    let curs: [Option<Vec<String>>; 3] = [None, Some(vec![]), v(&["a", "b"])];
    for i in 0..1000usize {
        let mode = modes[i % modes.len()];
        let sel = sels[(i >> 2) % sels.len()].clone();
        let cur = curs[(i >> 4) % curs.len()].clone();
        let log = RefCell::new(Vec::<String>::new());
        let outcome = run(mode, sel.clone(), cur.clone(), cur.clone(), Some(1), &log)
            .expect("guard: boost present");
        // Independent reference:
        let ref_clear = |current: &Option<Vec<String>>| -> Vec<String> {
            match &sel {
                Some(s) => current
                    .clone()
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|e| !s.contains(e))
                    .collect(),
                None => vec![],
            }
        };
        let want_zap = if mode != Some("focus") {
            Some(ref_clear(&cur))
        } else {
            None
        };
        let want_focus = if mode != Some("zap") {
            Some(ref_clear(&cur))
        } else {
            None
        };
        assert_eq!(outcome.zap_selectors, want_zap, "zap case {i}");
        assert_eq!(outcome.focus_selectors, want_focus, "focus case {i}");
        assert_eq!(
            *log.borrow(),
            vec!["load:d1".to_string(), "update".to_string()],
            "log case {i}"
        );
    }
}
