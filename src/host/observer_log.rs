// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Integration phase LAYER 3, GROUP 9 — the OBSERVER write log
//! adapter (INTEGRATION-18): the `Services.obs` domain (the Mozilla
//! observer service — addObserver / notifyObservers / removeObserver
//! legs). The group series continues (the dom_facts.rs groups 1-8
//! precedent); this file is the SEPARATE domain file (the
//! ConsoleLog / TimerLog precedent — Services.obs is NOT the DOM).
//!
//! The observer legs ride the ports as `impl Fn` seams (the census
//! class — INTEGRATION.md §4); the shapes are VERIFIED at the
//! DONE-port call sites (the INTEGRATION-6 lesson — the seam shape
//! rides the PORT; the scope check: Q2097 init / Q2098 uninit
//! (sessionstore/zen_window_sync.rs:117/:146), Q1717
//! connectedCallback / Q1718 disconnectedCallback (library/sections/
//! spaces_lifecycle.rs:73/:137), Q1219 onUnload + setupObservers
//! (glance/manager_lifecycle.rs:281/:821), Q0662 didDestroy (boosts/
//! parent_ops.rs:81), Q0455 killOtherEditorInstances / Q0550 notify
//! (boosts/editor_ops.rs:263, boosts/manager_ops.rs:826), Q0453
//! uninit / Q0478 addPickerObserver / Q0479 removePickerObserver
//! (boosts/editor_ops.rs:338/:363/:4126), Q2490 handleDarkModeChange
//! (spaces/gradient_generator.rs:239) — ALL DONE). The boosts
//! update_boost / make_boost_active_for_domain /
//! toggle_boost_active_for_domain owners COMPOSE the Q0550 notify
//! port directly (NOT seams — the JS `this.notify()` composition).
//!
//! The MERGE by JS method (the console/timer precedents — the port
//! names may differ, the SAME JS method logs the SAME action): the
//! THREE port shapes per method converge — the (u64, &str) leg
//! carries the subject handle, the (&str) leg is the B171
//! CAPTURE-FORM (the JS `this` subject is host-captured; the logged
//! subject rides None — the B224 bare precedent of the group-3
//! add_event_listener two-arg leg; the FINDINGS-recorded alternative
//! at editor_ops.rs:4112). The topic literals ride VERBATIM on the
//! PORT side («quit-application-requested»,
//! «browser-window-before-show», «sessionstore-windows-restored»,
//! «zen-theme-change», «zen-boosts-update», «selector-picker-picked»).
//!
//! The shapes (VERIFIED at the call sites):
//!
//! `add_observer: impl FnOnce(u64, &str)` — the
//! `Services.obs.addObserver(observer, topic)` leg
//! (spaces_lifecycle.rs:73 connected_callback — the
//! `this.#observer` handle rides).
//!
//! `add_observer: impl FnMut(&str)` / `impl FnOnce(&str)` — the
//! `addObserver(this, topic)` capture-form legs (zen_window_sync.rs:117
//! init — the FnMut loop over the OBSERVING list;
//! manager_lifecycle.rs:281 setup_observers; editor_ops.rs:338
//! add_picker_observer). The `impl Fn` closure satisfies the
//! FnMut/FnOnce port bounds.
//!
//! `notify_observers: impl FnOnce(Option<u64>, &str)` / `impl
//! FnMut(...)` — the `notifyObservers(subject, topic)` legs (the
//! Option rides as-given — the JS null = None; editor_ops.rs:263
//! kill_other_editor_instances, manager_ops.rs:826 notify,
//! manager_ops.rs:1122 update_boost, editor_ops.rs:282
//! disable_all_pickers — the FnMut bound).
//!
//! `notify_observers: impl FnOnce(&str)` — the capture-form leg
//! (gradient_generator.rs:239 handle_dark_mode_change — the JS
//! `notifyObservers(null, "zen-theme-change")`; the subject rides
//! None).
//!
//! `remove_observer: impl Fn(u64, &str)` / `impl FnOnce(u64, &str)`
//! — the `removeObserver(observer, topic)` legs (editor_ops.rs:4126
//! uninit — the self-handle rides ALL SIX topic legs (probe
//! H3); parent_ops.rs:81 did_destroy; spaces_lifecycle.rs:137
//! disconnected_callback).
//!
//! `remove_observer: impl FnMut(&str)` / `impl FnOnce(&str)` — the
//! capture-form legs (zen_window_sync.rs:146 uninit;
//! manager_lifecycle.rs:821 on_unload; editor_ops.rs:363
//! remove_picker_observer — the Q0479 DONE port; the B171
//! alternative recorded in FINDINGS at editor_ops.rs:4112).
//!
//! RECORDED, not served (the separate subsystems/domains): the
//! ResizeObserver DOM legs (`observe(u64)` / `resize_observe(u64)`
//! — `this.#resizeObserver.observe(this)`, space_element.rs;
//! `disconnect_observer(u64)`; the TYPED
//! `new_observer(Box<dyn Fn(&[u64]) + 'static>, u64, f64) -> u64`
//! — the typed domain, the same class as the generic-error shapes);
//! the app observer lifecycle (marketplace.rs add_prefs_observer /
//! remove_prefs_observer — the ()-legs; manager_lifecycle.rs
//! setup_observers / set_observer(u64) — the host-wired DONE-port
//! calls + the flag writes; the group-8 app domains
//! remove_highlight / remove_picker_observer /
//! remove_event_listeners_dispatch — recorded in dom_facts.rs).
//!
//! The STYLE: a plain RefCell log (the ElementLog/ConsoleLog
//! precedent — ONE field, no bundle needed; every seam closure
//! stays `Fn` while recording — the Fn closures satisfy the
//! FnMut/FnOnce port constraints).

