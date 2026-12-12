// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::media::on_deactivated;
use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn unit_single_delegation_one_call() {
    // The original body is a single delegation — `this.destroy();` —
    // and nothing else.
    let calls = Cell::new(0u32);
    on_deactivated(|| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_seam_models_destroy() {
    // The seam stands in for `destroy()` (Q1932 — DONE in the queue
    // but ported under `settings/lib.rs`, a different carrier; the
    // seam stays opaque per the carrier rule). Model: the seam marks
    // teardown; exactly one mark per invocation.
    let destroyed = Cell::new(false);
    on_deactivated(|| destroyed.set(true));
    assert!(destroyed.get());
}

#[test]
fn domain_repeated_invocations_exhaustive() {
    // Exhaustive invocation-count domain: N invocations delegate
    // exactly N times — one seam call per invocation.
    let calls = Cell::new(0u32);
    for _ in 0..512 {
        on_deactivated(|| calls.set(calls.get() + 1));
    }
    assert_eq!(calls.get(), 512);
}

#[test]
fn edge_no_memoization() {
    // Repeated deactivation events delegate every time — no
    // once-only guard in the port (the original has none at this
    // position; idempotence belongs to `destroy` itself, Q1932).
    let calls = Cell::new(0u32);
    on_deactivated(|| calls.set(calls.get() + 1));
    on_deactivated(|| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 2);
}

#[test]
fn purity_stateless_repeated_stable() {
    // No hidden state: the call count equals the invocation count.
    for round in 0..8u32 {
        let calls = Cell::new(0u32);
        for _ in 0..=round {
            on_deactivated(|| calls.set(calls.get() + 1));
        }
        assert_eq!(calls.get(), round + 1);
    }
}

#[test]
fn family_divergent_sister_pin() {
    // Divergent family x2. Canonical (this port, Q1906): an
    // unconditional single destroy delegation. Sister Q1803
    // (ZenLittleWindowChrome.mjs:451, consumer :74
    // `setTimeout(() => this.#onDeactivated(), 0)`): a guarded
    // shape — an `#isActive` check + focus work, never a destroy
    // delegation. The oracle models both bodies independently; the
    // divergence pin asserts the two contracts never coincide,
    // justifying separate ports and the canonical-name rule (the
    // queue head wins the canonical name).
    fn oracle_canonical(destroy_calls: &mut u32) {
        // models `this.destroy();`
        *destroy_calls += 1;
    }
    fn oracle_sister(is_active: bool, focus_calls: &mut u32) {
        // models the guarded little-window body: focus only when
        // active; never delegates to destroy.
        if is_active {
            *focus_calls += 1;
        }
    }
    let mut canonical_calls = 0;
    oracle_canonical(&mut canonical_calls);
    assert_eq!(canonical_calls, 1);
    let mut focus_calls = 0;
    oracle_sister(true, &mut focus_calls);
    oracle_sister(false, &mut focus_calls);
    assert_eq!(focus_calls, 1);
    // The live port honours the canonical contract:
    let live = Cell::new(0u32);
    on_deactivated(|| live.set(live.get() + 1));
    assert_eq!(live.get(), 1);
}

#[test]
fn security_total_unwind_propagates() {
    // Totality: zero-argument adapter, no input to panic on.
    let calls = Cell::new(0u32);
    on_deactivated(|| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
    // Unwind: a seam panic is NOT caught — it propagates; the
    // original position has no try/catch.
    let result = catch_unwind(AssertUnwindSafe(|| on_deactivated(|| panic!("seam"))));
    assert!(result.is_err());
}
