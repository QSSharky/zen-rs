// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Integration phase LAYER 3 — the QUERY domain adapter
//! (INTEGRATION-21): the actor-transport `sendQuery` legs — the
//! boost-editor query dispatches (the fire-and-forget markers and
//! the answered queries). The group series continues; this file
//! is the SEPARATE domain file (the observer_log / app_log
//! precedents — the actor transport is NOT the app-action log and
//! NOT the DOM).
//!
//! The query legs ride the ports as `impl Fn` seams (the census
//! class — INTEGRATION.md §4); the shapes are VERIFIED at the
//! DONE-port call sites (the INTEGRATION-6 lesson — the seam shape
//! rides the PORT; the scope check: onInspectorButtonPressed Q0475
//! (boosts/editor_ops.rs:31 — the ()-form; the JS literal
//! «ZenBoost:OpenInspector» is recorded in FINDINGS but does NOT
//! ride the port — the closure-injection precedent),
//! onPickerButtonPressed Q0472 (boosts/editor_ops.rs:81 — the
//! (&str)-form; the PICKER_MODE_TOGGLE_QUERY literal
//! «ZenBoost:TogglePickerMode» rides the PORT),
//! onUpdatePickerButtonVisual Q0477 (boosts/editor_ops.rs:307 —
//! the (&str)-bool form), onUpdateZapButtonVisual Q0476
//! (boosts/editor_ops.rs:1287 — the (str, str)-bool FnMut form),
//! getZapSelectors Q0669 (boosts/child_ops.rs:436 — the
//! (str, str)-u64 form) — ALL DONE).
//!
//! The MIXED census splits by the RETURN: the fire-and-forget
//! forms () / (&str) record the fire (QueryLog — the RefCell log
//! style — the ConsoleLog/ObserverLog/AppLog precedent); the
//! answered forms (&str) -> bool / (str, str) -> bool /
//! (str, str) -> u64 serve the recorded answers (QueryFacts — the
//! BTreeMap fact-table style — the ElementFacts precedent). TWO
//! TYPES in ONE file (the dom_facts.rs ElementFacts + ElementLog
//! precedent — the E0599 lesson: NEVER mix the styles within one
//! type).
//!
//! The MERGE by JS method: the sendQuery ()-form and the (&str)-
//! form are the SAME fire-and-forget dispatch — the ONE QueryFired
//! action with the topic as the Option (the ()-form port carries
//! NO literal — the logged topic rides None; a RECORDED trace gap:
//! the layer-4 oracle trace shows the JS literal, the divergence
//! is recorded NOT fixed).
//!
//! The shapes (VERIFIED at the call sites):
//!
//! `send_query: impl FnOnce()` — the onInspectorButtonPressed
//! ()-form (the fire marker; NO topic rides the port).
//!
//! `send_query: impl FnOnce(&str)` — the onPickerButtonPressed
//! (&str)-form (the topic literal «ZenBoost:TogglePickerMode»
//! rides the PORT — the PICKER_MODE_TOGGLE_QUERY constant; the
//! fire-and-forget leg; the focus_opener_window SECOND leg is the
//! port-side composition).
//!
//! `send_query: impl FnOnce(&str) -> bool` — the
//! onUpdatePickerButtonVisual form (the topic
//! «ZenBoost:SelectorPickerModeEnabled» rides the PORT; the
//! ANSWERED query — the result feeds the set_attribute «true»/
//! «false» STRING legs).
//!
//! `mut send_query: impl FnMut(&str, &str) -> bool` — the
//! onUpdateZapButtonVisual form (the topics «ZenBoost:ZapModeEnabled»
//! / «ZenBoost:ZapModeAny» + the mode «zap»/«focus» ride the
//! PORT; the loop x2 modes x2 topics; the truthiness is port-side).
//!
//! `send_query: impl FnOnce(&str, &str) -> u64` — the
//! getZapSelectors form (the topic «ZenBoost:GetZapSelectors» +
//! the plain domain string ride the PORT; the Promise result rides
//! as the opaque handle; the falsy guard NEVER runs the query).
//!
//! RECORDED, not served (the typed class): the FIVE typed-payload
//! legs — onZapButtonPressed Q0470 / onFocusButtonPressed Q0471
//! (ToggleZapModePayload { mode }) + addZapSelector Q0678
//! (ZapSelectorAddPayload) + clearZapSelectors Q0679
//! (ZapSelectorClearPayload) + removeZapSelector Q0680
//! (ZapSelectorRemovePayload) — the typed class of the
//! generic-error shapes.
//!
//! The MISS domains CONVERGE (the dom_facts precedent — the
//! unrecorded key reads the same as the recorded-false/zero one):
//! an unrecorded topic/mode reads false; an unrecorded selectors
//! pair reads 0 (the null-handle convention); a miss is a trace
//! gap the layer-4 oracle comparison catches.

use std::cell::RefCell;
use std::collections::BTreeMap;

// --- A. QUERY FACTS (the answered-query tables) -----------------------------

/// The recorded query answers: the mode table (the topic -> bool
/// pairs — the (&str)-bool form, the
/// «ZenBoost:SelectorPickerModeEnabled» domain), the zap-mode
/// table (the (topic, mode) -> bool pairs — the (str, str)-bool
/// form, the «ZenBoost:ZapModeEnabled» / «ZenBoost:ZapModeAny»
/// topics x the «zap»/«focus» modes) and the selectors table (the
/// (topic, domain) -> handle pairs — the (str, str)-u64 form, the
/// «ZenBoost:GetZapSelectors» domain). The keys ride VERBATIM (the
/// literals are PORT-OWNED domains); the re-record REPLACES.
#[derive(Debug, Clone, Default)]
pub struct QueryFacts {
    mode_enabled: BTreeMap<String, bool>,
    zap_modes: BTreeMap<(String, String), bool>,
    zap_selectors: BTreeMap<(String, String), u64>,
}

