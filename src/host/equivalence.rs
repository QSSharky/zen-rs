// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Integration phase LAYER 4 — the equivalence engine (INTEGRATION-25).
//! The engine drives the DONE ports over RECORDED traces: the trace
//! facts FILL the host adapters (the layer-2/3 families), the wiring
//! registry calls the port with the seam decompositions the port
//! takes (the shapes VERIFIED at the call sites — the
//! INTEGRATION-6 lesson), and the engine COMPARES the port-side
//! observable (the result value + the seam-read sequence) against
//! the trace's expected side. A DIVERGENCE IS RECORDED, NOT FIXED
//! (the goal canon — the host-divergence precedent: libm ulp,
//! float dust; the tests pin the RUST values, the report records
//! the delta). The trace SOURCE rides the spec: «hand-fixture»
//! (the witness-derived first slice — the INTEGRATION-23 e2e
//! witnesses are the fixture source) or «oracle» (the layer-4
//! recording on headless Firefox — the decision-2 oracle role).
//!
//! The wiring registry is per PORT (the trace `port` field): the
//! first slice covers the folders family (depth Q1135,
//! normalize_group_items Q1169, is_inside_collapsed_subfolder
//! Q1192). An UNWIRED port yields the Unsupported verdict — an
//! authoring gap, NOT a divergence, NOT a panic.
//!
//! The trace files live in `harness/traces/` (one JSON scenario
//! per file); the report table rides `format_report` (the
//! equivalence-report artifact — `agent-docs/EQUIVALENCE.md`).

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;
use serde_json::Value;

use super::structure_facts::StructureFacts;
use crate::zen::folders::{depth, is_inside_collapsed_subfolder, normalize_group_items};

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
/// the attribute/is-tab-group/first-child facts the folders ports
/// read. An UNRECORDED key converges to the adapter MISS domain
/// (None / 0 / false — the recorded convention); every domain is
/// OPTIONAL (a scenario records only what its port reads).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Facts {
    /// The `.group` property reads (the MERGE table — both the
    /// tab.group and the folder.group decompositions).
    #[serde(default)]
    pub groups: BTreeMap<u64, Option<u64>>,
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

/// The result comparison — None on equality, the delta string
/// otherwise (the JSON values compare structurally).
fn compare_result(expected: &Value, actual: Value) -> Option<String> {
    if actual == *expected {
        None
    } else {
        Some(format!("result: expected {expected} got {actual}"))
    }
}

/// The seam-read comparison — None on equality (or when the
/// scenario does not carry the reads observable), the delta
/// string otherwise.
fn compare_reads(expected: Option<&Vec<u64>>, actual: &[u64]) -> Option<String> {
    match expected {
        None => None,
        Some(exp) if exp == actual => None,
        Some(exp) => Some(format!("reads: expected {exp:?} got {actual:?}")),
    }
}

/// The deltas joined into ONE divergence detail (None when BOTH
/// observables match — the empty parts are filtered, the join
/// never leads with a separator).
fn merge_details(parts: Vec<Option<String>>) -> Option<String> {
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("; "))
    }
}

/// The normalize_group_items wiring (Q1169): the facts fill the
/// structure tables + the attribute/is-tab-group/first-child
/// closures; the port runs with the seam decompositions the port
/// takes (the label probe + the .group read + the parentElement
/// read — the THREE structural domains in ONE port).
fn wire_normalize(spec: &TraceSpec) -> Verdict {
    let mut facts = StructureFacts::new();
    for (handle, group) in &spec.facts.groups {
        facts.record_group(*handle, *group);
    }
    for (handle, parent) in &spec.facts.parents {
        facts.record_parent(*handle, *parent);
    }
    for (handle, label) in &spec.facts.tab_group_labels {
        facts.record_tab_group_label(*handle, *label);
    }
    let attrs = &spec.facts.attrs;
    let has_attr = |handle: u64, literal: &str| {
        attrs
            .iter()
            .any(|a| a.handle == handle && a.literal == literal && a.value)
    };
    let is_tab_group = |handle: u64| {
        spec.facts
            .is_tab_group
            .get(&handle)
            .copied()
            .unwrap_or(false)
    };
    let first_child = |handle: u64| spec.facts.first_child.get(&handle).copied().unwrap_or(0);
    let items: Vec<u64> = serde_json::from_value(spec.call["items"].clone())
        .expect("the normalize trace carries the items array");
    let result = normalize_group_items(
        &items,
        has_attr,
        is_tab_group,
        first_child,
        facts.tab_group_label_seam(),
        facts.group_seam(),
        facts.parent_element_seam(),
    );
    let actual = serde_json::to_value(result).expect("the u64 vec serializes");
    let detail = merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_reads(spec.expected.reads.as_ref(), &[]),
    ]);
    match detail {
        None => Verdict::Match,
        Some(d) => Verdict::Divergence { detail: d },
    }
}

