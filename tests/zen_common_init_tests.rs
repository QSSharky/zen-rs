// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `init()` —
// `src/zen/common/modules/ZenSessionStore.mjs:10` (Q0754 — size 3):
// the lazy-resolve wiring. Citation: ZenSessionStore.mjs:10 — the
// queue row Q0754 (exact line, no range). Pins from probe
// b172_probe.js I1–I4, P-I (Node v24 host-language
// reimplementation; NOT original-code runs). The unit is reached via
// the FULL module path — it is NOT re-exported at the common level
// (the glance-module `init` collision, B167 ambiguous-glob lesson).
// Siblings (name-only — the B169 audit lesson: foreign file:line
// comments are competing FIRST citation edges): `promiseInitialized`
// getter (Q0650/Q0657 — same module), `handleNewTab` (Q0808 — its
// own binary).
use rewritten_rust::zen::common::initialized_promise::init;

/// The shared operation log — every seam call appends its tag; the
/// GLOBAL order is the pin (the probe SEQ model).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rec(log: &Log, tag: &str) {
    log.borrow_mut().push(tag.to_string());
}

/// Run the port: `settle` models whether the fake SessionStore
/// promise settles (true → the seam invokes the callback; false →
/// the promise stays pending — the callback is received but NOT
/// called, probe I2).
fn run_init(log: &Log, settle: bool) {
    let l = log.clone();
    let l2 = log.clone();
    let resolve: Box<dyn FnOnce()> = Box::new(move || {
        rec(&l2, "res:resolve()");
    });
    init(
        move |cb: Box<dyn FnOnce()>| {
            rec(&l, "ss:then-registered");
            if settle {
                cb();
            }
        },
        resolve,
    );
}

/// The IN-TEST reference — the wiring as an explicit two-step
/// hand-off; distinct code path from the unit (the `is_moving_tab`
/// test template precedent).
fn ref_init(log: &Log, settle: bool) {
    let l = log.clone();
    let l2 = log.clone();
    let resolve = move || {
        rec(&l2, "res:resolve()");
    };
    let then_seam = move |cb: Box<dyn FnOnce()>| {
        rec(&l, "ss:then-registered");
        if settle {
            cb();
        }
    };
    // the reference hands the resolve over AS the callback (the
    // boxed carrier keeps the reference structurally distinct from
    // the unit's generic wiring)
    then_seam(Box::new(resolve));
}

#[test]
fn unit_then_registered_exactly_once() {
    // I1: ONE call → EXACTLY ONE `then` registration (the unit
    // registers the callback ONCE — no double subscription).
    let log = new_log();
    run_init(&log, true);
    let tags = log.borrow().clone();
    assert_eq!(tags[0], "ss:then-registered");
    assert_eq!(
        tags.iter().filter(|t| *t == "ss:then-registered").count(),
        1
    );
}

#[test]
fn unit_resolve_lazy_never_eager() {
    // I2 — THE LAZY PIN: a promise that has NOT settled leaves
    // resolve UNCALLED — the eager-resolve port would call resolve
    // before the `then` registration and fail this pin.
    let log = new_log();
    run_init(&log, false);
    let tags = log.borrow().clone();
    assert_eq!(tags, vec!["ss:then-registered".to_string()]);
    assert!(!tags.contains(&"res:resolve()".to_string()));
}

#[test]
fn unit_resolve_fires_only_via_callback_exactly_once() {
    // I3: when the promise settles, the callback invocation resolves
    // EXACTLY ONCE — and only AFTER the registration tag (the order
    // pin: registration first, resolve second).
    let log = new_log();
    run_init(&log, true);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "ss:then-registered".to_string(),
            "res:resolve()".to_string()
        ]
    );
}

#[test]
fn unit_reference_equivalence() {
    // The port's logged sequence equals the IN-TEST reference for
    // BOTH settle polarities.
    for &settle in &[true, false] {
        let log_port = new_log();
        run_init(&log_port, settle);
        let log_ref = new_log();
        ref_init(&log_ref, settle);
        assert_eq!(
            log_port.borrow().clone(),
            log_ref.borrow().clone(),
            "settle={settle}"
        );
    }
}

#[test]
fn unit_purity_x1000() {
    // P-I: 1000 runs — identical two-tag sequence each time (the
    // unit holds no state across calls).
    let log = new_log();
    for i in 0..1000 {
        run_init(&log, true);
        let n = (i + 1) * 2;
        assert_eq!(log.borrow().len(), n, "i={i}");
        assert_eq!(log.borrow()[2 * i], "ss:then-registered");
        assert_eq!(log.borrow()[2 * i + 1], "res:resolve()");
    }
}

#[test]
fn unit_security_zero_input_surface() {
    // I4 — SECURITY: the unit has NO input surface — the seams are
    // invoked with NOTHING caller-controlled; the return is `()`
    // (the JS undefined). Inert payloads are INCONCEIVABLE here.
    let log = new_log();
    run_init(&log, true);
    let tags = log.borrow().clone();
    assert_eq!(tags.len(), 2);
    assert_eq!(tags[0], "ss:then-registered");
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The siblings `handleNewTab` (Q0808 — its own binary) and the
    // `promiseInitialized` getter family (same module): the units
    // share NO state — an adversarial interleaving never cross-wires
    // (probe P-T2 shape; siblings by NAME ONLY).
    let log = new_log();
    let (l1, l2, l3) = (log.clone(), log.clone(), log.clone());
    let resolve: Box<dyn FnOnce()> = Box::new(move || {
        rec(&l2, "resolve");
    });
    init(
        move |cb: Box<dyn FnOnce()>| {
            rec(&l1, "then");
            cb();
        },
        resolve,
    );
    rewritten_rust::zen::common::urlbar_delegates::handle_new_tab(
        &rewritten_rust::zen::common::urlbar_delegates::NewTabArgs,
        move |_| {
            rec(&l3, "newtab");
            true
        },
    );
    assert_eq!(
        log.borrow().clone(),
        vec![
            "then".to_string(),
            "resolve".to_string(),
            "newtab".to_string(),
        ]
    );
}
