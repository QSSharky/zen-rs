// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#runOnAllWindows(aWindow,
// aCallback)` — `src/zen/sessionstore/ZenWindowSync.sys.mjs:354`
// (Q2104 — size 11): the loop with the IDENTITY short-circuit +
// the closing read + the TRUTHY early return + the null
// fallback — legs = closing + callback (the identity comparison
// is a plain value check, NOT a leg). Citation:
// ZenWindowSync.sys.mjs:354 — the queue row Q2104 (own line,
// exact, no range). Pins from probe b236_probe.js P1/P2/P3
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::sessionstore::run_on_all_windows;
use std::cell::RefCell;

fn run_row(
    order: &RefCell<Vec<String>>,
    windows: &[u64],
    a_window: u64,
    closing: &[u64],
    results: &[Option<u64>],
) -> Option<u64> {
    let mut idx = 0;
    run_on_all_windows(
        windows,
        &a_window,
        |w| {
            order.borrow_mut().push(format!("closing:{w}"));
            closing.contains(w)
        },
        |w| {
            let value = results.get(idx).copied().flatten();
            let shown = match &value {
                Some(v) => v.to_string(),
                None => "undef".to_string(),
            };
            order.borrow_mut().push(format!("callback:{w}:{shown}"));
            idx += 1;
            value
        },
    )
}

fn reference_row(
    order: &RefCell<Vec<String>>,
    windows: &[u64],
    a_window: u64,
    closing: &[u64],
    results: &[Option<u64>],
) -> Option<u64> {
    // Independent test reference for the original body
    // (ZenWindowSync.sys.mjs:354-364): the loop with the
    // identity skip + the closing READ leg for EVERY
    // identity-passing window (the read decides the branch) +
    // the TRUTHY early return + the null fallback.
    let mut idx = 0;
    for &w in windows {
        if w != a_window {
            order.borrow_mut().push(format!("closing:{w}"));
            if !closing.contains(&w) {
                let value = results.get(idx).copied().flatten();
                match value {
                    Some(v) => {
                        order.borrow_mut().push(format!("callback:{w}:{v}"));
                        return Some(v);
                    }
                    None => {
                        order.borrow_mut().push(format!("callback:{w}:undef"));
                    }
                }
                idx += 1;
            }
        }
    }
    None
}

#[test]
fn unit_reference_matrix() {
    // The port legs + result equal the independent reference on
    // the full matrix (early / continue / skip arms).
    let cases: [(Vec<u64>, u64, Vec<u64>, Vec<Option<u64>>); 4] = [
        (vec![5, 6, 7], 99, vec![], vec![Some(50), None, None]),
        (vec![5, 6], 5, vec![], vec![None]),
        (vec![5, 6], 99, vec![6], vec![None, None]),
        (vec![], 1, vec![], vec![]),
    ];
    for (windows, a_window, closing, results) in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        let p = run_row(&port, &windows, a_window, &closing, &results);
        let r = reference_row(&reference, &windows, a_window, &closing, &results);
        assert_eq!(p, r, "case {windows:?}");
        assert_eq!(*port.borrow(), *reference.borrow(), "case {windows:?}");
    }
}

#[test]
fn early_return_truthy() {
    // The TRUTHY value short-circuits the loop: the FIRST
    // truthy result wins; the LATER windows NEVER visit (the
    // probe P1 early witness — 2 legs: closing + callback).
    let order = RefCell::new(Vec::new());
    let out = run_row(&order, &[5, 6, 7], 99, &[], &[Some(50), Some(60), Some(70)]);
    assert_eq!(out, Some(50));
    assert_eq!(
        *order.borrow(),
        vec!["closing:5".to_string(), "callback:5:50".to_string()]
    );
}

#[test]
fn falsy_continues() {
    // The falsy results (None = undefined) CONTINUE the loop —
    // every eligible window visits (the probe P2 witness: w=5
    // identity-skipped, w=6 visits).
    let order = RefCell::new(Vec::new());
    let out = run_row(&order, &[5, 6], 5, &[], &[None, None]);
    assert_eq!(out, None);
    assert_eq!(
        *order.borrow(),
        vec!["closing:6".to_string(), "callback:6:undef".to_string(),]
    );
}

#[test]
fn identity_skip() {
    // The aWindow identity — the window NEVER reads closing and
    // NEVER runs the callback (the plain comparison short-
    // circuits; the probe P2 witness).
    let order = RefCell::new(Vec::new());
    run_row(&order, &[7, 5, 8], 5, &[], &[None, None, None]);
    assert_eq!(
        *order.borrow(),
        vec![
            "closing:7".to_string(),
            "callback:7:undef".to_string(),
            "closing:8".to_string(),
            "callback:8:undef".to_string(),
        ]
    );
}

#[test]
fn closing_skip() {
    // The closing window — the identity passes so the closing
    // READ leg IS recorded (the read happens for every
    // identity-passing window), but the callback leg is
    // SKIPPED (the probe P3 witness — 3 legs).
    let order = RefCell::new(Vec::new());
    let out = run_row(&order, &[5, 6], 99, &[6], &[None, None]);
    assert_eq!(out, None);
    assert_eq!(
        *order.borrow(),
        vec![
            "closing:5".to_string(),
            "callback:5:undef".to_string(),
            "closing:6".to_string(),
        ]
    );
}

#[test]
fn literal_leg_counts() {
    // The counts: the early 2 (closing+callback); the
    // identity skip 0 (the read NEVER runs); the continue arm
    // 2 per window; a closing window 1 (the read ONLY).
    let early = RefCell::new(Vec::new());
    run_row(&early, &[5, 6, 7], 99, &[], &[Some(1), None, None]);
    assert_eq!(early.borrow().len(), 2);
    let skips = RefCell::new(Vec::new());
    run_row(&skips, &[5], 5, &[5], &[None]);
    assert_eq!(skips.borrow().len(), 0);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let early = RefCell::new(Vec::new());
        let out = run_row(&early, &[i, i + 1], i + 2, &[], &[Some(i + 10), None]);
        assert_eq!(out, Some(i + 10), "iteration {i}");
        assert_eq!(early.borrow().len(), 2, "iteration {i}");
        let none = RefCell::new(Vec::new());
        let out2 = run_row(&none, &[i, i + 1], i + 2, &[], &[None, None]);
        assert_eq!(out2, None, "iteration {i}");
        assert_eq!(none.borrow().len(), 4, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles + the empty list → None (0 legs).
    let order = RefCell::new(Vec::new());
    let out = run_row(&order, &[u64::MAX], u64::MAX - 1, &[], &[Some(u64::MAX)]);
    assert_eq!(out, Some(u64::MAX));
    let empty = RefCell::new(Vec::new());
    let out2 = run_row(&empty, &[], u64::MAX, &[], &[]);
    assert_eq!(out2, None);
    assert_eq!(empty.borrow().len(), 0);
}
