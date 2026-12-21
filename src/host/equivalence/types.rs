// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The trace DATA MODEL (the serde shape of one scenario): the
//! fact tables, the call arguments, the expected observable side
//! and the engine verdict enum. deny_unknown_fields catches trace
//! typos at LOAD time; every facts domain is OPTIONAL (a scenario
//! records only what its port reads — the unrecorded keys converge
//! to the adapter MISS domain: None / 0 / false).

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

/// One recorded trace scenario — the unit the engine runs. The
/// `facts` fill the adapter tables; the `call` carries the port
/// arguments (the VERBATIM literals ride the trace); the
/// `expected` carries the observable side the port MUST produce
/// (the result value + the optional seam-read sequence).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TraceSpec {
    /// The scenario name (the trace-file identity).
    pub scenario: String,
    /// The port name the wiring registry keys on.
    pub port: String,
    /// The trace source: «hand-fixture» or «oracle».
    pub source: String,
    /// The JS origin citation (file:line — the traceability).
    pub js_origin: String,
    /// The recorded fact tables (the domains the port reads).
    pub facts: Facts,
    /// The port call arguments (port-specific shape).
    pub call: Value,
    /// The expected observable side.
    pub expected: Expected,
}

/// The recorded fact tables — the layer-3 structure domains plus
/// the attribute/is-tab-group/first-child/level facts the folders
/// ports read. An UNRECORDED key converges to the adapter MISS
/// domain (None / 0 / false — the recorded convention); every
/// domain is OPTIONAL (a scenario records only what its port
/// reads).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Facts {
    /// The `.group` property reads (the MERGE table — both the
    /// tab.group and the folder.group decompositions).
    #[serde(default)]
    pub groups: BTreeMap<u64, Option<u64>>,
    /// The `.group.level` reads (the canDropElement level seam —
    /// None = the ABSENT level, the NaN-quirk domain of P4e).
    #[serde(default)]
    pub levels: BTreeMap<u64, Option<i32>>,
    /// The `querySelector("svg")` answers (the updateFolderIcon
    /// svg-lookup seam — None = the ABSENT svg, the P1 dead-return
    /// domain).
    #[serde(default)]
    pub svgs: BTreeMap<u64, Option<u64>>,
    /// The `parentElement` reads (the Option form).
    #[serde(default)]
    pub parents: BTreeMap<u64, Option<u64>>,
    /// The `gBrowser.isTabGroupLabel` probe answers.
    #[serde(default)]
    pub tab_group_labels: BTreeMap<u64, bool>,
    /// The `group.isZenFolder` flag reads (the undefined form
    /// rides None — the B145 convention).
    #[serde(default)]
    pub is_zen_folders: BTreeMap<u64, Option<bool>>,
    /// The `group.collapsed` flag reads.
    #[serde(default)]
    pub collapsed: BTreeMap<u64, bool>,
    /// The `element.hasAttribute(literal)` probes (the handle +
    /// the VERBATIM literal pair).
    #[serde(default)]
    pub attrs: Vec<AttrFact>,
    /// The `gBrowser.isTabGroup` probe answers.
    #[serde(default)]
    pub is_tab_group: BTreeMap<u64, bool>,
    /// The `item.firstChild` answers (the tab-group arm).
    #[serde(default)]
    pub first_child: BTreeMap<u64, u64>,
    /// The `InspectorUtils.colorToRGBA` answers (the accent-family
    /// FFI seam — INTEGRATION-32): each colour NAME keys the table
    /// (the VERBATIM first argument the port passes — "AccentColor");
    /// None = the recorded falsy (the JS null/undefined — the
    /// `!rgba` check lives AT the seam boundary, the B093
    /// convention). An UNRECORDED name yields None — the adapter
    /// MISS domain (the ColorFacts convention).
    #[serde(default)]
    pub color_to_rgba: BTreeMap<String, Option<[f64; 3]>>,
    /// The `window.matchMedia` answers (the media-query family —
    /// INTEGRATION-34, the MediaFacts domain): each VERBATIM query
    /// string keys the table (the "(-moz-windows-mica)" domain);
    /// the value is the matches SNAPSHOT (the port snapshots at
    /// cache-insertion — the documented seam limit). An UNRECORDED
    /// query yields matches: false — the adapter MISS domain
    /// (lesson 18; the HIT-witness legs exploit it: a cache-hit
    /// that returns the RECORDED true proves the seam never fired —
    /// a MISS would answer false).
    #[serde(default)]
    pub media_matches: BTreeMap<String, bool>,
    /// The ambient workspace table (the workspace_being_edited
    /// family — INTEGRATION-35, the WorkspaceFacts domain): the
    /// recorded workspaces keyed by their uuid (the lookup table
    /// `getWorkspaceFromId` serves) + the recorded active
    /// workspace (the `??`-chain fallback `getActiveWorkspace`
    /// serves). An UNRECORDED id lookup misses (None — the
    /// adapter MISS domain, lesson 18; the fallback leg exploits
    /// it: the miss fires the active seam exactly once — the
    /// seam-call witness).
    #[serde(default)]
    pub workspaces: BTreeMap<String, WorkspaceFact>,
    /// The recorded active workspace (None = no active workspace —
    /// the both-miss leg answers None).
    #[serde(default)]
    pub active_workspace: Option<WorkspaceFact>,
}

