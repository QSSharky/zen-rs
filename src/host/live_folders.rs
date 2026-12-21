// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Adapter family 6 — LIVE FOLDERS seams (the layer-1 catalog
//! closure classes, INTEGRATION.md §2: the two live_folders files —
//! live_folder.rs 4 sites + manager_ops.rs 11 sites).
//!
//! Same FACT-RESOLVER pattern as families 3-5: the adapters SERVE
//! recorded oracle facts (and the ambient-mutable observables) as
//! the closures the ports take as seams; an unknown fact yields the
//! RECORDED default (None / 0 / "" / a reconstructed identity) — a
//! miss is a trace gap the layer-4 oracle comparison catches. The
//! adapters NEVER guess.
//!
//! Seam classes:
//! A. `FolderAmbient` — the manager-side ambient (manager_ops.rs):
//!    the dispatch ACTION log (Stop / Start / ButtonClick — the id
//!    IS the key; the ORDER is the observable — the observe
//!    wake_notification stop→start adjacency, the O1 pin) + the
//!    fact tables for the save_state fan-out (get_folder_for_live_
//!    folder, get_tabs, get_attribute, serialize — the SS pins) +
//!    the sync pair (serialize_state / constructor_type — the S2-S5
//!    pins) + the adopt registry trio (registry_get /
//!    construct_provider / start_provider — the D2/D6/D8/D10 pins).
//!    `LiveFolder` carries NO Clone derive (the ported-crate canons
//!    — structure fixed), so the construct_provider seam RECONSTRUCTS
//!    the folder from the recorded identity (folder_id + folder_type)
//!    with a fresh manager handle — RECORDED: the constructed
//!    identity IS the observable at this layer (the state details
//!    ride the input carrier, not the fact); the last RECEIVED ctor
//!    state is kept for the D6 witness (the port-side spread-clone
//!    runs apply_default_state_values — Q1857 DONE — before the
//!    seam; the received values ARE the witness). The item-side
//!    `stop` task disarm counter rides here too (the B410 observe-
//!    stop counterpart — the manager observer calls stop per
//!    folder; the item-side Q1829 null gate).
//! B. `EncodingFacts` — the item-side charset resolvers
//!    (live_folder.rs): the validate seam (the TextDecoder
//!    `.encoding` domain — the label -> Option<String> table; a
//!    RECORDED null AND a miss both serve None — observationally
//!    identical legs) and the decode_head seam (the 8KB head slice
//!    -> String table; the miss serves "" — the RECORDED default).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::sync::Arc;

use crate::zen::live_folders::manager_ops::SyncableState;
use crate::zen::live_folders::{
    FolderStateValues, LiveFolder, LiveFolderState, TabsState, ZenLiveFoldersManager,
};

// --- A. FOLDER AMBIENT ---------------------------------------------------

/// One recorded manager-side folder action (the sequence IS the
/// observable — the layer-4 equivalence report compares it against
/// the oracle trace: the observe wake_notification stop→start
/// adjacency + the on_action_button_click dispatch, with the VERBATIM
/// args).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderAction {
    /// The `liveFolder.stop()` leg (the Q1842 observe — the per-
    /// folder stop BEFORE the start; the O1 adjacency pin).
    Stop { id: String },
    /// The `liveFolder.start()` leg (the Q1842 observe + the Q1850
    /// adopt tail — the D8 set→start order pin).
    Start { id: String },
    /// The `stack.onActionButtonClick(l10nId)` dispatch (the Q1846
    /// leg — the l10n attribute rides as `None` when the JS
    /// getAttribute returned null; the A6 zero-reads-on-miss pin).
    ButtonClick { id: String, l10n: Option<String> },
}

