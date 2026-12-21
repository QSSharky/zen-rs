// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The wiring bodies — the per-port seam decompositions (the
//! shapes VERIFIED at the port call sites — the INTEGRATION-6
//! lesson): each `wire_*` fills the fact tables from the trace,
//! builds the closures the port takes, RECORDS the port-side
//! observable (the seam sequence / removal pairs / attribute
//! sets) and collapses the deltas into the verdict. ONE file per
//! FAMILY once a second family lands (the review-27 watch plan —
//! today: the folders family, seven ports).

use serde_json::Value;

use crate::host::structure_facts::StructureFacts;
use crate::zen::folders::{
    can_drop_element, depth, format_relative_time, is_inside_collapsed_subfolder,
    normalize_group_items, style_cleanup, update_folder_icon,
};

use super::{TraceSpec, Verdict};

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

/// The removal-pair comparison — None on equality (or when the
/// scenario does not carry the pairs observable), the delta
/// string otherwise.
fn compare_pairs(
    expected: Option<&Vec<(u64, String)>>,
    actual: &[(u64, String)],
) -> Option<String> {
    match expected {
        None => None,
        Some(exp) if exp == actual => None,
        Some(exp) => Some(format!("pairs: expected {exp:?} got {actual:?}")),
    }
}

/// The attribute-set comparison — None on equality (or when the
/// scenario does not carry the sets observable), the delta
/// string otherwise.
fn compare_sets(
    expected: Option<&Vec<(u64, String, String)>>,
    actual: &[(u64, String, String)],
) -> Option<String> {
    match expected {
        None => None,
        Some(exp) if exp == actual => None,
        Some(exp) => Some(format!("sets: expected {exp:?} got {actual:?}")),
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

/// The detail-to-verdict collapse — None = MATCH; Some = the
/// RECORDED divergence (the engine never fails the run). The
/// wiring tails share this ONE shape.
fn verdict(detail: Option<String>) -> Verdict {
    match detail {
        None => Verdict::Match,
        Some(d) => Verdict::Divergence { detail: d },
    }
}

/// The normalize_group_items wiring (Q1169): the facts fill the
/// structure tables + the attribute/is-tab-group/first-child
/// closures; the port runs with the seam decompositions the port
/// takes (the label probe + the .group read + the parentElement
/// read — the THREE structural domains in ONE port).
pub(super) fn wire_normalize(spec: &TraceSpec) -> Verdict {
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
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_reads(spec.expected.reads.as_ref(), &[]),
    ]))
}

/// The depth wiring (Q1135): the facts fill the groups + the
/// isZenFolder tables; the logging closure records the
/// condition-read sequence (the optional-chain witness — the
/// reads fire per DEFINED owner).
pub(super) fn wire_depth(spec: &TraceSpec) -> Verdict {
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
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_reads(spec.expected.reads.as_ref(), &observed),
    ]))
}

/// The is_inside_collapsed_subfolder wiring (Q1192): the facts
/// fill the groups + the collapsed tables + the attribute probe;
/// the logging closure records the collapsed-read sequence (the
/// early-stop + the guard witnesses).
pub(super) fn wire_is_inside(spec: &TraceSpec) -> Verdict {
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
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_reads(spec.expected.reads.as_ref(), &observed),
    ]))
}

/// The style_cleanup wiring (Q1202): the items ride the call; the
/// remove_property seam RECORDS the (handle, property) pairs in
/// the VERBATIM call order (the observable — the property names
/// are part of the witness). The port returns NOTHING — the
/// result observable is JSON null.
pub(super) fn wire_style_cleanup(spec: &TraceSpec) -> Verdict {
    let items: Vec<u64> = serde_json::from_value(spec.call["items"].clone())
        .expect("the style_cleanup trace carries the items array");
    let observed = std::cell::RefCell::new(Vec::<(u64, String)>::new());
    let remove_property = |handle: u64, property: &str| {
        observed.borrow_mut().push((handle, property.to_string()));
    };
    style_cleanup(&items, remove_property);
    let observed = observed.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_pairs(spec.expected.pairs.as_ref(), &observed),
    ]))
}