use std::cell::RefCell;

/// One recorded observer-service call (the sequence IS the
/// observable — the layer-4 equivalence report compares it against
/// the oracle trace: the METHOD (add/notify/remove) + the subject
/// (None = the JS null / the B171 host-captured `this`) + the topic
/// VERBATIM in call order — the topic literals ride the PORT).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObserverAction {
    /// The `Services.obs.addObserver(subject, topic)` leg (the
    /// THREE port shapes converge — the (u64, &str) subject leg and
    /// the (&str) capture-form leg; the SAME action).
    AddObserver { subject: Option<u64>, topic: String },
    /// The `Services.obs.notifyObservers(subject, topic)` leg (the
    /// JS null subject = None; the capture-form leg rides None).
    NotifyObservers { subject: Option<u64>, topic: String },
    /// The `Services.obs.removeObserver(subject, topic)` leg (the
    /// capture-form legs ride None — the B224 bare precedent).
    RemoveObserver { subject: Option<u64>, topic: String },
}

/// The observer-service ambient log (the RefCell — every seam
/// closure stays `Fn` while recording; the ElementLog/ConsoleLog
/// precedent; ONE field — no bundle needed).
#[derive(Debug, Default)]
pub struct ObserverLog {
    actions: RefCell<Vec<ObserverAction>>,
}