/// The nine fact tables + the ctor-state witness as ONE bundle (the
/// layer-boundary thermo-nuclear review judo — INTEGRATION-9: the
/// module doc already claimed "one RefCell bundle"; eleven separate
/// RefCells were eleven moving pieces and `clear` eleven lines).
/// Every value type is Debug (the ambient derives it).
#[derive(Debug, Default)]
struct FolderTables {
    folder_for: BTreeMap<String, u64>,
    tabs: BTreeMap<u64, Vec<u64>>,
    attribute: BTreeMap<(u64, String), String>,
    serialized: BTreeMap<String, u64>,
    syncable_state: BTreeMap<String, SyncableState>,
    ctor_type: BTreeMap<String, String>,
    registry: BTreeMap<Option<String>, u64>,
    constructed: BTreeMap<(u64, String), String>,
    last_ctor_state: Option<FolderStateValues>,
}

/// The live-folders host ambient: the action log, the disarm counter
/// and the bundled fact tables (three RefCells — every seam closure
/// stays `Fn` (the seam types) while recording; the B415 clock-
/// handle pattern; the borrows are SEQUENTIAL — a seam closure
/// finishes before the next record/observe call, no nested-borrow
/// path).
#[derive(Debug, Default)]
pub struct FolderAmbient {
    actions: RefCell<Vec<FolderAction>>,
    disarms: RefCell<usize>,
    tables: RefCell<FolderTables>,
}

impl FolderAmbient {
    /// A fresh ambient (every table empty — the JS fresh-manager
    /// state).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    // --- fact recorders (the trace tables) ---

    /// Record the oracle `getFolderForLiveFolder` answer (the Q1864
    /// save_state leg — the live-folder id -> the browser folder
    /// handle; Q1859 NOT_STARTED reads ONLY the id).
    pub fn record_folder_for(&self, live_folder_id: &str, folder_handle: u64) {
        self.tables
            .borrow_mut()
            .folder_for
            .insert(live_folder_id.to_string(), folder_handle);
    }

    /// Record the oracle `folder.tabs` collection (the Q1864 leg —
    /// the tab handles ride the seam; the DOM collection is host
    /// domain).
    pub fn record_tabs(&self, folder_handle: u64, tabs: Vec<u64>) {
        self.tables.borrow_mut().tabs.insert(folder_handle, tabs);
    }

    /// Record the oracle `tab.getAttribute(name)` answer (the Q1864
    /// leg — the attribute name rides VERBATIM: "zen-live-folder-
    /// item-id" / "zen-show-sublabel"; a RECORDED null is the
    /// ABSENCE of the key — the SS7 pin: the null must survive as
    /// None, never become "").
    pub fn record_attribute(&self, tab: u64, name: &str, value: &str) {
        self.tables
            .borrow_mut()
            .attribute
            .insert((tab, name.to_string()), value.to_string());
    }

    /// Record the oracle `liveFolder.serialize()` handle (the Q1864
    /// leg — the data rides as the OPAQUE u64 — the Q1863 doc:
    /// «the data rides as an opaque handle»; keyed by the live-
    /// folder id the loop iterates).
    pub fn record_serialized(&self, live_folder_id: &str, data: u64) {
        self.tables
            .borrow_mut()
            .serialized
            .insert(live_folder_id.to_string(), data);
    }

    /// Record the oracle `liveFolder.serialize().state` carrier
    /// (the Q1849 get_syncable_folder_data leg — the owned
    /// spread-copy carrier; the port deletes the two keys itself —
    /// the recorded value is the PRE-delete state, the S4 pin).
    pub fn record_syncable_state(&self, live_folder_id: &str, state: SyncableState) {
        self.tables
            .borrow_mut()
            .syncable_state
            .insert(live_folder_id.to_string(), state);
    }

    /// Record the oracle `liveFolder.constructor.type` answer (the
    /// Q1849 leg — the CLASS-STATIC read, NOT the instance `type_`
    /// field; the S2b/S5 pins).
    pub fn record_constructor_type(&self, live_folder_id: &str, type_: &str) {
        self.tables
            .borrow_mut()
            .ctor_type
            .insert(live_folder_id.to_string(), type_.to_string());
    }

    /// Record the oracle `registry.get(type)` answer (the Q1850
    /// adopt leg — the provider CLASS handle; `None` mirrors the
    /// JS undefined — the D2/D4 pins; the key domain: the type
    /// string OR the undefined leg).
    pub fn record_registry(&self, provider_type: Option<&str>, class: u64) {
        self.tables
            .borrow_mut()
            .registry
            .insert(provider_type.map(str::to_owned), class);
    }

