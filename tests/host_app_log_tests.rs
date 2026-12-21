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
use rewritten_rust::zen::boosts::{on_toggle_invert, open_advanced_color_options};
use rewritten_rust::zen::library::open_actions;
use rewritten_rust::zen::spaces::on_profile_command;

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

// --- D. THE OPENPOPUP MERGE (the INTEGRATION-20 extension) ---------------------

#[test]
fn open_popup_all_seven_shapes_merge() {
    // The MERGE by the JS method: ALL SEVEN port shapes are the
    // SAME PanelMultiView.openPopup(...) call — the ONE OpenPopup
    // action keeps the shape distinctions via the Options (a None
    // field = the port shape CARRIES NO SUCH ARGUMENT); the x/y
    // offsets coerce to i64 (the observed literals are integer
    // pixels — the u64/i32 casts value-preserving).
    let log = AppLog::new();
    log.open_popup_actions_seam()(77, 88, "after_end", 0, 0, true, false, 99);
    log.open_popup_profiles_seam()(10, "after_start");
    log.open_popup_more_actions_seam()(20, 30, "after_start");
    log.open_popup_move_tabs_seam()(40, 50, "after_start", 0, 0, true);
    log.open_popup_screenshot_seam()(60, "after_end", 0, 4);
    log.open_popup_receive_info_seam()(70, "bottomcenter topcenter", 0, 0, true, false, 80);
    log.open_popup_advanced_color_seam()(90, 100, "bottomcenter topcenter", 0, 2);
    assert_eq!(
        log.actions(),
        vec![
            AppAction::OpenPopup {
                receiver: Some(77),
                anchor: 88,
                position: "after_end".to_owned(),
                x: Some(0),
                y: Some(0),
                context_menu: Some(true),
                attributes_override: Some(false),
                event: Some(99),
            },
            AppAction::OpenPopup {
                receiver: None,
                anchor: 10,
                position: "after_start".to_owned(),
                x: None,
                y: None,
                context_menu: None,
                attributes_override: None,
                event: None,
            },
            AppAction::OpenPopup {
                receiver: Some(20),
                anchor: 30,
                position: "after_start".to_owned(),
                x: None,
                y: None,
                context_menu: None,
                attributes_override: None,
                event: None,
            },
            AppAction::OpenPopup {
                receiver: Some(40),
                anchor: 50,
                position: "after_start".to_owned(),
                x: Some(0),
                y: Some(0),
                context_menu: Some(true),
                attributes_override: None,
                event: None,
            },
            AppAction::OpenPopup {
                receiver: None,
                anchor: 60,
                position: "after_end".to_owned(),
                x: Some(0),
                y: Some(4),
                context_menu: None,
                attributes_override: None,
                event: None,
            },
            AppAction::OpenPopup {
                receiver: None,
                anchor: 70,
                position: "bottomcenter topcenter".to_owned(),
                x: Some(0),
                y: Some(0),
                context_menu: Some(true),
                attributes_override: Some(false),
                event: Some(80),
            },
            AppAction::OpenPopup {
                receiver: Some(90),
                anchor: 100,
                position: "bottomcenter topcenter".to_owned(),
                x: Some(0),
                y: Some(2),
                context_menu: None,
                attributes_override: None,
                event: None,
            },
        ],
        "SEVEN shapes -> SEVEN actions; the distinctions preserved"
    );
}

#[test]
fn open_actions_end_to_end() {
    // The END-TO-END composition (library/sections/spaces.rs:278 —
    // open_actions, Q1750 DONE): the TWO legs — the get leg (the
    // menu id literal VERBATIM «zenWorkspaceMoreActions»,
    // camelCase) + the openPopup leg with ALL SEVEN arguments (the
    // receiver = the get result; the placement «after_end»; the
    // offsets 0/0; the flags isContextMenu=true /
    // attributesOverride=false; the event handle).
    let log = AppLog::new();
    let ids = std::cell::RefCell::new(Vec::new());
    open_actions(
        88,
        99,
        |id| {
            ids.borrow_mut().push(id.to_owned());
            77
        },
        log.open_popup_actions_seam(),
    );
    assert_eq!(*ids.borrow(), vec!["zenWorkspaceMoreActions".to_owned()]);
    assert_eq!(
        log.actions(),
        vec![AppAction::OpenPopup {
            receiver: Some(77),
            anchor: 88,
            position: "after_end".to_owned(),
            x: Some(0),
            y: Some(0),
            context_menu: Some(true),
            attributes_override: Some(false),
            event: Some(99),
        }],
        "the receiver = the get leg result; ALL SEVEN args ride"
    );
}

#[test]
fn open_advanced_color_options_end_to_end() {
    // The END-TO-END composition (boosts/editor_ops.rs:441 —
    // open_advanced_color_options, Q0490 DONE): the TWO legs —
    // the get leg (the panel id literal VERBATIM, five segments,
    // hyphenated) + the openPopup leg (the receiver EXPLICIT —
    // the panel handle; the placement «bottomcenter topcenter» +
    // the offsets 0/2).
    let log = AppLog::new();
    let ids = std::cell::RefCell::new(Vec::new());
    open_advanced_color_options(
        55,
        |id| {
            ids.borrow_mut().push(id.to_owned());
            66
        },
        log.open_popup_advanced_color_seam(),
    );
    assert_eq!(
        *ids.borrow(),
        vec!["zen-boost-advanced-color-options-panel".to_owned()]
    );
    assert_eq!(
        log.actions(),
        vec![AppAction::OpenPopup {
            receiver: Some(66),
            anchor: 55,
            position: "bottomcenter topcenter".to_owned(),
            x: Some(0),
            y: Some(2),
            context_menu: None,
            attributes_override: None,
            event: None,
        }],
        "the receiver = the get leg result; the offsets 0/2"
    );
}

#[test]
fn on_profile_command_end_to_end() {
    // The END-TO-END composition (spaces/space_creation.rs:144 —
    // on_profile_command, Q2611 DONE): the MINIMAL 2-arg port —
    // the position literal VERBATIM «after_start»; the receiver
    // HOST-captured (this.profilesPopup) -> the logged receiver
    // None.
    let log = AppLog::new();
    on_profile_command(10, log.open_popup_profiles_seam());
    assert_eq!(
        log.actions(),
        vec![AppAction::OpenPopup {
            receiver: None,
            anchor: 10,
            position: "after_start".to_owned(),
            x: None,
            y: None,
            context_menu: None,
            attributes_override: None,
            event: None,
        }],
        "the MINIMAL form — the receiver None"
    );
}