/// The depth wiring (Q1135): the facts fill the groups + the
/// isZenFolder tables; the logging closure records the
/// condition-read sequence (the optional-chain witness — the
/// reads fire per DEFINED owner).
fn wire_depth(spec: &TraceSpec) -> Verdict {
    let mut facts = StructureFacts::new();
    for (handle, group) in &spec.facts.groups {
        facts.record_group(*handle, *group);
    }
    for (handle, zen) in &spec.facts.is_zen_folders {
        facts.record_is_zen_folder(*handle, *zen);
    }
    let group: u64 = serde_json::from_value(spec.call["group"].clone())
        .expect("the depth trace carries the group handle");
    let reads = std::cell::RefCell::new(Vec::<u64>::new());
    let zen_read = |handle: u64| {
        reads.borrow_mut().push(handle);
        facts.is_zen_folder_seam()(handle)
    };
    let level = depth(group, facts.group_seam(), zen_read);
    let observed = reads.borrow().clone();
    let actual = serde_json::to_value(level).expect("the u32 serializes");
    let detail = merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_reads(spec.expected.reads.as_ref(), &observed),
    ]);
    match detail {
        None => Verdict::Match,
        Some(d) => Verdict::Divergence { detail: d },
    }
}

/// The is_inside_collapsed_subfolder wiring (Q1192): the facts
/// fill the groups + the collapsed tables + the attribute probe;
/// the logging closure records the collapsed-read sequence (the
/// early-stop + the guard witnesses).
fn wire_is_inside(spec: &TraceSpec) -> Verdict {
    let mut facts = StructureFacts::new();
    for (handle, group) in &spec.facts.groups {
        facts.record_group(*handle, *group);
    }
    for (handle, collapsed) in &spec.facts.collapsed {
        facts.record_collapsed(*handle, *collapsed);
    }
    let attrs = &spec.facts.attrs;
    let has_attribute = |handle: u64, literal: &str| {
        attrs
            .iter()
            .any(|a| a.handle == handle && a.literal == literal && a.value)
    };
    let tab: u64 = serde_json::from_value(spec.call["tab"].clone())
        .expect("the is_inside trace carries the tab handle");
    let target: u64 = serde_json::from_value(spec.call["group"].clone())
        .expect("the is_inside trace carries the target group handle");
    let reads = std::cell::RefCell::new(Vec::<u64>::new());
    let collapsed_read = |handle: u64| {
        reads.borrow_mut().push(handle);
        facts.collapsed_seam()(handle)
    };
    let result = is_inside_collapsed_subfolder(
        tab,
        target,
        facts.group_seam(),
        has_attribute,
        facts.group_seam(),
        collapsed_read,
    );
    let observed = reads.borrow().clone();
    let actual = serde_json::to_value(result).expect("the bool serializes");
    let detail = merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_reads(spec.expected.reads.as_ref(), &observed),
    ]);
    match detail {
        None => Verdict::Match,
        Some(d) => Verdict::Divergence { detail: d },
    }
}

/// Run ONE spec through the wiring registry (the port field keys
/// the registry; an unwired port yields Unsupported).
#[must_use]
pub fn run_spec(spec: &TraceSpec) -> Verdict {
    match spec.port.as_str() {
        "normalize_group_items" => wire_normalize(spec),
        "depth" => wire_depth(spec),
        "is_inside_collapsed_subfolder" => wire_is_inside(spec),
        other => Verdict::Unsupported {
            port: other.to_string(),
        },
    }
}

