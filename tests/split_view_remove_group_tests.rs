/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

// Changed: clean-room rewrite in Rust; no original code copied.
// Tests for `ZenViewSplitter::remove_group` (clean-room).
//
// Evidence basis (reading only; ORIGINAL NOT EXECUTED):
//   original `src/zen/split-view/ZenViewSplitter.mjs`, `removeGroup`, lines 1158-1175;
//   `deactivateCurrentSplitView`, lines 1602-1622 (`currentView = -1`, line 1616);
//   `currentView = -1;`, line 74; `_data = [];`, line 75.
// Observation vs inference vs unknown is labeled in each section.
//
// No unsafe, no panic, no bounds violation, no arithmetic overflow.

#![forbid(unsafe_code)]

use rewritten_rust::zen::split_view::{SplitData, ZenViewSplitter};

// ---------- helpers ----------

/// Comparable key for `SplitData` (which does not derive `PartialEq`).
/// Captures exactly the fields `remove_group` must preserve.
type Key = (Vec<String>, String, Option<usize>);

fn key(d: &SplitData) -> Key {
    (d.tabs.clone(), d.grid_type.clone(), d.layout_tree)
}

fn keys(s: &ZenViewSplitter) -> Vec<Key> {
    s.data.iter().map(key).collect()
}

fn sd(tag: &str) -> SplitData {
    SplitData {
        group_id: None,
        tabs: vec![tag.to_string()],
        grid_type: "vsep".to_string(),
        layout_tree: None,
    }
}

fn splitter(data: Vec<SplitData>, current_view: i64) -> ZenViewSplitter {
    let mut s = ZenViewSplitter::new();
    s.data = data;
    s.current_view = current_view;
    s
}

fn abc() -> Vec<SplitData> {
    vec![sd("A"), sd("B"), sd("C")]
}

// ---------- UNIT ----------
// Observation (original): `_data.splice(groupIndex, 1)` + `currentView` rules.
// Inference: identical effect on our `data`/`current_view`, minus DOM/resetTabState.

#[test]
fn unit_removes_middle_preserves_order() {
    let mut s = splitter(abc(), -1);
    s.remove_group(1);
    assert_eq!(keys(&s), vec![key(&sd("A")), key(&sd("C"))]);
    assert_eq!(s.data.len(), 2);
}

#[test]
fn unit_removes_first() {
    let mut s = splitter(abc(), -1);
    s.remove_group(0);
    assert_eq!(keys(&s), vec![key(&sd("B")), key(&sd("C"))]);
}

#[test]
fn unit_removes_last() {
    let mut s = splitter(abc(), -1);
    s.remove_group(2);
    assert_eq!(keys(&s), vec![key(&sd("A")), key(&sd("B"))]);
}

#[test]
fn unit_removes_only_element_empties_data() {
    let mut s = splitter(vec![sd("X")], -1);
    s.remove_group(0);
    assert!(s.data.is_empty());
    assert_eq!(s.data.len(), 0);
}

#[test]
fn unit_len_decreases_by_one() {
    let mut s = splitter(abc(), -1);
    let before = s.data.len();
    s.remove_group(1);
    assert_eq!(s.data.len(), before - 1);
}

#[test]
fn unit_preserves_unaffected_fields_of_other_groups() {
    // tabs, grid_type, layout_tree of non-removed groups are untouched.
    let keep = SplitData {
        group_id: None,
        tabs: vec!["t1".to_string(), "t2".to_string()],
        grid_type: "grid".to_string(),
        layout_tree: Some(7),
    };
    let mut s = splitter(vec![sd("A"), keep.clone(), sd("C")], -1);
    s.remove_group(0);
    assert_eq!(key(&s.data[0]), key(&keep));
    assert_eq!(s.data[0].tabs, vec!["t1".to_string(), "t2".to_string()]);
    assert_eq!(s.data[0].grid_type, "grid");
    assert_eq!(s.data[0].layout_tree, Some(7));
}

#[test]
fn unit_does_not_mutate_remaining_tab_payloads() {
    let mut s = splitter(vec![sd("A"), sd("B"), sd("C")], -1);
    s.remove_group(0);
    assert_eq!(s.data[0].tabs, vec!["B".to_string()]);
    assert_eq!(s.data[1].tabs, vec!["C".to_string()]);
}

// currentView rules (original lines 1166-1170 + 1616).

#[test]
fn unit_current_view_minus_one_unchanged() {
    let mut s = splitter(abc(), -1);
    s.remove_group(1);
    assert_eq!(s.current_view, -1);
}

#[test]
fn unit_current_view_before_index_unchanged() {
    // currentView < groupIndex -> unchanged.
    let mut s = splitter(abc(), 0);
    s.remove_group(2);
    assert_eq!(s.current_view, 0);
}

