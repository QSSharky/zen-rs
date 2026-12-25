// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The STARTUP-DELEGATES family wirings — INTEGRATION-186 (the
//! playWindowSweepAnimation delegation cluster — the ONE DONE
//! port of src/zen/common/startup_delegates.rs:
//! play_window_sweep_animation Q0775 (ZenStartup.mjs :231-233)
//! and the Q0828 target position (ZenUpdates.mjs :71). The
//! target body is the DOM/animation side (awaits
//! gZenWorkspaces.promiseInitialized, builds the
//! #zen-update-animation divs, drives requestIdleCallback plus
//! gReduceMotion and gZenUIManager.motion.animate) — NOT
//! modeled (no fabricated DOM); the delegation forwards the
//! async handle VERBATIM.
//!
//! The OPAQUE-HANDLE convention (the B009 ToastShowPromise /
//! B006 send_notify closure-injection precedents): the target is
//! injected as FnOnce; ONE dispatch per call rides the
//! window-sweep-animation leg; the returned SweepAnimationPromise
//! is OPAQUE — the result null. Witness: the family bin
//! zen_common_play_window_sweep_animation_tests (6 tests — the
//! bin IS the contract table).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::common::startup_delegates::{play_window_sweep_animation, SweepAnimationPromise};
use serde_json::Value;
use std::cell::RefCell;

/// The Q0775/Q0828 play_window_sweep_animation wiring — the thin
/// delegation (:231-233): the injected target closure stands in
/// for the imported free function (ZenUpdates.mjs :71 — the
/// async body NOT modeled); the port dispatches it EXACTLY ONCE
/// and forwards the handle VERBATIM (no then/await machinery —
/// the B009 promise-unit precedent); the handle rides OPAQUE —
/// the result null (the identity pin lives in the witness bin).
pub(in crate::host::equivalence) fn wire_startup_delegates_play_window_sweep_animation(
    spec: &TraceSpec,
) -> Verdict {
    let legs = RefCell::new(Vec::<String>::new());
    let _handle = play_window_sweep_animation(|| {
        legs.borrow_mut().push("window-sweep-animation".to_string());
        SweepAnimationPromise
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
