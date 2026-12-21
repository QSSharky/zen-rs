// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Integration-phase LAYER 3 tests — the app group 10 adapter
// (src/host/app_log.rs): the app action log. The adapter SERVES
// recorded oracle facts as the seams the ports take (the shapes
// VERIFIED at the call sites — the INTEGRATION-6 lesson); these
// tests witness the wiring END-TO-END: adapter -> DONE port ->
// recorded/expected observable. Witness fixtures ride the
// probe/batch records (the trace-gap role — the layer-4 oracle
// comparison is the authority).

use rewritten_rust::host::app_log::{AppAction, AppLog};
use rewritten_rust::zen::boosts::on_toggle_invert;

// --- A. THE MARKERS + THE MERGES ----------------------------------------------

#[test]
fn unit_markers_log_in_order() {
    // The TWO pure marker legs (the JS `this.updateButtonToggle
    // Visuals()` FIRST + `this.updateCurrentBoost()` SECOND
    // trailing legs) — the ORDER is the observable.
    let log = AppLog::new();
    log.update_button_toggle_visuals_seam()();
    log.update_current_boost_seam()();
    assert_eq!(
        log.actions(),
        vec![
            AppAction::UpdateButtonToggleVisuals,
            AppAction::UpdateCurrentBoost,
        ],
        "the markers in call order"
    );
}

#[test]
fn invalidate_cached_tabs_both_shapes_merge() {
    // The MERGE by JS method: the ()-form (receiver host-captured
    // -> None) AND the (u64)-form (receiver handle explicit ->
    // Some — finalize_glance_opening Q1251) -> the SAME
    // InvalidateCachedTabs action (the JS method takes NO
    // arguments — the handle is the receiver CONTEXT).
    let log = AppLog::new();
    log.invalidate_cached_tabs_seam()();
    log.invalidate_cached_tabs_handle_seam()(42);
    assert_eq!(
        log.actions(),
        vec![
            AppAction::InvalidateCachedTabs { handle: None },
            AppAction::InvalidateCachedTabs { handle: Some(42) },
        ],
        "BOTH port shapes -> the SAME action, the legs differ"
    );
}

#[test]
fn send_notify_dispatch_shapes_merge() {
    // The MERGE by JS method: the TWO-arg shape (method + msg
    // Option) AND the ONE-arg bare shape (the JS default
    // `msg = null` -> data None — the B224 bare precedent) -> the
    // SAME SendNotifyDispatch action. The method literal rides
    // VERBATIM.
    let log = AppLog::new();
    log.send_notify_dispatch_seam()("selector-picker-picked", Some("ondisable"));
    log.send_notify_dispatch_seam()("zap-state-update", None);
    log.send_notify_dispatch_bare_seam()("zen-boosts-active-change");
    assert_eq!(
        log.actions(),
        vec![
            AppAction::SendNotifyDispatch {
                method: "selector-picker-picked".to_owned(),
                data: Some("ondisable".to_owned()),
            },
            AppAction::SendNotifyDispatch {
                method: "zap-state-update".to_owned(),
                data: None,
            },
            AppAction::SendNotifyDispatch {
                method: "zen-boosts-active-change".to_owned(),
                data: None,
            },
        ],
        "BOTH port shapes -> the SAME action; the bare leg -> None"
    );
}

// --- B. THE LOG LIFECYCLE ------------------------------------------------------

#[test]
fn log_clear_resets() {
    // The reset leg (the next run starts empty).
    let log = AppLog::new();
    log.update_current_boost_seam()();
    log.invalidate_cached_tabs_seam()();
    log.send_notify_dispatch_bare_seam()("t");
    assert_eq!(log.actions().len(), 3);
    log.clear();
    assert!(log.actions().is_empty(), "the clear resets the log");
}

// --- C. THE END-TO-END COMPOSITION --------------------------------------------

#[test]
fn on_toggle_invert_end_to_end() {
    // The END-TO-END composition (boosts/editor_ops.rs:530 —
    // on_toggle_invert, Q0500 DONE): BOTH FnOnce() marker seams
    // ride the SAME AppLog; the observable = the TUPLE (the
    // negation + the conditional flag write) + the marker ORDER
    // (updateButtonToggleVisuals FIRST, updateCurrentBoost SECOND
    // — the JS trailing-leg order). THREE legs: the userAction=
    // true WRITE, the userAction=false KEEP (the member keeps its
    // value), the userAction=None DEFAULT-true write.
    let log = AppLog::new();

    // LEG 1 — userAction Some(true): the flag WRITES (the JS
    // `if (userAction) { ... changeWasMade = true; }` — the
    // DEFAULT userAction=true) + the negation + BOTH markers.
    let (si, cm) = on_toggle_invert(
        true,
        false,
        Some(true),
        log.update_button_toggle_visuals_seam(),
        log.update_current_boost_seam(),
    );
    assert_eq!((si, cm), (false, true), "the negation + the WRITE");
    assert_eq!(
        log.actions(),
        vec![
            AppAction::UpdateButtonToggleVisuals,
            AppAction::UpdateCurrentBoost,
        ],
        "the markers in the JS trailing-leg order"
    );

    // LEG 2 — userAction Some(false): the flag KEEPS (the member
    // keeps its value) + the markers still ride (the trailing
    // legs are UNCONDITIONAL).
    let (si2, cm2) = on_toggle_invert(
        true,
        true,
        Some(false),
        log.update_button_toggle_visuals_seam(),
        log.update_current_boost_seam(),
    );
    assert_eq!((si2, cm2), (false, true), "the negation + the KEEP");
    assert_eq!(
        log.actions().len(),
        4,
        "the markers ACCUMULATE (the legs unconditional)"
    );

    // LEG 3 — userAction None: the DEFAULT true -> the flag
    // WRITES (the unwrap_or(true) domain).
    let (si3, cm3) = on_toggle_invert(
        false,
        false,
        None,
        log.update_button_toggle_visuals_seam(),
        log.update_current_boost_seam(),
    );
    assert_eq!((si3, cm3), (true, true), "the negation + the WRITE");
    assert_eq!(
        log.actions(),
        vec![
            AppAction::UpdateButtonToggleVisuals,
            AppAction::UpdateCurrentBoost,
            AppAction::UpdateButtonToggleVisuals,
            AppAction::UpdateCurrentBoost,
            AppAction::UpdateButtonToggleVisuals,
            AppAction::UpdateCurrentBoost,
        ],
        "SIX markers — the pairs in the JS order x3 legs"
    );
}