impl QueryFacts {
    /// An empty fact table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record the oracle (&str)-bool answer (the topic + the
    /// enabled flag; the re-record REPLACES).
    pub fn record_mode_enabled(&mut self, topic: &str, enabled: bool) {
        self.mode_enabled.insert(topic.to_string(), enabled);
    }

    /// Record the oracle (str, str)-bool answer (the topic + the
    /// mode + the enabled flag; the re-record REPLACES).
    pub fn record_zap_mode(&mut self, topic: &str, mode: &str, enabled: bool) {
        self.zap_modes
            .insert((topic.to_string(), mode.to_string()), enabled);
    }

    /// Record the oracle (str, str)-u64 answer (the topic + the
    /// plain domain + the opaque list handle; the re-record
    /// REPLACES).
    pub fn record_zap_selectors(&mut self, topic: &str, domain: &str, handle: u64) {
        self.zap_selectors
            .insert((topic.to_string(), domain.to_string()), handle);
    }

    /// The (&str) -> bool seam (the onUpdatePickerButtonVisual
    /// form — the topic rides the PORT VERBATIM). An UNRECORDED
    /// topic yields false — the RECORDED default (a miss is a
    /// trace gap).
    #[must_use = "the seam closure"]
    pub fn mode_enabled_seam(&self) -> impl Fn(&str) -> bool + '_ {
        |topic| self.mode_enabled.get(topic).copied().unwrap_or(false)
    }

    /// The (str, str) -> bool seam (the onUpdateZapButtonVisual
    /// form — the topics + the modes ride the PORT VERBATIM; the
    /// `impl Fn` closure satisfies the port-side FnMut bound). An
    /// UNRECORDED pair yields false — RECORDED (the port-side
    /// truthiness `enabled || any` reads the recorded legs).
    #[must_use = "the seam closure"]
    pub fn zap_mode_seam(&self) -> impl Fn(&str, &str) -> bool + '_ {
        |topic, mode| {
            self.zap_modes
                .get(&(topic.to_string(), mode.to_string()))
                .copied()
                .unwrap_or(false)
        }
    }

    /// The (str, str) -> u64 seam (the getZapSelectors form — the
    /// topic + the plain domain ride the PORT VERBATIM). An
    /// UNRECORDED pair yields 0 — the null-handle convention (the
    /// same leg as the dom_facts query domains; a miss is a trace
    /// gap).
    #[must_use = "the seam closure"]
    pub fn zap_selectors_seam(&self) -> impl Fn(&str, &str) -> u64 + '_ {
        |topic, domain| {
            self.zap_selectors
                .get(&(topic.to_string(), domain.to_string()))
                .copied()
                .unwrap_or(0)
        }
    }
}

// --- B. QUERY LOG (the fire-and-forget observables) -------------------------

/// One recorded query fire (the sequence IS the observable — the
/// layer-4 equivalence report compares it against the oracle
/// trace: the fire in call order; the topic literal rides the PORT
/// where the port shape carries it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryAction {
    /// The fire-and-forget `sendQuery` leg (the MERGE — the ()-form
    /// port carries NO literal -> the topic rides None, the
    /// RECORDED trace gap; the (&str)-form carries the topic
    /// VERBATIM).
    QueryFired { topic: Option<String> },
}

/// The query-fire ambient log (the RefCell — every seam closure
/// stays `Fn` while recording; the ConsoleLog/ObserverLog/AppLog
/// precedent; ONE field — no bundle needed).
#[derive(Debug, Default)]
pub struct QueryLog {
    actions: RefCell<Vec<QueryAction>>,
}

impl QueryLog {
    /// An empty log.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The `send_query` seam — the (&str)-form (the fire-and-
    /// forget dispatch WITH the topic literal —
    /// boosts/editor_ops.rs:81 onPickerButtonPressed Q0472; the
    /// `impl Fn` closure satisfies the FnOnce bound).
    #[must_use = "the seam closure"]
    pub fn send_query_seam(&self) -> impl Fn(&str) + '_ {
        |topic| {
            self.actions.borrow_mut().push(QueryAction::QueryFired {
                topic: Some(topic.to_string()),
            })
        }
    }

    /// The `send_query` seam — the ()-form BARE (the fire marker
    /// — boosts/editor_ops.rs:31 onInspectorButtonPressed Q0475;
    /// the port carries NO literal -> the logged topic rides None,
    /// the RECORDED trace gap — the JS literal «ZenBoost:OpenInspector»
    /// is FINDINGS-recorded, the layer-4 oracle comparison is the
    /// authority).
    #[must_use = "the seam closure"]
    pub fn send_query_bare_seam(&self) -> impl Fn() + '_ {
        || {
            self.actions
                .borrow_mut()
                .push(QueryAction::QueryFired { topic: None })
        }
    }

    /// The recorded fire sequence (a snapshot clone — the ORDER is
    /// the observable).
    #[must_use]
    pub fn actions(&self) -> Vec<QueryAction> {
        self.actions.borrow().clone()
    }

    /// Reset the log (the next run starts empty).
    pub fn clear(&self) {
        self.actions.borrow_mut().clear();
    }
}