#[test]
fn unit_current_view_equal_index_sets_minus_one() {
    // currentView === groupIndex -> deactivateCurrentSplitView() -> -1 (line 1616).
    let mut s = splitter(abc(), 1);
    s.remove_group(1);
    assert_eq!(s.current_view, -1);
}

#[test]
fn unit_current_view_after_index_decrements() {
    // currentView > groupIndex -> currentView--.
    let mut s = splitter(abc(), 2);
    s.remove_group(0);
    assert_eq!(s.current_view, 1);
}

#[test]
fn unit_current_view_zero_removed_resets_to_minus_one() {
    let mut s = splitter(abc(), 0);
    s.remove_group(0);
    assert_eq!(s.current_view, -1);
}

#[test]
fn unit_current_view_last_index_removed_resets_to_minus_one() {
    let mut s = splitter(abc(), 2);
    s.remove_group(2);
    assert_eq!(s.current_view, -1);
}

// ---------- EDGE ----------

#[test]
fn edge_empty_noop() {
    let mut s = splitter(vec![], -1);
    s.remove_group(0);
    assert!(s.data.is_empty());
    assert_eq!(s.current_view, -1);
}

#[test]
fn edge_index_equal_len_noop() {
    let mut s = splitter(abc(), 1);
    let before = keys(&s);
    s.remove_group(3); // == len
    assert_eq!(keys(&s), before);
    assert_eq!(s.current_view, 1);
    assert_eq!(s.data.len(), 3);
}

#[test]
fn edge_index_max_noop() {
    let mut s = splitter(abc(), 0);
    let before = keys(&s);
    s.remove_group(usize::MAX);
    assert_eq!(keys(&s), before);
    assert_eq!(s.current_view, 0);
}

#[test]
fn edge_index_max_on_empty_noop() {
    let mut s = splitter(vec![], -1);
    s.remove_group(usize::MAX);
    assert!(s.data.is_empty());
    assert_eq!(s.current_view, -1);
}

#[test]
fn edge_remove_last_with_current_view_last() {
    let mut s = splitter(abc(), 2);
    s.remove_group(2);
    assert_eq!(keys(&s), vec![key(&sd("A")), key(&sd("B"))]);
    assert_eq!(s.current_view, -1);
}

#[test]
fn edge_remove_last_with_current_view_lower() {
    let mut s = splitter(abc(), 0);
    s.remove_group(2);
    assert_eq!(s.current_view, 0); // unaffected
    assert_eq!(s.data.len(), 2);
}

#[test]
fn edge_single_element_current_view_zero() {
    let mut s = splitter(vec![sd("only")], 0);
    s.remove_group(0);
    assert!(s.data.is_empty());
    assert_eq!(s.current_view, -1);
}

#[test]
fn edge_current_view_not_mutated_on_noop() {
    for cv in [-1i64, 0, 1, 2, i64::MAX, i64::MIN] {
        let mut s = splitter(abc(), cv);
        s.remove_group(99);
        assert_eq!(s.current_view, cv);
        assert_eq!(s.data.len(), 3);
    }
}

#[test]
fn edge_new_starts_current_view_minus_one_empty_data() {
    // original: `currentView = -1;`, line 74; `_data = [];`, line 75.
    let s = ZenViewSplitter::new();
    assert_eq!(s.current_view, -1);
    assert!(s.data.is_empty());
}

// ---------- BEHAVIORAL EQUIVALENCE ----------
// Clean-room reference model of OBSERVED original semantics (NOT original code,
// NOT executed). Original effects we intentionally do NOT model: DOM/`gBrowser`
// (`ungroupTab`, events, lines 1160-1165), `resetTabState` (lines 1171-1173),
// and `deactivateCurrentSplitView` DOM (lines 1602-1618). Unknown: exact JS
// throw type for out-of-range `groupIndex` (we make it a no-op instead).
// Original lines: splice 1174; currentView 1166-1170; -1 1616.

fn reference_remove(keys_in: &[Key], current_view: i64, group_index: usize) -> (Vec<Key>, i64) {
    let mut out = keys_in.to_vec();
    if group_index >= out.len() {
        return (out, current_view); // safe no-op (diverges from JS throw; no panic)
    }
    let idx = group_index as i64;
    let new_cv = if current_view == idx {
        -1
    } else if current_view > idx {
        current_view - 1
    } else {
        current_view
    };
    out.remove(group_index);
    (out, new_cv)
}