    /// Record the oracle constructed-folder type (the Q1850
    /// adopt leg — the (provider class, the sync id) -> the
    /// folder `type_` pair the constructor dispatch yields; the
    /// seam's SECOND argument IS the id — the ctor facts
    /// `{ id, state, manager }`; `LiveFolder` carries NO Clone
    /// derive (the ported-crate canons), so the seam
    /// RECONSTRUCTS the folder from the recorded type —
    /// RECORDED: the identity IS the observable at this layer).
    pub fn record_constructed_provider(&self, class: u64, folder_id: &str, folder_type: &str) {
        self.tables
            .borrow_mut()
            .constructed
            .insert((class, folder_id.to_string()), folder_type.to_string());
    }

    // --- the seam closures ---

    /// The observe `stop_folder` seam (the Q1842 leg): records the
    /// Stop action (the `liveFolder.stop()` member call itself is
    /// host-side beyond this layer; the recorded call IS the
    /// observable — the O1 order pin).
    #[must_use = "the seam closure"]
    pub fn stop_folder_seam(&self) -> impl Fn(&LiveFolder) + '_ {
        |folder| {
            self.push_action(FolderAction::Stop {
                id: folder.id.clone(),
            })
        }
    }

    /// The observe `start_folder` seam AND the adopt
    /// `start_provider` seam (the Q1842/Q1850 legs — the SAME
    /// shape: records the Start action; the D8 set→start order pin
    /// reads the log sequence).
    #[must_use = "the seam closure"]
    pub fn start_folder_seam(&self) -> impl Fn(&LiveFolder) + '_ {
        |folder| {
            self.push_action(FolderAction::Start {
                id: folder.id.clone(),
            })
        }
    }

    /// The Q1846 `on_action_button_click` dispatch seam:
    /// records the ButtonClick action (the l10n attribute rides
    /// `None` when the JS getAttribute returned null — the SS7
    /// null-survives precedent).
    #[must_use = "the seam closure"]
    pub fn button_click_seam(&self) -> impl Fn(&LiveFolder, Option<&str>) + '_ {
        |folder, l10n| {
            self.push_action(FolderAction::ButtonClick {
                id: folder.id.clone(),
                l10n: l10n.map(str::to_owned),
            })
        }
    }

    /// The Q1864 save_state `get_folder_for_live_folder` seam (the
    /// Q1859 NOT_STARTED leg — the live-folder id -> the folder
    /// handle). An UNKNOWN id yields None — the JS quit-assumption
    /// abort leg (the SS4 pin: the ENTIRE save aborts, the write
    /// seam fires ZERO times).
    #[must_use = "the seam closure"]
    pub fn get_folder_for_live_folder_seam(&self) -> impl Fn(&str) -> Option<u64> + '_ {
        |live_folder_id| self.tables.borrow().folder_for.get(live_folder_id).copied()
    }

    /// The Q1864 save_state `get_tabs` seam (the folder tab
    /// handles). An UNKNOWN handle yields the EMPTY collection —
    /// RECORDED (a miss is a trace gap).
    #[must_use = "the seam closure"]
    pub fn get_tabs_seam(&self) -> impl Fn(u64) -> Vec<u64> + '_ {
        |folder_handle| {
            self.tables
                .borrow()
                .tabs
                .get(&folder_handle)
                .cloned()
                .unwrap_or_default()
        }
    }

    /// The Q1864 save_state `get_attribute` seam (the two-argument
    /// FFI precedent — the attribute name rides VERBATIM). An
    /// UNRECORDED (tab, name) pair yields None — the JS
    /// getAttribute null (the SS7 leg: the null SURVIVES as None,
    /// never becomes "").
    #[must_use = "the seam closure"]
    pub fn get_attribute_seam(&self) -> impl Fn(u64, &str) -> Option<String> + '_ {
        |tab, name| {
            self.tables
                .borrow()
                .attribute
                .get(&(tab, name.to_string()))
                .cloned()
        }
    }

    /// The Q1864 save_state `serialize` seam (the opaque u64
    /// handle — the Q1863 doc). An UNKNOWN live-folder id yields 0
    /// — RECORDED (a miss is a trace gap).
    #[must_use = "the seam closure"]
    pub fn serialize_seam(&self) -> impl Fn(&LiveFolder) -> u64 + '_ {
        |folder| {
            self.tables
                .borrow()
                .serialized
                .get(&folder.id)
                .copied()
                .unwrap_or(0)
        }
    }

    /// The Q1849 get_syncable_folder_data `serialize_state` seam
    /// (the owned spread-copy carrier — the port deletes the two
    /// keys itself; the S4 pin: the recorded table value is
    /// UNTOUCHED). An UNKNOWN id yields the None/None carrier —
    /// RECORDED (the post-delete envelope shape).
    #[must_use = "the seam closure"]
    pub fn serialize_state_seam(&self) -> impl Fn(&LiveFolder) -> SyncableState + '_ {
        |folder| {
            self.tables
                .borrow()
                .syncable_state
                .get(&folder.id)
                .cloned()
                .unwrap_or_default()
        }
    }

    /// The Q1849 get_syncable_folder_data `constructor_type` seam
    /// (the CLASS-STATIC read — NOT the instance `type_` field;
    /// the S5 order pin: the port reads it AFTER the deletes). An
    /// UNKNOWN id yields "" — RECORDED (a miss is a trace gap).
    #[must_use = "the seam closure"]
    pub fn constructor_type_seam(&self) -> impl Fn(&LiveFolder) -> String + '_ {
        |folder| {
            self.tables
                .borrow()
                .ctor_type
                .get(&folder.id)
                .cloned()
                .unwrap_or_default()
        }
    }

    /// The Q1850 adopt_synced_folder `registry_get` seam (the
    /// provider CLASS handle; `None` mirrors the JS undefined —
    /// the D2/D4 legs; the key: the type string OR the undefined
    /// leg). An UNKNOWN type yields None — the falsy gate (the
    /// D2 pin: NO construct, NO insert, NO start).
    #[must_use = "the seam closure"]
    pub fn registry_get_seam(&self) -> impl Fn(Option<&str>) -> Option<u64> + '_ {
        |provider_type| {
            self.tables
                .borrow()
                .registry
                .get(&provider_type.map(str::to_owned))
                .copied()
        }
    }

    /// The Q1850 adopt_synced_folder `construct_provider` seam:
    /// records the LAST received ctor state (the D6 witness — the
    /// port-side spread-clone runs apply_default_state_values
    /// (Q1857 DONE) before the seam; the received values ARE the
    /// witness) and RECONSTRUCTS the folder from the recorded
    /// type (the seam's second argument IS the sync id — the ctor
    /// facts `{ id, state, manager }`). An UNKNOWN (class, id)
    /// pair yields the empty-type folder — RECORDED (a miss is a
    /// trace gap).
    #[must_use = "the seam closure"]
    pub fn construct_provider_seam(
        &self,
    ) -> impl Fn(u64, &str, &FolderStateValues) -> LiveFolder + '_ {
        |class, id, state| {
            self.tables.borrow_mut().last_ctor_state = Some(state.clone());
            let type_ = self
                .tables
                .borrow()
                .constructed
                .get(&(class, id.to_string()))
                .cloned()
                .unwrap_or_default();
            LiveFolder {
                id: id.to_owned(),
                type_,
                state: LiveFolderState {
                    interval: 0,
                    last_fetched: 0,
                    options: HashMap::new(),
                    last_error_id: None,
                },
                tabs_state: Vec::<TabsState>::new(),
                manager: Arc::new(ZenLiveFoldersManager::new()),
            }
        }
    }

    /// The item-side Q1829 `stop` task-disarm seam (the B410
    /// observe-stop counterpart — the manager observer calls stop
    /// per folder; the item-side null gate: `None` task -> ZERO
    /// calls — the S2 pin; the counter IS the observable — the S1
    /// pin: ONE call disarms ONCE).
    #[must_use = "the seam closure"]
    pub fn disarm_seam(&self) -> impl Fn() + '_ {
        || *self.disarms.borrow_mut() += 1
    }

    // --- the observables ---

    /// The recorded action sequence (a snapshot clone — the ORDER
    /// is the observable).
    #[must_use]
    pub fn actions(&self) -> Vec<FolderAction> {
        self.actions.borrow().clone()
    }

    /// The item-side disarm count (a snapshot).
    #[must_use]
    pub fn disarms(&self) -> usize {
        *self.disarms.borrow()
    }

    /// The LAST ctor state the construct_provider seam received
    /// (the D6 witness — a snapshot clone).
    #[must_use]
    pub fn last_ctor_state(&self) -> Option<FolderStateValues> {
        self.tables.borrow().last_ctor_state.clone()
    }

    /// Reset the ambient to a fresh state (the log, the counter and
    /// the WHOLE bundled table set — the next run starts empty).
    pub fn clear(&self) {
        self.actions.borrow_mut().clear();
        *self.disarms.borrow_mut() = 0;
        *self.tables.borrow_mut() = FolderTables::default();
    }

    fn push_action(&self, action: FolderAction) {
        self.actions.borrow_mut().push(action);
    }
}

