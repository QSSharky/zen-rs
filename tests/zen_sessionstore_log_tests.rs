// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `log(...args)` —
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:199` (Q2099 — size
// 6): the flag guard + VERBATIM prefix + spread order. Citation:
// ZenWindowSync.sys.mjs:199 — the queue row Q2099 (own line,
// exact, no range). Pins from probe b195_probe.js P3 (Node v24
// host-language reimplementation; NOT original-code runs). NOTE —
// B121 precedent: `log` is NOT flat re-exported (the common
// module owns zen::log) — canonical import path.
use rewritten_rust::zen::sessionstore::zen_window_sync::log;
use std::cell::RefCell;

/// The IN-TEST reference — an independent guard+payload model.
fn ref_log(should: bool, args: &[&str]) -> Option<Vec<String>> {
    if !should {
        return None;
    }
    let mut payload = vec!["ZenWindowSync:".to_string()];
    for arg in args {
        payload.push((*arg).to_string());
    }
    Some(payload)
}

#[test]
fn unit_disabled_silent() {
    // P3: the disabled flag — the emit seam NEVER fires.
    let fired = RefCell::new(false);
    log(false, &["a"], |_| {
        fired.replace(true);
    });
    assert!(!*fired.borrow());
}

#[test]
fn unit_prefix_verbatim() {
    // P3: the enabled payload starts with the VERBATIM prefix
    // «ZenWindowSync:» (trailing colon).
    let seen = RefCell::new(Vec::<String>::new());
    log(true, &[], |payload| {
        seen.replace(payload);
    });
    assert_eq!(*seen.borrow(), vec!["ZenWindowSync:".to_string()]);
}

#[test]
fn unit_args_order_preserved() {
    // P3: the spread preserves the argument order after the
    // prefix.
    let seen = RefCell::new(Vec::<String>::new());
    log(true, &["Setting up", "window", "42"], |payload| {
        seen.replace(payload);
    });
    assert_eq!(
        *seen.borrow(),
        vec![
            "ZenWindowSync:".to_string(),
            "Setting up".to_string(),
            "window".to_string(),
            "42".to_string()
        ]
    );
}

#[test]
fn unit_empty_args_prefix_only() {
    // P3: the empty args — prefix only (length 1).
    let seen = RefCell::new(Vec::<String>::new());
    log(true, &[], |payload| {
        seen.replace(payload);
    });
    assert_eq!(seen.borrow().len(), 1);
}

#[test]
fn unit_reference_equivalence() {
    // The port's payload equals the IN-TEST reference's for every
    // flag/args combo.
    for should in [true, false] {
        for args in [vec![], vec!["a"], vec!["x", "y", "z"]] {
            let mut port_payload: Option<Vec<String>> = None;
            log(should, &args, |payload| {
                port_payload = Some(payload);
            });
            assert_eq!(port_payload, ref_log(should, &args));
        }
    }
}

#[test]
fn unit_family_q2635_same_shape() {
    // Family pin: the Q2635 `manager_getters::log` (ZenSpaceManager
    // :219 — the SAME guard+prefix+spread shape, DIFFERENT
    // VERBATIM prefix «[gZenWorkspaces]:») — the two loggers
    // coexist; the prefixes differ per module.
    let mut spaces_payload: Option<Vec<String>> = None;
    rewritten_rust::zen::spaces::manager_getters::log(true, &["arg"], |payload| {
        spaces_payload = Some(payload);
    });
    assert_eq!(spaces_payload.unwrap()[0], "[gZenWorkspaces]:".to_string());
    let mut sync_payload: Option<Vec<String>> = None;
    log(true, &["arg"], |payload| {
        sync_payload = Some(payload);
    });
    assert_eq!(sync_payload.unwrap()[0], "ZenWindowSync:".to_string());
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the payload is exact every round
    // (the port holds no state).
    let calls = std::cell::Cell::new(0);
    for i in 0..1000 {
        let should = i % 2 == 0;
        log(should, &[&i.to_string()], |payload| {
            assert_eq!(payload.len(), usize::from(should) + 1);
            calls.set(calls.get() + 1);
        });
    }
    assert_eq!(calls.get(), 500);
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port emits ONLY the VERBATIM prefix + the
    // inert arg strings to the seam — no ambient console access
    // at this position (the console is host-side). The payload
    // strings stay data (no interpretation).
    let seen = RefCell::new(Vec::<String>::new());
    log(true, &["<script>alert(1)</script>; rm -rf /"], |payload| {
        seen.replace(payload);
    });
    assert_eq!(seen.borrow()[1], "<script>alert(1)</script>; rm -rf /");
}
