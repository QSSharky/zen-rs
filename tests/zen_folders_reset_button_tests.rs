// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get resetButton()` —
// `src/zen/folders/ZenFolder.mjs:254` (Q1103 — size 6): the
// reset-button getter (the optional chaining on parentElement +
// the ?? null fallback). Pins from probe b156_probe.js P1–P4,
// P20–P21 (Node v24 host-language reimplementation; NOT
// original-code runs). Citation: ZenFolder.mjs:254 — the queue
// row Q1103 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::reset_button;

/// The scenario — the label/parent/reset-button chains.
#[derive(Debug)]
struct Scen {
    label: u64,
    parent: Option<u64>,
    reset: Option<u64>,
}

fn run(s: &Scen, folder: u64, log: &Rc<RefCell<Vec<String>>>) -> Option<u64> {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    reset_button(
        folder,
        move |f| {
            l1.borrow_mut().push(format!("label:{f}"));
            s.label
        },
        move |le| {
            l2.borrow_mut().push(format!("parent:{le}"));
            s.parent
        },
        move |p, sel| {
            l3.borrow_mut().push(format!("qs:{p}:{sel}"));
            s.reset
        },
    )
}

/// The effect-order reference — a different shape (the chain as
/// a match).
fn reference(s: &Scen) -> Option<u64> {
    // (the optional chaining: the absent parent → the
    // querySelector NEVER runs → null; the ?? null: the absent
    // button → null.)
    match s.parent {
        None => None,
        Some(_) => s.reset,
    }
}

#[test]
fn unit_full_chain_value() {
    // P1: the full chain → the value passes through.
    let s = Scen {
        label: 40,
        parent: Some(41),
        reset: Some(42),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 5, &log);
    assert_eq!(got, Some(42));
}

#[test]
fn unit_absent_parent_short_circuit() {
    // P2: the parentElement ABSENT → the ?. SHORT-CIRCUIT: the
    // querySelector seam NEVER fires → null.
    let s = Scen {
        label: 40,
        parent: None,
        reset: Some(99),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 5, &log);
    assert_eq!(got, None);
    assert!(
        !log.borrow().iter().any(|e| e.starts_with("qs:")),
        "log={:?}",
        log.borrow()
    );
}

#[test]
fn unit_absent_button_fallback() {
    // P3: the querySelector result ABSENT → the ?? null
    // fallback → null.
    let s = Scen {
        label: 40,
        parent: Some(41),
        reset: None,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 5, &log);
    assert_eq!(got, None);
}

#[test]
fn unit_literal_verbatim() {
    // P4: the «.tab-reset-button» selector travels VERBATIM
    // through the seam.
    let s = Scen {
        label: 40,
        parent: Some(41),
        reset: Some(42),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    assert!(
        log.borrow()
            .contains(&"qs:41:.tab-reset-button".to_string()),
        "log={:?}",
        log.borrow()
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (parent × reset shapes) against the independent
    // reference.
    let parents = [None, Some(41)];
    let resets = [None, Some(42)];
    for parent in parents {
        for reset in resets {
            let s = Scen {
                label: 40,
                parent,
                reset,
            };
            let log = Rc::new(RefCell::new(Vec::new()));
            let got = run(&s, 5, &log);
            assert_eq!(got, reference(&s), "parent={parent:?} reset={reset:?}");
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical result each time.
    let s = Scen {
        label: 40,
        parent: Some(41),
        reset: Some(42),
    };
    let want = reference(&s);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        let got = run(&s, 5, &log);
        assert_eq!(got, want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P21-style: the handles are OPAQUE — u64::MAX label/parent/
    // button travel verbatim (identities, never arithmetic).
    let s = Scen {
        label: u64::MAX,
        parent: Some(u64::MAX - 1),
        reset: Some(u64::MAX - 2),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, u64::MAX - 9, &log);
    assert_eq!(got, Some(u64::MAX - 2));
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&format!("qs:{}:.tab-reset-button", u64::MAX - 1)),
        "rec={rec:?}"
    );
}