/// Load the trace files from a directory (the `*.json` files,
/// sorted by path — the deterministic row order).
#[must_use]
pub fn load_traces(dir: &Path) -> Vec<TraceSpec> {
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
        .expect("the traces directory exists")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    files.sort();
    files
        .iter()
        .map(|path| {
            let raw = std::fs::read_to_string(path).expect("the trace file reads");
            serde_json::from_str(&raw).expect("the trace JSON parses")
        })
        .collect()
}

/// Run every spec — the report rows (the scenario order rides the
/// trace-file sort).
#[must_use]
pub fn run_all(specs: &[TraceSpec]) -> Vec<Row> {
    specs
        .iter()
        .map(|spec| Row {
            scenario: spec.scenario.clone(),
            port: spec.port.clone(),
            source: spec.source.clone(),
            verdict: run_spec(spec),
        })
        .collect()
}

/// Format the report table (the equivalence-report artifact —
/// the «scenario | port | source | verdict» rows + the summary
/// counts). The Divergence rows ride their detail (RECORDED, NOT
/// fixed).
#[must_use]
pub fn format_report(rows: &[Row]) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push("| scenario | port | source | verdict |".to_string());
    lines.push("|---|---|---|---|".to_string());
    let mut matched = 0usize;
    let mut diverged = 0usize;
    let mut unsupported = 0usize;
    for row in rows {
        let verdict = match &row.verdict {
            Verdict::Match => {
                matched += 1;
                "match".to_string()
            }
            Verdict::Divergence { detail } => {
                diverged += 1;
                format!("divergence: {detail}")
            }
            Verdict::Unsupported { port } => {
                unsupported += 1;
                format!("unsupported wiring: {port}")
            }
        };
        lines.push(format!(
            "| {} | {} | {} | {} |",
            row.scenario, row.port, row.source, verdict
        ));
    }
    let summary = format!(
        "summary: match {matched}; divergence {diverged}; unsupported {unsupported}; total {}",
        rows.len()
    );
    let mut out = lines.join("\n");
    out.push('\n');
    out.push_str(&summary);
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal depth spec (the chain walk — the inline witness
    /// the report machinery runs on).
    fn depth_spec(result_expected: u32) -> TraceSpec {
        let raw = serde_json::json!({
            "scenario": "inline_depth",
            "port": "depth",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {
                "groups": {"10": 20, "20": 30, "30": null},
                "is_zen_folders": {"20": true, "30": true}
            },
            "call": {"group": 10},
            "expected": {"result": result_expected, "reads": [20, 30]}
        });
        serde_json::from_value(raw).expect("the inline spec parses")
    }

    #[test]
    fn engine_match_verdict() {
        assert_eq!(run_spec(&depth_spec(2)), Verdict::Match);
    }

    #[test]
    fn engine_divergence_verdict() {
        // The WRONG expected result — the engine RECORDS the
        // divergence (it does not fail the run).
        let detail = match run_spec(&depth_spec(99)) {
            Verdict::Divergence { detail } => detail,
            other => format!("{other:?}"),
        };
        assert!(
            detail.contains("result: expected 99 got 2"),
            "the delta detail: {detail}"
        );
    }

    #[test]
    fn engine_reads_divergence_verdict() {
        // The WRONG expected reads — the read-sequence delta.
        let mut spec = depth_spec(2);
        spec.expected.reads = Some(vec![20]);
        let detail = match run_spec(&spec) {
            Verdict::Divergence { detail } => detail,
            other => format!("{other:?}"),
        };
        assert!(
            detail.contains("reads: expected [20] got [20, 30]"),
            "the reads delta: {detail}"
        );
    }

    #[test]
    fn engine_unsupported_verdict() {
        let mut spec = depth_spec(2);
        spec.port = "not_wired_yet".to_string();
        assert_eq!(
            run_spec(&spec),
            Verdict::Unsupported {
                port: "not_wired_yet".to_string()
            }
        );
    }

    #[test]
    fn report_format_shape() {
        let spec = depth_spec(2);
        let rows = run_all(&[spec]);
        let report = format_report(&rows);
        assert!(report.contains("| scenario | port | source | verdict |"));
        assert!(report.contains("| inline_depth | depth | hand-fixture | match |"));
        assert!(report.contains("summary: match 1; divergence 0; unsupported 0; total 1"));
    }
}