/// One recorded ambient workspace (the workspace_being_edited
/// family — INTEGRATION-35): the port's `Workspace` value
/// (spaces/mod.rs — uuid + container_tab_id) in trace shape. The
/// seam hands out an OWNED value (the JS object-reference
/// convention — the B089 owned-value precedent).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceFact {
    /// The workspace uuid (the lookup key + the passthrough field).
    pub uuid: String,
    /// The container tab id (the passthrough field).
    pub container_tab_id: usize,
}

/// One recorded `hasAttribute(handle, literal)` answer.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttrFact {
    /// The element handle the probe reads.
    pub handle: u64,
    /// The VERBATIM attribute literal.
    pub literal: String,
    /// The recorded answer.
    pub value: bool,
}

/// The expected FINAL state of a caller-owned field (the
/// picker-actions family — INTEGRATION-35): the wrapper carries
/// the value EXPLICITLY — the field ABSENT = the state is not
/// part of the scenario's observable; the wrapper PRESENT = the
/// value rides it (null = the field went NULL — the invalidate
/// Q2497 witness; an array = the triple or the remaining-keys
/// list; a string = the editing-workspace uuid). The per-port
/// value shape is documented on the wiring. (The nested-Option
/// ambiguity — `Option<Option<T>>` cannot tell an ABSENT field
/// from a NULL one through serde — is why the wrapper exists.)
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldFinal {
    /// The final value (JSON-shaped).
    pub value: Value,
}

/// The expected observable side of a scenario: the result value
/// (the port's return, JSON-shaped) + the optional seam-read
/// sequence (the probe-log witness — the read handles in order).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expected {
    /// The expected result value (JSON-shaped).
    pub result: Value,
    /// The expected seam-read sequence (None = the reads are not
    /// part of the scenario's observable).
    #[serde(default)]
    pub reads: Option<Vec<u64>>,
    /// The expected (handle, property) removal sequence — the
    /// styleCleanup-style observables (the VERBATIM property
    /// names ride the trace; None = not part of the observable).
    #[serde(default)]
    pub pairs: Option<Vec<(u64, String)>>,
    /// The expected (handle, name, value) attribute-set sequence —
    /// the updateFolderIcon-style observables (the VERBATIM value
    /// literals ride the trace; None = not part of the observable).
    #[serde(default)]
    pub sets: Option<Vec<(u64, String, String)>>,
    /// The expected FINAL mutable-field state (the accent-cache
    /// family — INTEGRATION-32): the triple the port leaves the
    /// `#nativeAccentColorCache` field in after the call (None =
    /// the cache state is not part of the scenario's observable).
    /// The E2d quirk rides this observable: the cache takes the
    /// PRE-dark triple while the result is the dark blend of it.
    #[serde(default)]
    pub cache_final: Option<[f64; 3]>,
    /// The expected FINAL media-cache state (the media-query family
    /// — INTEGRATION-34): the query -> matches snapshot table after
    /// the call (None = the cache state is not part of the
    /// observable; the accent TRIPLE observable stays `cache_final`
    /// — the two cache domains never mix).
    #[serde(default)]
    pub cache_map_final: Option<BTreeMap<String, bool>>,
    /// The expected seam-call count (the E1-type machine-checked
    /// witness — INTEGRATION-34): how many times the port fired the
    /// platform seam (None = the count is not part of the
    /// observable; the accent slice recorded the counts probe-side
    /// only — this field makes the HIT/MISS witness mechanical).
    #[serde(default)]
    pub seam_calls: Option<u32>,
    /// The expected FINAL caller-field state (the picker-actions
    /// family — INTEGRATION-35): the `FieldFinal` wrapper (the
    /// null-vs-absent distinction lives at the wrapper level — an
    /// ABSENT field = not an observable, a PRESENT field with a
    /// null value = the field went NULL). The per-port value shape
    /// rides the wiring docs.
    #[serde(default)]
    pub field_final: Option<FieldFinal>,
    /// The expected RECORDED timer delays (the PanelTimer domain —
    /// INTEGRATION-36): the scheduled `setTimeout` delays the port
    /// passed through the seam VERBATIM (the handle_panel_open
    /// Q2510 observable — the callback firing is caller-side). The
    /// adapter truncates the f64 delay to u64 (the trace delays are
    /// integers — 200.0 is exact; the port-docs RECORDED
    /// simplification); the wiring compares through the integer
    /// lexical form (json_f64).
    #[serde(default)]
    pub delays: Option<Vec<f64>>,
    /// The expected LEG sequence (the route-form family —
    /// INTEGRATION-42): the fired seam legs WITH their recorded
    /// values, IN ORDER (the per-port leg-string shape rides the
    /// wiring docs — «leg_name» or «leg_name:value»; None = the
    /// legs are not part of the scenario's observable).
    #[serde(default)]
    pub legs: Option<Vec<String>>,
}

/// The engine verdict for one scenario. The Divergence carries
/// the expected-vs-actual detail — RECORDED, NOT fixed; the
/// Unsupported verdict marks an authoring gap (the wiring
/// registry does not cover the port yet).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// The port-side observable MATCHES the expected side.
    Match,
    /// The observable DIVERGES — the detail rides the delta.
    Divergence {
        /// The expected-vs-actual detail.
        detail: String,
    },
    /// The wiring registry does not cover the port yet.
    Unsupported {
        /// The port name.
        port: String,
    },
}

/// One report row — the scenario identity + the verdict.
#[derive(Debug, Clone)]
pub struct Row {
    /// The scenario name.
    pub scenario: String,
    /// The port name.
    pub port: String,
    /// The trace source («hand-fixture» / «oracle»).
    pub source: String,
    /// The engine verdict.
    pub verdict: Verdict,
}