// --- B. ENCODING FACTS ----------------------------------------------------

/// The recorded item-side charset facts (the Q1836 sniff_charset +
/// the Q1837 normalize legs — live_folder.rs): the validate table
/// (the TextDecoder `.encoding` domain) + the decode_head table
/// (the 8KB head slice -> String).
#[derive(Debug, Clone, Default)]
pub struct EncodingFacts {
    validate: BTreeMap<String, Option<String>>,
    decode_head: BTreeMap<Vec<u8>, String>,
}

impl EncodingFacts {
    /// An empty fact table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record the oracle `new TextDecoder(label).encoding` answer
    /// (the Q1837/Q1836 legs — the `.encoding` property rides
    /// VERBATIM; `None` mirrors the JS constructor THROW -> the
    /// catch -> null leg).
    pub fn record_validate(&mut self, label: &str, encoding: Option<&str>) {
        self.validate
            .insert(label.to_string(), encoding.map(str::to_owned));
    }

    /// Record the oracle `new TextDecoder("windows-1252").decode(
    /// headSlice)` answer (the Q1836 leg — the WHATWG decode seam;
    /// the key IS the byte slice the port passes — the
    /// `subarray(0, headLen)` mirror, the C9 boundary).
    pub fn record_decode_head(&mut self, bytes: &[u8], decoded: &str) {
        self.decode_head.insert(bytes.to_vec(), decoded.to_string());
    }

