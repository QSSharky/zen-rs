// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#applySizeOverride(windowGlobal)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:83` (Q0528 — size 9):
// the || SHORT-CIRCUIT guard + the load/update legs. Citation:
// ZenBoostsManager.sys.mjs:83 — the queue row Q0528 (own line,
// exact, no range). Pins from probe b241_probe.js P2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::apply_size_override;
use std::cell::RefCell;

struct ApplyEnv<'a> {
    domain: Option<&'a str>,
    browser: Option<u64>,
    registered: bool,
    size: f64,
}

fn run_aso(order: &RefCell<Vec<String>>, env: &ApplyEnv) {
    apply_size_override(
        env.domain,
        env.browser,
        |domain| {
            order.borrow_mut().push(format!("registered:{domain}"));
            env.registered
        },
        |domain| {
            order.borrow_mut().push(format!("load:{domain}"));
            env.size
        },
        |browser, size| {
            order
                .borrow_mut()
                .push(format!("update:{browser}:{}", size));
        },
    );
}

fn reference_aso(order: &RefCell<Vec<String>>, env: &ApplyEnv) {
    // Independent test reference for the original body
    // (ZenBoostsManager.sys.mjs:83-91): the || SHORT-CIRCUIT
    // guard + the load/update legs.
    let domain = match env.domain {
        Some(d) if !d.is_empty() => d,
        _ => return,
    };
    let browser = match env.browser {
        Some(handle) => handle,
        None => return,
    };
    order.borrow_mut().push(format!("registered:{domain}"));
    if !env.registered {
        return;
    }
    order.borrow_mut().push(format!("load:{domain}"));
    order
        .borrow_mut()
        .push(format!("update:{browser}:{}", env.size));
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (guard
    // matrix: truthy/empty/null domain × falsy/present browser ×
    // registered arms).
    let cases = [
        ApplyEnv {
            domain: Some("zen.dev"),
            browser: Some(7),
            registered: true,
            size: 1.5,
        },
        ApplyEnv {
            domain: Some(""),
            browser: Some(7),
            registered: true,
            size: 1.5,
        },
        ApplyEnv {
            domain: None,
            browser: Some(7),
            registered: true,
            size: 1.5,
        },
        ApplyEnv {
            domain: Some("zen.dev"),
            browser: None,
            registered: true,
            size: 1.5,
        },
        ApplyEnv {
            domain: Some("zen.dev"),
            browser: Some(7),
            registered: false,
            size: 1.5,
        },
        ApplyEnv {
            domain: Some("zen.dev"),
            browser: Some(0),
            registered: true,
            size: 2.5,
        },
    ];
    for env in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_aso(&port, &env);
        reference_aso(&reference, &env);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn guard_true_three_legs() {
    // The guard-TRUE arm — 3 legs in the EXACT order:
    // registered → load → update (probe P2 true witness).
    let order = RefCell::new(Vec::new());
    run_aso(
        &order,
        &ApplyEnv {
            domain: Some("zen.dev"),
            browser: Some(7),
            registered: true,
            size: 1.5,
        },
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "registered:zen.dev".to_string(),
            "load:zen.dev".to_string(),
            "update:7:1.5".to_string(),
        ]
    );
}

#[test]
fn domain_falsy_short_circuit() {
    // The domain falsy (None / «») — the || SHORT-CIRCUIT: the
    // registered leg NEVER runs (probe P2 empty/null witnesses).
    let empty = RefCell::new(Vec::new());
    run_aso(
        &empty,
        &ApplyEnv {
            domain: Some(""),
            browser: Some(7),
            registered: true,
            size: 1.5,
        },
    );
    assert_eq!(empty.borrow().len(), 0);
    let none = RefCell::new(Vec::new());
    run_aso(
        &none,
        &ApplyEnv {
            domain: None,
            browser: Some(7),
            registered: true,
            size: 1.5,
        },
    );
    assert_eq!(none.borrow().len(), 0);
}

#[test]
fn browser_falsy_short_circuit() {
    // The browser falsy (None) — the || SHORT-CIRCUIT: the
    // registered leg NEVER runs (probe P2 zero-browser witness —
    // the None mirror).
    let order = RefCell::new(Vec::new());
    run_aso(
        &order,
        &ApplyEnv {
            domain: Some("zen.dev"),
            browser: None,
            registered: true,
            size: 1.5,
        },
    );
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn registered_false_one_leg() {
    // The registered-false arm — the leg RAN (1 leg recorded)
    // then the early return; load/update NEVER run (probe P2
    // registered-false witness).
    let order = RefCell::new(Vec::new());
    run_aso(
        &order,
        &ApplyEnv {
            domain: Some("zen.dev"),
            browser: Some(7),
            registered: false,
            size: 1.5,
        },
    );
    assert_eq!(*order.borrow(), vec!["registered:zen.dev".to_string()]);
}

#[test]
fn load_value_flows_to_update() {
    // The loaded f64 rides VERBATIM into the update leg (the
    // handle + the size pair).
    let order = RefCell::new(Vec::new());
    run_aso(
        &order,
        &ApplyEnv {
            domain: Some("a.dev"),
            browser: Some(3),
            registered: true,
            size: 2.5,
        },
    );
    assert_eq!(order.borrow()[2], "update:3:2.5");
}

#[test]
fn zero_browser_handle_truthy() {
    // Some(0) — a PRESENT handle is TRUTHY (a DOM element — the
    // JS object truthiness; the None mirror is the falsy arm).
    let order = RefCell::new(Vec::new());
    run_aso(
        &order,
        &ApplyEnv {
            domain: Some("zen.dev"),
            browser: Some(0),
            registered: true,
            size: 2.5,
        },
    );
    assert_eq!(order.borrow().len(), 3);
    assert_eq!(order.borrow()[2], "update:0:2.5");
}

#[test]
fn literal_leg_counts() {
    // The counts: falsy-domain 0; falsy-browser 0;
    // registered-false 1; guard-true 3.
    let falsy = RefCell::new(Vec::new());
    run_aso(
        &falsy,
        &ApplyEnv {
            domain: Some(""),
            browser: Some(1),
            registered: true,
            size: 1.0,
        },
    );
    assert_eq!(falsy.borrow().len(), 0);
    let refused = RefCell::new(Vec::new());
    run_aso(
        &refused,
        &ApplyEnv {
            domain: Some("d"),
            browser: Some(1),
            registered: false,
            size: 1.0,
        },
    );
    assert_eq!(refused.borrow().len(), 1);
    let full = RefCell::new(Vec::new());
    run_aso(
        &full,
        &ApplyEnv {
            domain: Some("d"),
            browser: Some(1),
            registered: true,
            size: 1.0,
        },
    );
    assert_eq!(full.borrow().len(), 3);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the guard arms stable (no drift).
    for i in 0..1000u64 {
        let domain = if i % 2 == 0 { Some("zen.dev") } else { None };
        let order = RefCell::new(Vec::new());
        run_aso(
            &order,
            &ApplyEnv {
                domain,
                browser: Some(i + 1),
                registered: i % 3 != 0,
                size: 1.5,
            },
        );
        let expected = if i % 2 != 0 {
            0
        } else if i % 3 == 0 {
            1
        } else {
            3
        };
        assert_eq!(order.borrow().len(), expected, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX browser + a 4096-char domain + f64 size — the
    // extremes flow verbatim.
    let long = "z".repeat(4096);
    let order = RefCell::new(Vec::new());
    run_aso(
        &order,
        &ApplyEnv {
            domain: Some(&long),
            browser: Some(u64::MAX),
            registered: true,
            size: 2.5,
        },
    );
    let legs = order.borrow();
    assert_eq!(legs[0], format!("registered:{long}"));
    assert_eq!(legs[1], format!("load:{long}"));
    assert_eq!(legs[2], format!("update:{}:2.5", u64::MAX));
}