/// The can_drop_element wiring (Q1144): the facts fill the
/// isZenFolder table (the StructureFacts recorder); the level
/// seam reads the levels table DIRECTLY (the attrs-precedent
/// closure — no recorder exists for the level domain); max
/// rides the CALL (the host pref read — P6c). The observable is
/// the RESULT (the seams are FnOnce — the read order is
/// structural, no loop witness).
pub(super) fn wire_can_drop(spec: &TraceSpec) -> Verdict {
    let mut facts = StructureFacts::new();
    for (handle, zen) in &spec.facts.is_zen_folders {
        facts.record_is_zen_folder(*handle, *zen);
    }
    let levels = &spec.facts.levels;
    let get_group_level = |handle: u64| levels.get(&handle).copied().flatten();
    let element: Option<u64> = serde_json::from_value(spec.call["element"].clone())
        .expect("the can_drop trace carries the element field");
    let target_element: Option<u64> = serde_json::from_value(spec.call["target_element"].clone())
        .expect("the can_drop trace carries the target_element field");
    let max_subfolders: i32 = serde_json::from_value(spec.call["max_subfolders"].clone())
        .expect("the can_drop trace carries the max_subfolders pref");
    let result = can_drop_element(
        element,
        target_element,
        facts.is_zen_folder_option_seam(),
        get_group_level,
        max_subfolders,
    );
    let actual = serde_json::to_value(result).expect("the bool serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_reads(spec.expected.reads.as_ref(), &[]),
    ]))
}

/// The format_relative_time wiring (Q1110): the PURE port — both
/// operands ride the call (the original reads Date.now() at call
/// time — the trace pins the stubbed clock), NO facts and NO seams
/// (the first seam-free wiring). The observable is the result
/// string ONLY. The NaN/Infinity legs are NOT trace-representable
/// (the JSON format carries no NaN) — the quirk stays pinned by
/// the port tests (the format_time.rs fidelity model).
pub(super) fn wire_format_time(spec: &TraceSpec) -> Verdict {
    let now_ms: f64 = serde_json::from_value(spec.call["now_ms"].clone())
        .expect("the format_time trace carries the now_ms operand");
    let timestamp: f64 = serde_json::from_value(spec.call["timestamp"].clone())
        .expect("the format_time trace carries the timestamp operand");
    let actual = serde_json::to_value(format_relative_time(now_ms, timestamp))
        .expect("the String serializes");
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The update_folder_icon wiring (Q1158): the facts fill the
/// collapsed table + the svgs lookup (the querySelector seam —
/// None = the ABSENT svg, the P1 dead-return domain); the attrs
/// probe answers the has-active read; the set_attribute seam
/// RECORDS the (handle, name, value) triples in the VERBATIM call
/// order (the observable). The result is the DEAD [] return on
/// BOTH paths (the P1 JS contract).
pub(super) fn wire_update_folder_icon(spec: &TraceSpec) -> Verdict {
    let mut facts = StructureFacts::new();
    for (handle, collapsed) in &spec.facts.collapsed {
        facts.record_collapsed(*handle, *collapsed);
    }
    let svgs = &spec.facts.svgs;
    let query_selector_svg = |handle: u64| svgs.get(&handle).copied().flatten();
    let attrs = &spec.facts.attrs;
    let has_attribute = |handle: u64, literal: &str| {
        attrs
            .iter()
            .any(|a| a.handle == handle && a.literal == literal && a.value)
    };
    let group: u64 = serde_json::from_value(spec.call["group"].clone())
        .expect("the update_folder_icon trace carries the group handle");
    let state: String = serde_json::from_value(spec.call["state"].clone())
        .expect("the update_folder_icon trace carries the state literal");
    let observed = std::cell::RefCell::new(Vec::<(u64, String, String)>::new());
    let set_attribute = |handle: u64, name: &str, value: &str| {
        observed
            .borrow_mut()
            .push((handle, name.to_string(), value.to_string()));
    };
    let result = update_folder_icon(
        group,
        &state,
        query_selector_svg,
        facts.collapsed_seam(),
        has_attribute,
        set_attribute,
    );
    let observed = observed.borrow().clone();
    let actual = serde_json::to_value(result).expect("the u64 vec serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_sets(spec.expected.sets.as_ref(), &observed),
    ]))
}

#[cfg(test)]
mod tests {
    use super::super::{run_spec, TraceSpec, Verdict};

