// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#toggleOpenWhenDone(download)` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:419`
// (Q1563 — size 5): the four-step order + the readback. NAME
// TWIN of the widget-side Q1479 (shared canonical name — the
// explicit-shadow glob precedent; this binary imports the FULL
// module path). Citation: ZenLibraryDownloadsSection.mjs:419 —
// the queue row Q1563 (own line, exact, no range). Pins from
// probe b240_probe.js P2 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::downloads::toggle_open_when_done;
use std::cell::RefCell;

struct ToggleEnv {
    current: bool,
    seen_writes: RefCell<Vec<bool>>,
}

fn run_tog(order: &RefCell<Vec<String>>, env: &ToggleEnv) {
    toggle_open_when_done(
        || {
            order.borrow_mut().push(format!("read:{}", env.current));
            env.current
        },
        |value| {
            order.borrow_mut().push(format!("w1:{value}"));
            env.seen_writes.borrow_mut().push(value);
        },
        |value| {
            order.borrow_mut().push(format!("w2:{value}"));
            env.seen_writes.borrow_mut().push(value);
        },
        || {
            order.borrow_mut().push("req".to_string());
        },
    );
}

fn reference_tog(order: &RefCell<Vec<String>>, env: &ToggleEnv) {
    // Independent test reference for the original body
    // (ZenLibraryDownloadsSection.mjs:419-423): read → write1
    // (negated) → write2 (SAME negated — the readback) →
    // requestUpdate.
    order.borrow_mut().push(format!("read:{}", env.current));
    let toggled = !env.current;
    order.borrow_mut().push(format!("w1:{toggled}"));
    order.borrow_mut().push(format!("w2:{toggled}"));
    order.borrow_mut().push("req".to_string());
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (both
    // current-value arms).
    for current in [true, false] {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        let env_port = ToggleEnv {
            current,
            seen_writes: RefCell::new(Vec::new()),
        };
        let env_ref = ToggleEnv {
            current,
            seen_writes: RefCell::new(Vec::new()),
        };
        run_tog(&port, &env_port);
        reference_tog(&reference, &env_ref);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn four_step_order() {
    // The EXACT leg order: read → w1 → w2 → req (probe P2 order
    // witness).
    let order = RefCell::new(Vec::new());
    let env = ToggleEnv {
        current: false,
        seen_writes: RefCell::new(Vec::new()),
    };
    run_tog(&order, &env);
    assert_eq!(
        *order.borrow(),
        vec![
            "read:false".to_string(),
            "w1:true".to_string(),
            "w2:true".to_string(),
            "req".to_string(),
        ]
    );
}

#[test]
fn readback_same_value() {
    // The w2 leg receives the SAME negated value as w1 — the
    // READBACK of the just-written field (probe P2 order witness:
    // w1/w2 equal in both arms).
    let order = RefCell::new(Vec::new());
    let env = ToggleEnv {
        current: true,
        seen_writes: RefCell::new(Vec::new()),
    };
    run_tog(&order, &env);
    let legs = order.borrow();
    assert_eq!(legs[1], "w1:false");
    assert_eq!(legs[2], "w2:false"); // the readback mirrors w1.
}

#[test]
fn negation_matrix() {
    // The negation flips BOTH ways: false → w1/w2 true; true →
    // w1/w2 false.
    let order = RefCell::new(Vec::new());
    let env = ToggleEnv {
        current: false,
        seen_writes: RefCell::new(Vec::new()),
    };
    run_tog(&order, &env);
    assert_eq!(env.seen_writes.borrow().as_slice(), [true, true]);
    let order2 = RefCell::new(Vec::new());
    let env2 = ToggleEnv {
        current: true,
        seen_writes: RefCell::new(Vec::new()),
    };
    run_tog(&order2, &env2);
    assert_eq!(env2.seen_writes.borrow().as_slice(), [false, false]);
}

#[test]
fn request_update_last() {
    // The requestUpdate leg fires LAST (the position witness).
    let order = RefCell::new(Vec::new());
    let env = ToggleEnv {
        current: false,
        seen_writes: RefCell::new(Vec::new()),
    };
    run_tog(&order, &env);
    let legs = order.borrow();
    assert_eq!(legs[3], "req");
    assert_eq!(legs.len(), 4);
}

#[test]
fn literal_leg_counts() {
    // The counts: ALWAYS 4 legs (read + w1 + w2 + req).
    let order = RefCell::new(Vec::new());
    let env = ToggleEnv {
        current: true,
        seen_writes: RefCell::new(Vec::new()),
    };
    run_tog(&order, &env);
    assert_eq!(order.borrow().len(), 4);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let env = ToggleEnv {
            current: i % 2 == 0,
            seen_writes: RefCell::new(Vec::new()),
        };
        run_tog(&order, &env);
        assert_eq!(order.borrow().len(), 4, "iteration {i}");
        let expected = format!("w1:{}", !(i % 2 == 0));
        assert_eq!(order.borrow()[1], expected, "iteration {i}");
    }
}

#[test]
fn seams_called_exactly_once() {
    // Each seam fires EXACTLY once per invocation (no double
    // calls — the count witness; the security arm: the seams
    // carry the whole state, so one-call-per-leg is the
    // extremal contract).
    let order = RefCell::new(Vec::new());
    let env = ToggleEnv {
        current: false,
        seen_writes: RefCell::new(Vec::new()),
    };
    run_tog(&order, &env);
    let legs = order.borrow();
    assert_eq!(legs.iter().filter(|leg| *leg == "read:false").count(), 1);
    assert_eq!(legs.iter().filter(|leg| *leg == "req").count(), 1);
    assert_eq!(env.seen_writes.borrow().len(), 2); // w1 + w2 only.
}