    /// The validate seam closure (the Q1837 label -> Option<String>
    /// shape — the trim + the falsy gate ride the PORT; the seam
    /// serves the constructor answer). A RECORDED null AND a miss
    /// both serve None — observationally identical legs (the JS
    /// catch-null and the trace gap are the SAME downstream
    /// behavior: the falsy gate falls through).
    #[must_use = "the seam closure"]
    pub fn validate_seam(&self) -> impl Fn(&str) -> Option<String> + '_ {
        |label| self.validate.get(label).cloned().flatten()
    }

    /// The decode_head seam closure (the Q1836 `&[u8] -> String`
    /// shape). An UNKNOWN slice yields "" — RECORDED (the
    /// regex-leg then finds no match; a miss is a trace gap).
    #[must_use = "the seam closure"]
    pub fn decode_head_seam(&self) -> impl Fn(&[u8]) -> String + '_ {
        |bytes| self.decode_head.get(bytes).cloned().unwrap_or_default()
    }

    /// Reset the fact table (the next run starts empty). The
    /// domain-prefixed name: the per-file fn-uniqueness dup canon
    /// (the INTEGRATION-3 rename precedent — `clear` collides with
    /// the FolderAmbient::clear in THIS file).
    pub fn facts_clear(&mut self) {
        self.validate.clear();
        self.decode_head.clear();
    }
}
