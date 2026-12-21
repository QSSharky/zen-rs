// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Integration phase LAYER 3, GROUP 10 — the APP action log
//! adapter (INTEGRATION-19): the app-domain call markers — the
//! boost-editor trailing legs, the tab-container cache invalidation
//! and the notify dispatch. The group series continues (the
//! observer group 9 precedent — Services.obs); this file is the
//! SEPARATE domain file (the ConsoleLog / ObserverLog precedents —
//! the app actions are NOT the DOM).
//!
//! The app legs ride the ports as `impl Fn` seams (the census
//! class — INTEGRATION.md §4); the shapes are VERIFIED at the
//! DONE-port call sites (the INTEGRATION-6 lesson — the seam shape
//! rides the PORT; the scope check: updateCurrentBoost Q0509 +
//! updateButtonToggleVisuals Q0503 (boosts/editor_ops.rs — the
//! TWELVE / SEVEN marker owners), the invalidateCachedTabs seam
//! owners finishOpeningGlance Q1285 / finalizeGlanceOpening Q1251
//! (glance/manager_lifecycle.rs:563/:1496) + handleTabPin Q1149 /
//! handleTabUnpin Q1150 (folders/tab_event_handlers.rs:587/:653) +
//! on_TabSelect Q1125 (folders/zen_folder.rs:913) +
//! fixTabPositions Q2732 (spaces/manager_getters.rs:2850), the
//! sendNotifyDispatch seam owners onPickerSelection Q0677 /
//! sendNotify Q0690 (boosts/child_ops.rs:40) — ALL DONE).
//!
//! The MERGE by JS method (the console/timer precedents — the port
//! names may differ, the SAME JS method logs the SAME action):
//! `invalidate_cached_tabs` BOTH shapes are the SAME
//! `gBrowser.tabContainer._invalidateCachedTabs()` call — the ()-
//! form ports capture the receiver host-side (the JS ambient
//! `gBrowser.tabContainer`), the (u64)-form port carries the
//! receiver handle EXPLICITLY (finalize_glance_opening —
//! `invalidate_cached_tabs(tab_container)`) -> the ONE
//! InvalidateCachedTabs action with the handle as the Option (the
//! JS method takes NO arguments — the handle is the receiver
//! context, NOT a call argument). `send_notify_dispatch` BOTH
//! shapes are the SAME `this.sendNotify(method, msg = null)` call —
//! the TWO-arg shape carries the msg, the ONE-arg shape is the
//! B224 bare form (the JS default `msg = null` -> the logged data
//! rides None — the add_event_listener bare precedent).
//!
//! The shapes (VERIFIED at the call sites):
//!
//! `update_current_boost: impl FnOnce()` — the
//! `this.updateCurrentBoost()` marker (boosts/editor_ops.rs — the
//! TWELVE owners: on_code_editor_change, on_toggle_invert,
//! reset_boost, on_toggle_disable, on_font_change,
//! on_boost_case_pressed, on_theme_picker_click,
//! on_color_option_change, set_secondary_dot_pos,
//! on_boost_size_pressed, set_dot_pos, shuffle_boost — the TRAILING
//! legs of the editor handlers).
//!
//! `update_button_toggle_visuals: impl FnOnce()` — the
//! `this.updateButtonToggleVisuals()` marker (boosts/editor_ops.rs
//! — the SEVEN owners: on_toggle_invert, on_toggle_disable,
//! on_theme_picker_click, on_mouse_move, set_secondary_dot_pos,
//! update_all_visuals, set_dot_pos — the FIRST trailing leg).
//!
//! `invalidate_cached_tabs: impl FnOnce()` / `impl FnOnce(u64)` —
//! the `_invalidateCachedTabs()` legs (the ()-form x5 + the
//! (u64)-form x1).
//!
//! `send_notify_dispatch: impl FnOnce(&str, Option<&str>)` /
//! `impl Fn(&str)` / `impl FnOnce(&str)` — the `sendNotify` legs
//! (the method literal rides VERBATIM on the PORT — e.g. the
//! SELECTOR_PICKER_PICKED_TOPIC constant; the msg/data Option
//! rides as-given).
//!
//! RECORDED, not served (the separate domains — the module-doc
//! class): the `join` / `path_join` (&str, &str) -> String utility
//! legs (the store_path / store_file_path fact-resolver class — the
//! host wiring decides the native path join; NOT an action log);
//! the SEVEN heterogeneous `open_popup` shapes (the
//! PanelMultiView.openPopup decompositions — the per-shape design
//! pending); the `send_query` mixed domain (the TYPED payloads —
//! ToggleZapModePayload / ZapSelectorAddPayload /
//! ZapSelectorRemovePayload / ZapSelectorClearPayload — plus the
//! primitive forms, the typed class of the generic-error shapes).
//!
//! The STYLE: a plain RefCell log (the ElementLog/ConsoleLog/
//! ObserverLog precedent — ONE field, no bundle needed; every seam
//! closure stays `Fn` while recording — the Fn closures satisfy
//! the FnOnce port constraints).

use std::cell::RefCell;

