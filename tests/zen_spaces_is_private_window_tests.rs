// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get isPrivateWindow()` —
// `src/zen/spaces/ZenSpaceManager.mjs:774` (Q2674 — size 3):
// `PrivateBrowsingUtils.isWindowPrivate(window)` — ONE ambient FFI
// delegation. Citation: ZenSpaceManager.mjs:774 — the queue row
// Q2674 (own line, exact, no range). Pins from probe b193_probe.js
// P1 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::spaces::is_private_window;
use std::cell::Cell;

/// The IN-TEST reference — an independent delegation model.
fn ref_private(answer: bool, calls: &Cell<usize>) -> bool {
    calls.set(calls.get() + 1);
    answer
}

#[test]
fn unit_true_passthrough() {
    // P1: the FFI answer true passes through.
    let calls = Cell::new(0);
    assert!(is_private_window(|| {
        calls.set(calls.get() + 1);
        true
    }));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_false_passthrough() {
    // P1: the FFI answer false passes through.
    let calls = Cell::new(0);
    assert!(!is_private_window(|| {
        calls.set(calls.get() + 1);
        false
    }));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_seam_called_exactly_once() {
    // P1: EXACTLY ONE FFI call per invocation — no caching, no
    // retry at this position.
    let calls = Cell::new(0);
    let _ = is_private_window(|| {
        calls.set(calls.get() + 1);
        true
    });
    let _ = is_private_window(|| {
        calls.set(calls.get() + 1);
        false
    });
    assert_eq!(calls.get(), 2);
}

#[test]
fn unit_reference_equivalence() {
    // The port's answer + call count equal the IN-TEST reference's.
    let port_calls = Cell::new(0);
    let ref_calls = Cell::new(0);
    for answer in [true, false, true] {
        let port = is_private_window(|| {
            port_calls.set(port_calls.get() + 1);
            answer
        });
        assert_eq!(port, ref_private(answer, &ref_calls));
    }
    assert_eq!(port_calls.get(), ref_calls.get());
    assert_eq!(port_calls.get(), 3);
}

#[test]
fn unit_family_q2675_q2691_operands() {
    // Family pins: the getter's VALUE feeds the two established
    // consumers — `current_window_is_syncing` (Q2675 — the bool
    // operand; a private window blocks the sync state) and
    // `should_close_window` (Q2691 — the compound leg
    // `privateWindowOrDisabled && !isPrivateWindow`).
    let private = is_private_window(|| true);
    assert!(private);
    // Q2675: the private leg alone makes the sync state false.
    assert!(!rewritten_rust::zen::spaces::current_window_is_syncing(
        |_| false,
        None,
        private
    ));
    // Q2691: pwd && !ipw — with the private flag, the compound
    // leg is false even when pwd is true.
    assert!(!rewritten_rust::zen::spaces::should_close_window(
        true,
        |_| false,
        true,
        private
    ));
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the call count tracks invocations
    // exactly (the port holds no state).
    let calls = Cell::new(0);
    for i in 0..1000 {
        let answer = i % 2 == 0;
        assert_eq!(
            is_private_window(|| {
                calls.set(calls.get() + 1);
                answer
            }),
            answer
        );
        assert_eq!(calls.get(), i as usize + 1);
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port forwards ONLY the injected FFI seam — no
    // ambient PrivateBrowsingUtils access at this position (the
    // seam IS the host's window argument), no other data path.
    // No DOM, no panic.
    let ran = Cell::new(false);
    is_private_window(|| {
        ran.set(true);
        false
    });
    assert!(ran.get());
}