#[test]
fn equivalence_matches_reference_matrix() {
    let sizes = [0usize, 1, 2, 3, 5];
    let current_views = [-1i64, 0, 1, 2, 3, 4, 100];
    for &n in &sizes {
        // deterministic distinct tags
        let base: Vec<SplitData> = (0..n).map(|i| sd(&format!("g{i}"))).collect();
        let base_keys: Vec<Key> = base.iter().map(key).collect();
        let indices: Vec<usize> = (0..n + 2).chain([usize::MAX]).collect();
        for &cv in &current_views {
            for &gi in &indices {
                let (exp_keys, exp_cv) = reference_remove(&base_keys, cv, gi);
                let mut s = splitter(base.clone(), cv);
                s.remove_group(gi);
                assert_eq!(keys(&s), exp_keys, "n={n} cv={cv} gi={gi}");
                assert_eq!(s.current_view, exp_cv, "n={n} cv={cv} gi={gi}");
            }
        }
    }
}

#[test]
fn equivalence_concrete_cases_match_original_observation() {
    // Hand-computed from original lines 1166-1174 (inference; original NOT run).
    struct Case {
        data: Vec<SplitData>,
        current_view: i64,
        remove: usize,
        expect_tags: Vec<String>,
        expect_cv: i64,
    }
    let cases = vec![
        Case {
            data: abc(),
            current_view: -1,
            remove: 0,
            expect_tags: vec!["B".into(), "C".into()],
            expect_cv: -1,
        },
        Case {
            data: abc(),
            current_view: -1,
            remove: 1,
            expect_tags: vec!["A".into(), "C".into()],
            expect_cv: -1,
        },
        Case {
            data: abc(),
            current_view: -1,
            remove: 2,
            expect_tags: vec!["A".into(), "B".into()],
            expect_cv: -1,
        },
        // currentView === groupIndex -> -1
        Case {
            data: abc(),
            current_view: 0,
            remove: 0,
            expect_tags: vec!["B".into(), "C".into()],
            expect_cv: -1,
        },
        Case {
            data: abc(),
            current_view: 1,
            remove: 1,
            expect_tags: vec!["A".into(), "C".into()],
            expect_cv: -1,
        },
        Case {
            data: abc(),
            current_view: 2,
            remove: 2,
            expect_tags: vec!["A".into(), "B".into()],
            expect_cv: -1,
        },
        // currentView > groupIndex -> decrement
        Case {
            data: abc(),
            current_view: 1,
            remove: 0,
            expect_tags: vec!["B".into(), "C".into()],
            expect_cv: 0,
        },
        Case {
            data: abc(),
            current_view: 2,
            remove: 0,
            expect_tags: vec!["B".into(), "C".into()],
            expect_cv: 1,
        },
        Case {
            data: abc(),
            current_view: 2,
            remove: 1,
            expect_tags: vec!["A".into(), "C".into()],
            expect_cv: 1,
        },
        // currentView < groupIndex -> unchanged
        Case {
            data: abc(),
            current_view: 0,
            remove: 1,
            expect_tags: vec!["A".into(), "C".into()],
            expect_cv: 0,
        },
        Case {
            data: abc(),
            current_view: 0,
            remove: 2,
            expect_tags: vec!["A".into(), "B".into()],
            expect_cv: 0,
        },
        Case {
            data: abc(),
            current_view: 1,
            remove: 2,
            expect_tags: vec!["A".into(), "B".into()],
            expect_cv: 1,
        },
    ];
    for c in cases {
        let mut s = splitter(c.data, c.current_view);
        s.remove_group(c.remove);
        let got_tags: Vec<String> = s.data.iter().map(|d| d.tabs[0].clone()).collect();
        assert_eq!(got_tags, c.expect_tags);
        assert_eq!(s.current_view, c.expect_cv);
    }
}

#[test]
fn equivalence_invariant_exactly_one_removed_order_preserved() {
    // For any valid index, all elements except `group_index` keep order/content;
    // exactly one element removed; length decreases by exactly 1.
    let base: Vec<SplitData> = (0..6).map(|i| sd(&format!("g{i}"))).collect();
    let base_keys: Vec<Key> = base.iter().map(key).collect();
    for gi in 0..base.len() {
        let mut s = splitter(base.clone(), -1);
        s.remove_group(gi);
        assert_eq!(s.data.len(), base.len() - 1);
        let mut expected = base_keys.clone();
        expected.remove(gi);
        assert_eq!(keys(&s), expected);
    }
}

// ---------- SECURITY ----------
// No panic, no bounds violation, no arithmetic overflow, no unsafe.
// Inert payloads are LABELED inert; nothing is executed (clean-room Rust core,
// no DOM / no gBrowser / no command exec / no FFI).

