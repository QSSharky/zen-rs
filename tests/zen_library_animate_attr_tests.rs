// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room ATTRIBUTION unit: the `motion.animate` call-site —
// `src/zen/library/ZenLibrary.mjs:604-619` (Q1364 — size 3):
// the spring-config literal + the controls result (the queue row
// is a CALL-SITE artifact — the port `animate` lives in
// zen_library.rs:153 — FINDINGS «Пред-B143: расследование
// animate»). Citation: ZenLibrary.mjs:604 — the queue row Q1364
// (own line, exact, no range). Pins from probe b323_probe.js
// (54/54 — Node v24 host-language reimplementation).
use rewritten_rust::zen::library::{animate, SpringConfig, SpringControls};
use std::cell::RefCell;

// The :606-609 literal — the spring config.
fn config() -> SpringConfig {
    SpringConfig {
        kind: "spring",
        stiffness: 720.0,
        damping: 47.0,
        mass: 1.2,
    }
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_run_fires_once() {
    // AN1: the run leg fires EXACTLY once.
    let fired = RefCell::new(0usize);
    let _ = animate(0.3, 1.0, config(), |_, _, _| {
        *fired.borrow_mut() += 1;
        SpringControls { handle: 42 }
    });
    assert_eq!(*fired.borrow(), 1);
}

#[test]
fn unit_from_to_verbatim() {
    // AN1b: the arguments (from, to) pass through VERBATIM.
    let seen = RefCell::new(Vec::<(f64, f64)>::new());
    let _ = animate(0.3, 1.0, config(), |f, t, _| {
        seen.borrow_mut().push((f, t));
        SpringControls { handle: 42 }
    });
    assert_eq!(seen.borrow().as_slice(), [(0.3, 1.0)]);
}

#[test]
fn unit_config_literals_verbatim() {
    // AN3: the config literals (:606-609) arrive VERBATIM.
    let seen = RefCell::new(Vec::<(f64, f64, f64)>::new());
    let _ = animate(0.0, 1.0, config(), |_, _, c| {
        seen.borrow_mut().push((c.stiffness, c.damping, c.mass));
        SpringControls { handle: 42 }
    });
    assert_eq!(seen.borrow().as_slice(), [(720.0, 47.0, 1.2)]);
}

#[test]
fn unit_config_kind_verbatim() {
    // AN3 chain: the kind string is "spring" (:606).
    let seen = RefCell::new(String::new());
    let _ = animate(0.0, 1.0, config(), |_, _, c| {
        *seen.borrow_mut() = c.kind.to_string();
        SpringControls { handle: 42 }
    });
    assert_eq!(*seen.borrow(), "spring");
}

#[test]
fn unit_controls_propagate() {
    // AN2: the controls result (handle) propagates.
    let out = animate(0.0, 1.0, config(), |_, _, _| SpringControls { handle: 42 });
    assert_eq!(out.handle, 42);
}

#[test]
fn unit_controls_handle_domain() {
    // AN2 chain: u64::MAX propagates (the domain is total).
    let out = animate(0.0, 1.0, config(), |_, _, _| SpringControls {
        handle: u64::MAX,
    });
    assert_eq!(out.handle, u64::MAX);
}

#[test]
fn unit_purity_x1000() {
    // AN4: the delegation is PURE — 1000 runs.
    for _ in 0..1000 {
        let fired = RefCell::new(0usize);
        let _ = animate(0.0, 1.0, config(), |_, _, _| {
            *fired.borrow_mut() += 1;
            SpringControls { handle: 1 }
        });
        assert_eq!(*fired.borrow(), 1);
    }
}
