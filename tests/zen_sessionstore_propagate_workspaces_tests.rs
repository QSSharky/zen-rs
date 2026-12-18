// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `propagateWorkspacesToAllWindows
// (aWorkspaces)` — `src/zen/sessionstore/ZenWindowSync.sys.mjs
// :1362` (Q2139 — size 5): the run-seam delegation (aWindow null
// → visit all) + the per-window gZenWorkspaces.propagateWorkspaces
// leg. Citation: ZenWindowSync.sys.mjs:1362 — the queue row Q2139
// (own line, exact, no range). Pins from probe b237_probe.js P3
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::sessionstore::propagate_workspaces_to_all_windows;
use std::cell::RefCell;

fn run_pwa(order: &RefCell<Vec<String>>, windows: &[u64], workspaces: u64) {
    propagate_workspaces_to_all_windows(
        workspaces,
        |callback| {
            order.borrow_mut().push("run".to_string());
            // The host wiring mirrors the Q2104 filter: aWindow
            // null → EVERY window visits.
            for &window in windows {
                callback(window);
            }
        },
        |window, workspaces_handle| {
            order
                .borrow_mut()
                .push(format!("prop:{window}:{workspaces_handle}"));
        },
    );
}

fn reference_pwa(order: &RefCell<Vec<String>>, windows: &[u64], workspaces: u64) {
    // Independent test reference for the original body
    // (ZenWindowSync.sys.mjs:1362-1366): the run leg + the
    // per-window propagate leg.
    order.borrow_mut().push("run".to_string());
    for &window in windows {
        order
            .borrow_mut()
            .push(format!("prop:{window}:{workspaces}"));
    }
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (3-window /
    // empty matrices).
    let cases: [(Vec<u64>, u64); 3] = [(vec![5, 6, 7], 99), (vec![], 99), (vec![1], u64::MAX)];
    for (windows, workspaces) in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_pwa(&port, &windows, workspaces);
        reference_pwa(&reference, &windows, workspaces);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn run_leg_first() {
    // The run seam records FIRST (before any window leg — probe P3
    // order witness).
    let order = RefCell::new(Vec::new());
    run_pwa(&order, &[5, 6], 99);
    let legs = order.borrow();
    assert_eq!(legs[0], "run");
    assert_eq!(legs[1], "prop:5:99");
    assert_eq!(legs[2], "prop:6:99");
}

#[test]
fn per_window_legs_exact() {
    // One prop leg PER WINDOW, in list order (probe P3 legs/order
    // witnesses — 4 legs for 3 windows).
    let order = RefCell::new(Vec::new());
    run_pwa(&order, &[5, 6, 7], 99);
    assert_eq!(
        *order.borrow(),
        vec![
            "run".to_string(),
            "prop:5:99".to_string(),
            "prop:6:99".to_string(),
            "prop:7:99".to_string(),
        ]
    );
}

#[test]
fn workspaces_handle_flow() {
    // The workspaces handle flows verbatim into every leg (no
    // transformation — the JS passes the same Array reference).
    let order = RefCell::new(Vec::new());
    run_pwa(&order, &[1, 2], u64::MAX);
    let legs = order.borrow();
    assert_eq!(legs[1], format!("prop:1:{}", u64::MAX));
    assert_eq!(legs[2], format!("prop:2:{}", u64::MAX));
}

#[test]
fn empty_windows_run_only() {
    // Zero windows → the run leg ONLY (1 leg; probe P3 empty
    // witness).
    let order = RefCell::new(Vec::new());
    run_pwa(&order, &[], 99);
    assert_eq!(*order.borrow(), vec!["run".to_string()]);
}

#[test]
fn literal_leg_counts() {
    // The counts: 1 (run) + windows.
    let three = RefCell::new(Vec::new());
    run_pwa(&three, &[5, 6, 7], 1);
    assert_eq!(three.borrow().len(), 4);
    let one = RefCell::new(Vec::new());
    run_pwa(&one, &[5], 1);
    assert_eq!(one.borrow().len(), 2);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_pwa(&order, &[i, i + 1], i + 2);
        assert_eq!(order.borrow().len(), 3, "iteration {i}");
        assert_eq!(order.borrow()[0], "run", "iteration {i}");
        assert_eq!(
            order.borrow()[1],
            format!("prop:{i}:{}", i + 2),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles flow verbatim through every leg.
    let order = RefCell::new(Vec::new());
    run_pwa(&order, &[u64::MAX], u64::MAX);
    assert_eq!(
        *order.borrow(),
        vec!["run".to_string(), format!("prop:{}:{}", u64::MAX, u64::MAX),]
    );
}
