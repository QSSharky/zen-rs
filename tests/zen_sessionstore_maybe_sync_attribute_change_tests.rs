// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#maybeSyncAttributeChange
// (aOriginalItem, aTargetItem, aAttributeName)` —
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:517` (Q2113 — size
// 10): the hasAttribute guard + the setAttribute branch (the
// getAttribute value flows FIRST) + the removeAttribute else
// branch. Citation: ZenWindowSync.sys.mjs:517 — the queue row
// Q2113 (own line, exact, no range). Pins from probe
// b238_probe.js P2 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::sessionstore::maybe_sync_attribute_change;
use std::cell::RefCell;

struct AttrEnv {
    orig: u64,
    target: u64,
    attr: String,
    present: bool,
    value: Option<String>,
}

fn run_msa(order: &RefCell<Vec<String>>, env: &AttrEnv) {
    maybe_sync_attribute_change(
        env.orig,
        env.target,
        &env.attr,
        |handle, attr| {
            order.borrow_mut().push(format!("has:{handle}:{attr}"));
            env.present
        },
        |handle, attr| {
            order.borrow_mut().push(format!("get:{handle}:{attr}"));
            env.value.clone()
        },
        |handle, attr, value| {
            order.borrow_mut().push(format!(
                "set:{handle}:{attr}:{}",
                match value {
                    Some(value) => value.to_string(),
                    None => "null".to_string(),
                },
            ));
        },
        |handle, attr| {
            order.borrow_mut().push(format!("remove:{handle}:{attr}"));
        },
    );
}

fn reference_msa(order: &RefCell<Vec<String>>, env: &AttrEnv) {
    // Independent test reference for the original body
    // (ZenWindowSync.sys.mjs:517-526): the guard + the two
    // branches; the value evaluated FIRST (left-to-right).
    order
        .borrow_mut()
        .push(format!("has:{}:{}", env.orig, env.attr));
    if env.present {
        order
            .borrow_mut()
            .push(format!("get:{}:{}", env.orig, env.attr));
        order.borrow_mut().push(format!(
            "set:{}:{}:{}",
            env.target,
            env.attr,
            match &env.value {
                Some(value) => value.clone(),
                None => "null".to_string(),
            },
        ));
    } else {
        order
            .borrow_mut()
            .push(format!("remove:{}:{}", env.target, env.attr));
    }
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (present /
    // absent / null-value arms).
    let cases = [
        AttrEnv {
            orig: 11,
            target: 22,
            attr: "label".to_string(),
            present: true,
            value: Some("L".to_string()),
        },
        AttrEnv {
            orig: 11,
            target: 22,
            attr: "label".to_string(),
            present: false,
            value: Some("L".to_string()),
        },
        AttrEnv {
            orig: 11,
            target: 22,
            attr: "label".to_string(),
            present: true,
            value: None,
        },
    ];
    for env in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_msa(&port, &env);
        reference_msa(&reference, &env);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn present_branch_legs() {
    // The PRESENT arm — 3 legs in the EXACT JS order: has
    // (ORIGINAL) → get (ORIGINAL) → set (TARGET) (probe P2
    // present witness).
    let env = AttrEnv {
        orig: 11,
        target: 22,
        attr: "label".to_string(),
        present: true,
        value: Some("L".to_string()),
    };
    let order = RefCell::new(Vec::new());
    run_msa(&order, &env);
    assert_eq!(
        *order.borrow(),
        vec![
            "has:11:label".to_string(),
            "get:11:label".to_string(),
            "set:22:label:L".to_string(),
        ]
    );
}

#[test]
fn absent_branch_legs() {
    // The ABSENT arm — 2 legs: has (ORIGINAL) → remove (TARGET);
    // get/set NEVER run (probe P2 absent witness).
    let env = AttrEnv {
        orig: 11,
        target: 22,
        attr: "label".to_string(),
        present: false,
        value: Some("L".to_string()),
    };
    let order = RefCell::new(Vec::new());
    run_msa(&order, &env);
    assert_eq!(
        *order.borrow(),
        vec!["has:11:label".to_string(), "remove:22:label".to_string()]
    );
}

#[test]
fn get_before_set_order() {
    // The getAttribute leg RECORDS BEFORE the setAttribute leg —
    // the JS argument evaluates first (left-to-right; probe P2
    // order witness).
    let env = AttrEnv {
        orig: 1,
        target: 2,
        attr: "a".to_string(),
        present: true,
        value: Some("v".to_string()),
    };
    let order = RefCell::new(Vec::new());
    run_msa(&order, &env);
    let legs = order.borrow();
    let get_pos = legs.iter().position(|leg| leg.starts_with("get:"));
    let set_pos = legs.iter().position(|leg| leg.starts_with("set:"));
    assert!(get_pos.is_some());
    assert!(set_pos.is_some());
    assert!(get_pos < set_pos);
}

#[test]
fn null_value_flow() {
    // The getAttribute None result flows into setAttribute as
    // «null» — NO re-check (the B235 quirk-mirror precedent;
    // probe P3 witness).
    let env = AttrEnv {
        orig: 11,
        target: 22,
        attr: "label".to_string(),
        present: true,
        value: None,
    };
    let order = RefCell::new(Vec::new());
    run_msa(&order, &env);
    assert_eq!(order.borrow()[2], "set:22:label:null");
}

#[test]
fn attribute_name_verbatim() {
    // The attribute name flows VERBATIM through every leg (the
    // same string — no transformation).
    let env = AttrEnv {
        orig: 1,
        target: 2,
        attr: "zen-show-sublabel".to_string(),
        present: true,
        value: Some("v".to_string()),
    };
    let order = RefCell::new(Vec::new());
    run_msa(&order, &env);
    let legs = order.borrow();
    for leg in legs.iter() {
        assert!(leg.ends_with(":zen-show-sublabel") || leg.contains(":zen-show-sublabel"));
    }
}

#[test]
fn literal_leg_counts() {
    // The counts: present 3; absent 2.
    let present = RefCell::new(Vec::new());
    run_msa(
        &present,
        &AttrEnv {
            orig: 1,
            target: 2,
            attr: "a".to_string(),
            present: true,
            value: Some("v".to_string()),
        },
    );
    assert_eq!(present.borrow().len(), 3);
    let absent = RefCell::new(Vec::new());
    run_msa(
        &absent,
        &AttrEnv {
            orig: 1,
            target: 2,
            attr: "a".to_string(),
            present: false,
            value: None,
        },
    );
    assert_eq!(absent.borrow().len(), 2);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let present = RefCell::new(Vec::new());
        run_msa(
            &present,
            &AttrEnv {
                orig: i,
                target: i + 1,
                attr: "a".to_string(),
                present: true,
                value: Some(format!("v{i}")),
            },
        );
        assert_eq!(present.borrow().len(), 3, "iteration {i}");
        let absent = RefCell::new(Vec::new());
        run_msa(
            &absent,
            &AttrEnv {
                orig: i,
                target: i + 1,
                attr: "a".to_string(),
                present: i % 2 == 0,
                value: None,
            },
        );
        assert_eq!(
            absent.borrow().len(),
            if i % 2 == 0 { 3 } else { 2 },
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles + a 4096-char attribute name/value flow
    // verbatim.
    let long = "z".repeat(4096);
    let order = RefCell::new(Vec::new());
    run_msa(
        &order,
        &AttrEnv {
            orig: u64::MAX,
            target: u64::MAX,
            attr: long.clone(),
            present: true,
            value: Some(long.clone()),
        },
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 3);
    assert!(legs[0].ends_with(&format!(":{long}")));
    assert!(legs[2].ends_with(&format!(":{long}")));
}