#[test]
fn security_no_panic_out_of_bounds() {
    let mut s = splitter(abc(), 1);
    // out-of-range indices: no panic, no-op.
    for gi in [3usize, 4, 100, usize::MAX, usize::MAX - 1] {
        s.remove_group(gi);
    }
    assert_eq!(s.data.len(), 3);
    assert_eq!(s.current_view, 1);
}

#[test]
fn security_no_overflow_index_arithmetic() {
    // usize::MAX index + current_view arithmetic cannot overflow; no panic.
    let mut s = splitter(abc(), i64::MAX);
    s.remove_group(usize::MAX); // no-op; no cast/overflow issue
    assert_eq!(s.current_view, i64::MAX);
    // valid removal with extreme current_view: only -1 applied, no overflow.
    s.remove_group(0);
    assert_eq!(s.current_view, i64::MAX - 1);
    assert_eq!(s.data.len(), 2);
}

#[test]
fn security_no_panic_extreme_current_view_values() {
    for cv in [i64::MIN, i64::MAX, -1, 0, i64::MAX - 1, i64::MIN + 1] {
        let mut s = splitter(abc(), cv);
        s.remove_group(0);
        // current_view only ever -1'd or decremented by 1 from a value > idx >= 0;
        // cannot underflow; cannot panic.
        let _ = s.current_view;
        assert_eq!(s.data.len(), 2);
    }
}

#[test]
fn security_state_unchanged_on_out_of_bounds_noop() {
    let original = abc();
    let mut s = splitter(original.clone(), 2);
    let before = keys(&s);
    s.remove_group(usize::MAX);
    s.remove_group(3);
    assert_eq!(keys(&s), before);
    assert_eq!(s.current_view, 2);
    assert_eq!(s.data.len(), original.len());
}

#[test]
fn security_inert_payloads_labeled_no_execution_no_panic() {
    // INERT PAYLOADS (labeled inert; NOT executed; no DOM/no command-exec in this core).
    let inert_payloads: Vec<String> = vec![
        "<script>alert(1)</script>".to_string(), // inert: XSS markup
        "javascript:alert(1)".to_string(),       // inert: javascript URI
        "'; DROP TABLE data; --".to_string(),    // inert: SQL-injection text
        "\" OR \"1\"=\"1".to_string(),           // inert: SQL-injection text
        "$(reboot)".to_string(),                 // inert: shell substitution text
        "`id`".to_string(),                      // inert: shell backticks text
        "; rm -rf /".to_string(),                // inert: shell text
        "../../etc/passwd".to_string(),          // inert: path traversal text
        "\u{0}".to_string(),                     // inert: NUL byte in string
        "\u{7}\u{1b}[31m".to_string(),           // inert: control chars / ANSI
        "\u{202E}\u{202D}".to_string(),          // inert: bidi overrides
        "ÐÐ¾ÑÐ¾Ð²Ð°".to_string(),              // inert: unicode
        "\u{1F600}".to_string(),                 // inert: emoji
        "A".repeat(10_000),                      // inert: very long string
        "".to_string(),                          // inert: empty string
    ];
    // removable inert payload group + an inert payload group that must survive.
    let removable = SplitData {
        group_id: None,
        tabs: inert_payloads.clone(),
        grid_type: inert_payloads[0].clone(),
        layout_tree: None,
    };
    let survivor = SplitData {
        group_id: None,
        tabs: vec![inert_payloads[1].clone()],
        grid_type: inert_payloads[2].clone(),
        layout_tree: Some(usize::MAX),
    };
    let mut s = splitter(vec![sd("A"), removable, survivor.clone(), sd("C")], -1);
    s.remove_group(1); // remove the inert-payload group
                       // no panic; survivor untouched; inert strings intact (not executed/sanitized).
    assert_eq!(s.data.len(), 3);
    assert_eq!(key(&s.data[1]), key(&survivor));
    assert_eq!(s.data[1].tabs, vec![inert_payloads[1].clone()]);
    assert_eq!(s.data[1].grid_type, inert_payloads[2]);
    assert_eq!(s.data[1].layout_tree, Some(usize::MAX));
}

#[test]
fn security_inert_payload_in_removed_group_no_side_effects() {
    // INERT PAYLOAD (labeled inert; NOT executed). Removing a group whose
    // tab/grid strings are inert payloads must not affect unrelated groups.
    let inert = "<img src=x onerror=alert(1)>\u{0}$(touch /tmp/pwned)";
    let mut s = splitter(vec![sd("A"), sd(inert), sd("C")], -1);
    s.remove_group(1);
    assert_eq!(keys(&s), vec![key(&sd("A")), key(&sd("C"))]);
    assert!(!s.data.iter().any(|d| d.tabs.iter().any(|t| t == inert)));
}
