// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Integration phase LAYER 3, DOM GROUP 4 — the PREF fact adapter
//! (INTEGRATION-13). The same DOMAIN-group logic as dom_facts: the
//! `Services.prefs` legs ride the ports as `impl Fn` seams (the
//! census class — INTEGRATION.md §4); this group serves the
//! boolean-pref domains with the shapes VERIFIED at the port call
//! sites (the INTEGRATION-6 lesson — the seam shape rides the
//! PORT):
//!
//! `get_bool_pref: impl FnOnce(&str) -> bool` — the name-only
//! read (library/zen_library.rs:809/:792/:838,
//! library/sections/media.rs:64); an UNKNOWN pref yields false —
//! the RECORDED default (the JS getBoolPref without a default
//! THROWS; the port shape answers bool, so the miss leg is the
//! recorded false — a miss is a trace gap the layer-4 oracle
//! comparison catches).
//!
//! `get_bool_pref: impl FnOnce(&str, bool) -> bool` — the
//! name + DEFAULT read (media.rs:62 `enabled`, :513); an UNKNOWN
//! pref yields the CALLER-SUPPLIED default — the JS
//! getBoolPref(name, default) semantics (the default argument
//! rides the PORT call site, NOT the adapter).
//!
//! `set_bool_pref: impl Fn(&str, bool)` — the WRITE leg
//! (library/zen_library.rs:77/:74/:37 — the dominant shape; the
//! 'static variants at :514/:210 are the same domain). The
//! adapter WRITE IS LIVE (the JS prefs Map semantics — a later
//! get HITS, the WidgetAmbient set-leg precedent) AND records the
//! SetBoolPref action (the name VERBATIM — the port-owned key
//! literals like «zen.library.media.enabled» ride the PORT).
//!
//! The STYLE: one RefCell bundle (the INTEGRATION-9 judo — the
//! values table + the action log in ONE RefCell<PrefState>; every
//! seam closure stays `Fn` (the seam types) while recording; the
//! borrows are SEQUENTIAL — no nested-borrow path).

use std::cell::RefCell;
use std::collections::BTreeMap;

/// One recorded pref write (the sequence IS the observable — the
/// layer-4 equivalence report compares it against the oracle
/// trace: the name + the value VERBATIM — the key literals ride
/// the PORT).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrefAction {
    /// The `Services.prefs.setBoolPref(name, value)` leg.
    SetBoolPref { name: String, value: bool },
}

/// The bundled pref state (the values table + the write log —
/// the INTEGRATION-9 bundle judo; every value type is Debug).
#[derive(Debug, Default)]
struct PrefState {
    values: BTreeMap<String, bool>,
    actions: Vec<PrefAction>,
}

/// The host-side pref ambient: the recorded `Services.prefs`
/// answers + the LIVE write log (one RefCell bundle — the
/// WidgetAmbient precedent; the set leg WRITES the table AND
/// records, the JS prefs Map is live).
#[derive(Debug, Default)]
pub struct PrefAmbient {
    state: RefCell<PrefState>,
}

impl PrefAmbient {
    /// A fresh ambient (the table empty, the log empty — the JS
    /// fresh-prefs state).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Pre-record the oracle pref answer (the trace table: a name
    /// the oracle HAD at run start; the re-record REPLACES).
    pub fn record_pref(&self, name: &str, value: bool) {
        self.state
            .borrow_mut()
            .values
            .insert(name.to_string(), value);
    }

    /// The `get_bool_pref` seam — the NAME-ONLY shape
    /// (`impl FnOnce(&str) -> bool`; library/zen_library.rs:809,
    /// media.rs:64). An UNKNOWN pref yields false — RECORDED (the
    /// JS no-default leg throws; the port shape answers bool).
    #[must_use = "the seam closure"]
    pub fn get_bool_pref_seam(&self) -> impl Fn(&str) -> bool + '_ {
        |name| {
            self.state
                .borrow()
                .values
                .get(name)
                .copied()
                .unwrap_or(false)
        }
    }

    /// The `get_bool_pref` seam — the NAME + DEFAULT shape
    /// (`impl FnOnce(&str, bool) -> bool`; media.rs:62 `enabled`).
    /// An UNKNOWN pref yields the CALLER-SUPPLIED default — the
    /// JS getBoolPref(name, default) semantics (the default
    /// argument rides the PORT call site).
    #[must_use = "the seam closure"]
    pub fn get_bool_pref_default_seam(&self) -> impl Fn(&str, bool) -> bool + '_ {
        |name, default| {
            self.state
                .borrow()
                .values
                .get(name)
                .copied()
                .unwrap_or(default)
        }
    }

    /// The `set_bool_pref` seam (the `impl Fn(&str, bool)`
    /// dominant shape — library/zen_library.rs:77/:74/:37). The
    /// write IS LIVE (a later get HITS — the JS prefs Map
    /// semantics; the WidgetAmbient set-leg precedent) AND
    /// records the action (the name VERBATIM).
    #[must_use = "the seam closure"]
    pub fn set_bool_pref_seam(&self) -> impl Fn(&str, bool) + '_ {
        |name, value| {
            self.state
                .borrow_mut()
                .values
                .insert(name.to_string(), value);
            self.state
                .borrow_mut()
                .actions
                .push(PrefAction::SetBoolPref {
                    name: name.to_string(),
                    value,
                });
        }
    }

    /// The recorded values (a snapshot clone — the trace table
    /// state after the run).
    #[must_use]
    pub fn values(&self) -> BTreeMap<String, bool> {
        self.state.borrow().values.clone()
    }

    /// The recorded action sequence (a snapshot clone — the ORDER
    /// is the observable).
    #[must_use]
    pub fn actions(&self) -> Vec<PrefAction> {
        self.state.borrow().actions.clone()
    }

    /// Reset the ambient (the table AND the log — the next run
    /// starts empty).
    pub fn clear(&self) {
        *self.state.borrow_mut() = PrefState::default();
    }
}