/// One recorded app action (the sequence IS the observable — the
/// layer-4 equivalence report compares it against the oracle
/// trace: the METHOD + the args VERBATIM in call order — the
/// method literals ride the PORT).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppAction {
    /// The `this.updateCurrentBoost()` marker leg (the editor
    /// trailing leg — NO arguments; the TWELVE owners).
    UpdateCurrentBoost,
    /// The `this.updateButtonToggleVisuals()` marker leg (the
    /// editor FIRST trailing leg — NO arguments; the SEVEN owners).
    UpdateButtonToggleVisuals,
    /// The `gBrowser.tabContainer._invalidateCachedTabs()` leg (the
    /// TWO port shapes MERGE — the ()-form receiver host-captured
    /// rides None; the (u64)-form receiver handle rides Some — the
    /// JS method takes NO arguments, the handle is the receiver
    /// CONTEXT).
    InvalidateCachedTabs { handle: Option<u64> },
    /// The `this.sendNotify(method, msg = null)` leg (the method
    /// literal VERBATIM + the msg/data as-given; the ONE-arg bare
    /// form rides None — the B224 precedent).
    SendNotifyDispatch {
        method: String,
        data: Option<String>,
    },
}

/// The app-action ambient log (the RefCell — every seam closure
/// stays `Fn` while recording; the ElementLog/ConsoleLog/ObserverLog
/// precedent; ONE field — no bundle needed).
#[derive(Debug, Default)]
pub struct AppLog {
    actions: RefCell<Vec<AppAction>>,
}

impl AppLog {
    /// An empty log.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The `update_current_boost` seam (the `impl FnOnce()` marker
    /// shape — boosts/editor_ops.rs, the TWELVE owners; the
    /// `impl Fn` closure satisfies the FnOnce bound).
    #[must_use = "the seam closure"]
    pub fn update_current_boost_seam(&self) -> impl Fn() + '_ {
        || self.push_action(AppAction::UpdateCurrentBoost)
    }

    /// The `update_button_toggle_visuals` seam (the `impl FnOnce()`
    /// marker shape — boosts/editor_ops.rs, the SEVEN owners; the
    /// FIRST trailing leg).
    #[must_use = "the seam closure"]
    pub fn update_button_toggle_visuals_seam(&self) -> impl Fn() + '_ {
        || self.push_action(AppAction::UpdateButtonToggleVisuals)
    }

    /// The `invalidate_cached_tabs` seam — the NO-arg shape
    /// (`impl FnOnce()`; the receiver `gBrowser.tabContainer` is
    /// host-captured — the logged handle rides None; the x5 owners
    /// handleTabPin/handleTabUnpin/on_TabSelect/finishOpeningGlance/
    /// fixTabPositions).
    #[must_use = "the seam closure"]
    pub fn invalidate_cached_tabs_seam(&self) -> impl Fn() + '_ {
        || self.push_action(AppAction::InvalidateCachedTabs { handle: None })
    }

    /// The `invalidate_cached_tabs` seam — the RECEIVER-HANDLE
    /// shape (`impl FnOnce(u64)`; glance/manager_lifecycle.rs:1496
    /// finalize_glance_opening — the receiver handle rides as the
    /// argument; the SAME InvalidateCachedTabs action — the
    /// handle is the receiver context, NOT a call argument).
    #[must_use = "the seam closure"]
    pub fn invalidate_cached_tabs_handle_seam(&self) -> impl Fn(u64) + '_ {
        |handle| {
            self.push_action(AppAction::InvalidateCachedTabs {
                handle: Some(handle),
            })
        }
    }

    /// The `send_notify_dispatch` seam — the TWO-arg shape
    /// (`impl FnOnce(&str, Option<&str>)`; boosts/child_ops.rs:40
    /// on_picker_selection Q0677 — the method literal + the msg
    /// Option ride as-given; the x4 owners).
    #[must_use = "the seam closure"]
    pub fn send_notify_dispatch_seam(&self) -> impl Fn(&str, Option<&str>) + '_ {
        |method, data| {
            self.push_action(AppAction::SendNotifyDispatch {
                method: method.to_string(),
                data: data.map(str::to_owned),
            })
        }
    }

    /// The `send_notify_dispatch` seam — the ONE-arg BARE shape
    /// (`impl Fn(&str)` / `impl FnOnce(&str)`; the JS
    /// `sendNotify(method)` default `msg = null` -> the logged data
    /// rides None — the B224 bare precedent).
    #[must_use = "the seam closure"]
    pub fn send_notify_dispatch_bare_seam(&self) -> impl Fn(&str) + '_ {
        |method| {
            self.push_action(AppAction::SendNotifyDispatch {
                method: method.to_string(),
                data: None,
            })
        }
    }

    /// The recorded action sequence (a snapshot clone — the ORDER
    /// is the observable).
    #[must_use]
    pub fn actions(&self) -> Vec<AppAction> {
        self.actions.borrow().clone()
    }

    /// Reset the log (the next run starts empty).
    pub fn clear(&self) {
        self.actions.borrow_mut().clear();
    }

    fn push_action(&self, action: AppAction) {
        self.actions.borrow_mut().push(action);
    }
}