impl ObserverLog {
    /// An empty log.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The `add_observer` seam — the SUBJECT-carrying shape
    /// (`impl FnOnce(u64, &str)`; spaces_lifecycle.rs:73
    /// connected_callback, Q1717 — the `this.#observer` handle
    /// rides; the `impl Fn` closure satisfies the FnOnce bound).
    #[must_use = "the seam closure"]
    pub fn add_observer_seam(&self) -> impl Fn(u64, &str) + '_ {
        |subject, topic| {
            self.push_action(ObserverAction::AddObserver {
                subject: Some(subject),
                topic: topic.to_string(),
            })
        }
    }

    /// The `add_observer` seam — the CAPTURE-FORM shape
    /// (`impl Fn(&str)`; zen_window_sync.rs:117 init Q2097 — the
    /// FnMut OBSERVING loop, manager_lifecycle.rs:281
    /// setup_observers, editor_ops.rs:338 add_picker_observer
    /// Q0478 — the JS `addObserver(this, topic)`; the subject is
    /// host-captured, the logged subject rides None — the B224
    /// bare precedent).
    #[must_use = "the seam closure"]
    pub fn add_observer_bare_seam(&self) -> impl Fn(&str) + '_ {
        |topic| {
            self.push_action(ObserverAction::AddObserver {
                subject: None,
                topic: topic.to_string(),
            })
        }
    }

    /// The `notify_observers` seam — the OPTION-SUBJECT shape
    /// (`impl Fn(Option<u64>, &str)` / the FnMut bound;
    /// editor_ops.rs:263 kill_other_editor_instances Q0455,
    /// manager_ops.rs:826 notify Q0550, manager_ops.rs:1122
    /// update_boost, editor_ops.rs:282 disable_all_pickers — the
    /// subject rides AS GIVEN; the JS null = None).
    #[must_use = "the seam closure"]
    pub fn notify_observers_option_seam(&self) -> impl Fn(Option<u64>, &str) + '_ {
        |subject, topic| {
            self.push_action(ObserverAction::NotifyObservers {
                subject,
                topic: topic.to_string(),
            })
        }
    }

    /// The `notify_observers` seam — the CAPTURE-FORM shape
    /// (`impl Fn(&str)`; gradient_generator.rs:239
    /// handle_dark_mode_change Q2490 — the JS
    /// `notifyObservers(null, "zen-theme-change")`; the subject
    /// rides None).
    #[must_use = "the seam closure"]
    pub fn notify_observers_bare_seam(&self) -> impl Fn(&str) + '_ {
        |topic| {
            self.push_action(ObserverAction::NotifyObservers {
                subject: None,
                topic: topic.to_string(),
            })
        }
    }

    /// The `remove_observer` seam — the SUBJECT-carrying shape
    /// (`impl Fn(u64, &str)` / the FnOnce bound; editor_ops.rs:4126
    /// uninit Q0453 — the self-handle rides ALL SIX topic
    /// legs (probe H3), parent_ops.rs:81 did_destroy Q0662,
    /// spaces_lifecycle.rs:137 disconnected_callback Q1718).
    #[must_use = "the seam closure"]
    pub fn remove_observer_seam(&self) -> impl Fn(u64, &str) + '_ {
        |subject, topic| {
            self.push_action(ObserverAction::RemoveObserver {
                subject: Some(subject),
                topic: topic.to_string(),
            })
        }
    }

    /// The `remove_observer` seam — the CAPTURE-FORM shape
    /// (`impl Fn(&str)`; zen_window_sync.rs:146 uninit Q2098 — the
    /// FnMut OBSERVING loop, manager_lifecycle.rs:821 on_unload
    /// Q1219, editor_ops.rs:363 remove_picker_observer Q0479 — the
    /// JS `removeObserver(this, topic)`; the subject is
    /// host-captured, the logged subject rides None — the B171
    /// capture-form / FINDINGS-recorded alternative, the B224 bare
    /// precedent).
    #[must_use = "the seam closure"]
    pub fn remove_observer_bare_seam(&self) -> impl Fn(&str) + '_ {
        |topic| {
            self.push_action(ObserverAction::RemoveObserver {
                subject: None,
                topic: topic.to_string(),
            })
        }
    }

    /// The recorded action sequence (a snapshot clone — the ORDER
    /// is the observable).
    #[must_use]
    pub fn actions(&self) -> Vec<ObserverAction> {
        self.actions.borrow().clone()
    }

    /// Reset the log (the next run starts empty).
    pub fn clear(&self) {
        self.actions.borrow_mut().clear();
    }

    fn push_action(&self, action: ObserverAction) {
        self.actions.borrow_mut().push(action);
    }
}
