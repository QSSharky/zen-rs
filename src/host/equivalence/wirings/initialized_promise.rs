// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The INITIALIZED-PROMISE family wirings — INTEGRATION-186 (the
//! promiseInitialized getter + the lazy-resolve init cluster —
//! the TWO DONE ports of src/zen/common/initialized_promise.rs:
//! promise_initialized Q0755/Q0764 + init Q0754 — the identical
//! one-member getter of the TWO classes (ZenSessionStore.mjs
//! :17-19 / ZenStartup.mjs :26-28) and the lazy-then resolve
//! wiring (ZenSessionStore.mjs :10-12)).
//!
//! The OPAQUE-HANDLE convention (the B009 ToastShowPromise
//! precedent): both ports touch Promise handles whose internals
//! are NOT modeled — the result field rides null (the handle has
//! NO observable value at the wire position); the identity pins
//! live in the witness bins (zen_common_promise_initialized_tests
//! 6 tests + zen_common_init_tests 7 tests — 13 total; the bins
//! ARE the contract table). The init domain splits by the call
//! field «settle» (the fixture input standing in for the promise
//! state — init itself takes NO arguments): the SETTLED branch
//! fires the forwarded resolve EXACTLY ONCE (probe I3); the
//! NEVER-SETTLED branch leaves it UNCALLED (probe I2); ONE then
//! registration per call (probe I1); ZERO input surface, NO
//! return (probe I4). The prefix «initialized_promise» rides the
//! Rust module name (the profile_migrators precedent); the
//! ambiguous canonical name «init» is NOT re-exported at the
//! common level (the B167 ambiguous-glob lesson) and the wire
//! imports it via the FULL module path.

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::common::initialized_promise::{
    init, promise_initialized, InitializedPromise, InitializedResolve, InitializedResolvers,
};
use serde_json::Value;
use std::cell::RefCell;

// ================================================================
// The getter cell (Q0755 / Q0764 — two classes, one shape)
// ================================================================

/// The Q0755/Q0764 promise_initialized wiring — the identical
/// one-member getter (:17-19 / :26-28): the resolvers carrier is
/// minimal-constructed host-side (the promise + resolve members
/// OBSERVED at ZenSessionStore.mjs :8/:11 and ZenStartup.mjs
/// :18/:128; the reject member is NEVER touched at either
/// position — not fabricated); the handle rides OPAQUE — the
/// result null (the B009 precedent); NO legs (the pure member
/// read).
pub(in crate::host::equivalence) fn wire_initialized_promise_promise_initialized(
    spec: &TraceSpec,
) -> Verdict {
    let resolvers = InitializedResolvers {
        promise: InitializedPromise,
        resolve: InitializedResolve,
    };
    let _handle = promise_initialized(&resolvers);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// The lazy-resolve init cells (Q0754 — settled / never-settled)
// ================================================================

/// The Q0754 init wiring — the lazy-then resolve wiring
/// (ZenSessionStore.mjs:10-12): the port forwards the resolve
/// function AS the then callback; resolve fires ONLY when the
/// then seam calls it, NEVER eagerly (probe I2). The call field
/// «settle» selects the fixture branch: true — the settled
/// promise fires the callback EXACTLY ONCE (probe I3, the
/// initialized-resolve leg); false — the never-settling promise
/// leaves it UNCALLED (probe I2). ONE then registration per call
/// (probe I1); ZERO input surface at the port, NO return
/// (probe I4 — the result null).
pub(in crate::host::equivalence) fn wire_initialized_promise_init(spec: &TraceSpec) -> Verdict {
    let settle: bool = serde_json::from_value(spec.call["settle"].clone())
        .expect("the init trace carries the settle flag");
    let legs = RefCell::new(Vec::<String>::new());
    // The resolve seam is bound FIRST: the port's R generic flows
    // from the second argument, and the then-closure (checked
    // left-to-right) needs R known at its `resolve()` call (the
    // E0282 class — binding the closure first fixes the inference).
    let resolve_seam = || {
        legs.borrow_mut().push("initialized-resolve".to_string());
    };
    init(
        |resolve| {
            legs.borrow_mut()
                .push("promise-initialized-then".to_string());
            if settle {
                resolve();
            }
        },
        resolve_seam,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