    /// A minimal style_cleanup spec (the two-item walk — the
    /// pairs machinery runs on the oracle-witness shape).
    fn style_cleanup_spec(pairs_expected: Vec<(u64, String)>) -> TraceSpec {
        let raw = serde_json::json!({
            "scenario": "inline_style_cleanup",
            "port": "style_cleanup",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"items": [11, 12]},
            "expected": {"result": null, "pairs": pairs_expected}
        });
        serde_json::from_value(raw).expect("the inline spec parses")
    }

    #[test]
    fn engine_pairs_match_verdict() {
        // The full VERBATIM removal sequence (the oracle witness —
        // opacity / height / min-height per item).
        let pairs = vec![
            (11u64, "opacity".to_string()),
            (11u64, "height".to_string()),
            (11u64, "min-height".to_string()),
            (12u64, "opacity".to_string()),
            (12u64, "height".to_string()),
            (12u64, "min-height".to_string()),
        ];
        assert_eq!(run_spec(&style_cleanup_spec(pairs)), Verdict::Match);
    }

    #[test]
    fn engine_pairs_divergence_verdict() {
        // The TRUNCATED expected pairs — the engine RECORDS the
        // pair-sequence delta (it does not fail the run).
        let pairs = vec![(11u64, "opacity".to_string())];
        let detail = match run_spec(&style_cleanup_spec(pairs)) {
            Verdict::Divergence { detail } => detail,
            other => format!("{other:?}"),
        };
        assert!(
            detail.contains("pairs: expected [(11, \"opacity\")] got"),
            "the pairs delta: {detail}"
        );
    }

    #[test]
    fn engine_can_drop_block_verdict() {
        // The inclusive-boundary leg (level+1 == max blocks) —
        // the oracle-witness shape (the max rides the call).
        let raw = serde_json::json!({
            "scenario": "inline_can_drop",
            "port": "can_drop_element",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {"is_zen_folders": {"21": true}, "levels": {"90": 4}},
            "call": {"element": 21, "target_element": 90, "max_subfolders": 5},
            "expected": {"result": false}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    /// A minimal format_relative_time spec (the minutes leg — the
    /// pure-port witness: no facts, no seams).
    fn format_time_spec(result_expected: &str) -> TraceSpec {
        let raw = serde_json::json!({
            "scenario": "inline_format_time",
            "port": "format_relative_time",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"now_ms": 1700000000000.0_f64, "timestamp": 1699999700000.0_f64},
            "expected": {"result": result_expected}
        });
        serde_json::from_value(raw).expect("the inline spec parses")
    }

    #[test]
    fn engine_format_time_match_verdict() {
        // The minutes leg (300 s — the pure-port witness; the
        // trace carries the stubbed clock operands).
        assert_eq!(run_spec(&format_time_spec("5 minutes ago")), Verdict::Match);
    }

    #[test]
    fn engine_format_time_divergence_verdict() {
        // The WRONG expected string — the engine RECORDS the
        // delta (the pure-port observable).
        let detail = match run_spec(&format_time_spec("5 minute ago")) {
            Verdict::Divergence { detail } => detail,
            other => format!("{other:?}"),
        };
        assert!(
            detail.contains("result: expected \"5 minute ago\" got \"5 minutes ago\""),
            "the delta detail: {detail}"
        );
    }

    /// A minimal update_folder_icon spec (the auto-collapsed leg —
    /// the sets-observable witness).
    fn update_icon_spec(sets_expected: Vec<(u64, String, String)>) -> TraceSpec {
        let raw = serde_json::json!({
            "scenario": "inline_update_icon",
            "port": "update_folder_icon",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {
                "collapsed": {"31": true},
                "svgs": {"31": 41},
                "attrs": [{"handle": 31, "literal": "has-active", "value": false}]
            },
            "call": {"group": 31, "state": "auto"},
            "expected": {"result": [], "sets": sets_expected}
        });
        serde_json::from_value(raw).expect("the inline spec parses")
    }

    #[test]
    fn engine_icon_sets_match_verdict() {
        // The auto-collapsed leg (close + false — the full
        // VERBATIM set sequence).
        let sets = vec![
            (41u64, "state".to_string(), "close".to_string()),
            (41u64, "active".to_string(), "false".to_string()),
        ];
        assert_eq!(run_spec(&update_icon_spec(sets)), Verdict::Match);
    }

    #[test]
    fn engine_icon_sets_divergence_verdict() {
        // The SWAPPED expected sequence — the engine RECORDS the
        // set-sequence delta.
        let sets = vec![
            (41u64, "active".to_string(), "false".to_string()),
            (41u64, "state".to_string(), "close".to_string()),
        ];
        let detail = match run_spec(&update_icon_spec(sets)) {
            Verdict::Divergence { detail } => detail,
            other => format!("{other:?}"),
        };
        assert!(
            detail.contains("sets: expected"),
            "the sets delta: {detail}"
        );
    }
}
