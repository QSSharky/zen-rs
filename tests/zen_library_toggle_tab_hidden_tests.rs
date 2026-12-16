// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// P4 RETRO library: per-branch tests for the clean-room
// `#toggleTabHidden(id)` port (queue Q1335, original
// `ZenLibrary.mjs:157-179`, size 23). The port replaced the
// partial mock at `src/zen/library/zen_library.rs:83` (which
// skipped the rail guard, the pref write, the active-tab fix-up
// and requestUpdate — the mock is intentionally untouched;
// space-routing/Q2381 precedent). PINNED fidelity points: the
// guard `sections.length - hidden.size < 2` is HIDE-BRANCH ONLY
// and can go NEGATIVE (stale hidden ids — modelled with isize, a
// usize wrap would skip the early return); the pref join
// `[...hidden].join(",")` follows SET INSERTION order (delete
// keeps the others' relative order, add appends); the fix-up
// moves the active tab to the FIRST non-hidden section (JS
// insertion order — the `find` result); the show arm never hits
// the guard.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{toggle_tab_hidden, ToggleTabHiddenInput, HIDDEN_TABS_PREF};

fn inp(section_id: &str, hidden: &[&str], sections: &[&str], active: &str) -> ToggleTabHiddenInput {
    ToggleTabHiddenInput {
        section_id: section_id.to_string(),
        hidden_ids: hidden.iter().map(|h| h.to_string()).collect(),
        section_ids: sections.iter().map(|s| s.to_string()).collect(),
        active_tab: active.to_string(),
    }
}

#[test]
fn unit_show_branch_full() {
    // The id IS hidden: delete, pref write, requestUpdate. The
    // active tab is NOT the toggled one (no fix-up noise).
    let input = inp("a", &["a", "b"], &["a", "b", "c"], "c");
    let result = toggle_tab_hidden(&input);
    assert!(!result.early_returned);
    assert_eq!(result.hidden_after, vec!["b".to_string()]);
    assert!(result.pref_written);
    assert_eq!(result.pref_value, "b");
    assert_eq!(result.active_tab_after, "c");
    assert!(!result.active_tab_moved);
    assert!(result.request_update_called);
}

#[test]
fn unit_hide_branch_full() {
    // The id is NOT hidden and the guard passes (3 sections, 0
    // hidden → 3 ≥ 2): add, pref write, requestUpdate. The pref
    // name constant is the original's data, ported verbatim.
    assert_eq!(HIDDEN_TABS_PREF, "zen.library.hidden-tabs");
    let input = inp("d", &[], &["a", "b", "c"], "a");
    let result = toggle_tab_hidden(&input);
    assert!(!result.early_returned);
    assert_eq!(result.hidden_after, vec!["d".to_string()]);
    assert!(result.pref_written);
    assert_eq!(result.pref_value, "d");
    assert!(result.request_update_called);
}

// Branch: the guard is HIDE-BRANCH ONLY — the show arm runs even
// when fewer than 2 sections would remain visible (here: 1).
#[test]
fn branch_show_arm_has_no_guard() {
    // sections [a,b] both hidden; toggling a (show) leaves 1
    // visible — the original's show arm does NOT check the rail
    // guard (only the hide arm does).
    let input = inp("a", &["a", "b"], &["a", "b"], "b");
    let result = toggle_tab_hidden(&input);
    assert!(!result.early_returned);
    assert_eq!(result.hidden_after, vec!["b".to_string()]);
    assert!(result.pref_written);
    assert_eq!(result.pref_value, "b");
    // The fix-up: active b IS hidden after the toggle → find the
    // first non-hidden section: a (just unhidden).
    assert!(result.next_section_found);
    assert!(result.active_tab_moved);
    assert_eq!(result.active_tab_after, "a");
}

// Branch: the hide arm's guard BLOCKS — sections.length -
// hidden.size = 2 - 1 = 1 < 2 → early return; NOTHING else runs
// (no pref write, no fix-up, no requestUpdate; hidden unchanged).
#[test]
fn branch_hide_arm_guard_blocks() {
    let input = inp("c", &["x"], &["a", "b"], "a");
    let result = toggle_tab_hidden(&input);
    assert!(result.early_returned);
    assert_eq!(result.hidden_after, vec!["x".to_string()]); // unchanged
    assert!(!result.pref_written);
    assert_eq!(result.pref_value, "");
    assert_eq!(result.active_tab_after, "a");
    assert!(!result.active_tab_moved);
    assert!(!result.request_update_called);
}

// Branch: the hide arm's guard PASSES — 3 sections, 1 hidden →
// 3 - 1 = 2, NOT < 2 → the add proceeds.
#[test]
fn branch_hide_arm_guard_passes_at_boundary() {
    let input = inp("d", &["x"], &["a", "b", "c"], "a");
    let result = toggle_tab_hidden(&input);
    assert!(!result.early_returned);
    assert_eq!(result.hidden_after, vec!["x".to_string(), "d".to_string()]);
    assert_eq!(result.pref_value, "x,d");
}

// Branch: the fix-up MOVES the active tab — after the toggle the
// active tab is hidden; the `find` locates the FIRST non-hidden
// section in insertion order (a — not b, which comes first among
// the sections but is hidden... a is first and visible here).
#[test]
fn branch_fixup_moves_active_to_first_visible() {
    // sections [a,b,c], hidden [b]; toggling c (hide, guard 3-1=2
    // passes) → hidden [b,c]; active b is hidden → find: a (first
    // non-hidden) → move.
    let input = inp("c", &["b"], &["a", "b", "c"], "b");
    let result = toggle_tab_hidden(&input);
    assert!(!result.early_returned);
    assert!(result.next_section_found);
    assert!(result.active_tab_moved);
    assert_eq!(result.active_tab_after, "a");
    assert_eq!(result.pref_value, "b,c");
}

// Branch: the fix-up's `find` returns NOTHING (every section is
// hidden) → `if (next)` is false → the active tab stays; the
// outcome still records next_section_found = false.
#[test]
fn branch_fixup_next_none_active_stays() {
    // sections [a]; hidden [a, x]; toggling x (SHOW) → hidden [a];
    // active a is hidden → find over [a]: a hidden → None → stays.
    let input = inp("x", &["a", "x"], &["a"], "a");
    let result = toggle_tab_hidden(&input);
    assert!(!result.early_returned);
    assert!(!result.next_section_found);
    assert!(!result.active_tab_moved);
    assert_eq!(result.active_tab_after, "a");
    assert_eq!(result.pref_value, "a");
}

// Branch: the fix-up does NOT run — the active tab is not hidden
// after the toggle (neither before nor by it).
#[test]
fn branch_fixup_not_triggered_active_visible() {
    let input = inp("d", &[], &["a", "b", "c"], "a");
    let result = toggle_tab_hidden(&input);
    assert!(!result.early_returned);
    assert!(!result.next_section_found); // the condition gate skipped the find
    assert!(!result.active_tab_moved);
    assert_eq!(result.active_tab_after, "a");
}

// Edge (NUMERIC PIN): stale hidden ids outnumber the sections →
// `sections.length - hidden.size` is NEGATIVE (2 - 3 = -1) → < 2
// → early return. A usize subtraction would WRAP (huge) and skip
// the early return — the port uses isize; this test pins it.
#[test]
fn edge_guard_negative_arithmetic_with_stale_ids() {
    let input = inp("c", &["x", "y", "z"], &["a", "b"], "a");
    let result = toggle_tab_hidden(&input);
    assert!(result.early_returned);
    assert!(!result.pref_written);
    assert!(!result.request_update_called);
}

// Edge: the pref join follows SET INSERTION order — delete keeps
// the others' relative order (p,q,r minus q → p,r), add appends
// (p,q,r + s → p,q,r,s).
#[test]
fn edge_pref_join_set_insertion_order() {
    // Show side: hidden [p,q,r], toggle q → [p,r] → "p,r".
    let show = inp("q", &["p", "q", "r"], &["s1", "s2", "s3", "s4", "s5"], "s1");
    let r = toggle_tab_hidden(&show);
    assert_eq!(r.hidden_after, vec!["p".to_string(), "r".to_string()]);
    assert_eq!(r.pref_value, "p,r");
    // Hide side: hidden [p,q,r], toggle s (guard 5-3=2 passes) →
    // append → "p,q,r,s".
    let hide = inp("s", &["p", "q", "r"], &["s1", "s2", "s3", "s4", "s5"], "s1");
    let r = toggle_tab_hidden(&hide);
    assert_eq!(r.pref_value, "p,q,r,s");
}

// Edge: EMPTY sections — the hide guard 0 - 0 = 0 < 2 blocks; the
// show arm still runs (no guard) with an empty result join.
#[test]
fn edge_empty_sections() {
    // Hide with no sections: blocked.
    let hide = inp("a", &[], &[], "a");
    assert!(toggle_tab_hidden(&hide).early_returned);
    // Show with no sections and the id hidden: runs, empty join.
    let show = inp("a", &["a"], &[], "a");
    let r = toggle_tab_hidden(&show);
    assert!(!r.early_returned);
    assert!(r.hidden_after.is_empty());
    assert!(r.pref_written);
    assert_eq!(r.pref_value, "");
    // The fix-up: active a — hidden no longer contains it → no.
    assert_eq!(r.active_tab_after, "a");
}

// Behavioral: an independent reference in a different style
// (HashSet membership + Vec order kept separate) over a domain.
#[test]
fn behavioral_reference_over_domain() {
    fn reference(input: &ToggleTabHiddenInput) -> ToggleTabHiddenShimRef {
        let mut set: std::collections::HashSet<String> = input.hidden_ids.iter().cloned().collect();
        let mut order = input.hidden_ids.clone();
        let mut early = false;
        if set.contains(&input.section_id) {
            set.remove(&input.section_id);
            order.retain(|h| h != &input.section_id);
        } else {
            let visible = input.section_ids.len() as i64 - order.len() as i64;
            if visible < 2 {
                early = true;
            } else {
                set.insert(input.section_id.clone());
                order.push(input.section_id.clone());
            }
        }
        let mut active = input.active_tab.clone();
        let mut moved = false;
        let mut found = false;
        if !early && set.contains(&input.active_tab) {
            for s in &input.section_ids {
                if !set.contains(s) {
                    found = true;
                    active = s.clone();
                    moved = true;
                    break;
                }
            }
        }
        ToggleTabHiddenShimRef {
            early,
            hidden_after: order.clone(),
            pref_written: !early,
            pref_value: if early {
                String::new()
            } else {
                order.join(",")
            },
            active_tab_after: active,
            active_tab_moved: moved,
            next_section_found: found,
            request_update_called: !early,
        }
    }
    struct ToggleTabHiddenShimRef {
        early: bool,
        hidden_after: Vec<String>,
        pref_written: bool,
        pref_value: String,
        active_tab_after: String,
        active_tab_moved: bool,
        next_section_found: bool,
        request_update_called: bool,
    }
    let cases: Vec<(&str, &[&str], &[&str], &str)> = vec![
        ("a", &[], &["a", "b", "c"], "a"),
        ("a", &["a"], &["a", "b"], "a"),
        ("a", &["a", "b"], &["a", "b"], "b"),
        ("c", &["x"], &["a", "b"], "a"),
        ("d", &["x"], &["a", "b", "c"], "a"),
        ("c", &["b"], &["a", "b", "c"], "b"),
        ("x", &["a", "x"], &["a"], "a"),
        ("q", &["p", "q", "r"], &["s1", "s2", "s3", "s4", "s5"], "s1"),
        ("s", &["p", "q", "r"], &["s1", "s2", "s3", "s4", "s5"], "s1"),
        ("a", &[], &[], "a"),
        ("a", &["a"], &[], "a"),
        ("c", &["x", "y", "z"], &["a", "b"], "a"),
        ("a", &["b", "a"], &["a", "b", "c"], "b"),
        ("z", &[], &["a"], "z"),
    ];
    for (id, hidden, sections, active) in cases {
        let input = inp(id, hidden, sections, active);
        let expected = reference(&input);
        let result = toggle_tab_hidden(&input);
        assert_eq!(
            (
                result.early_returned,
                &result.hidden_after,
                result.pref_written,
                &result.pref_value,
                &result.active_tab_after,
                result.active_tab_moved,
                result.next_section_found,
                result.request_update_called,
            ),
            (
                expected.early,
                &expected.hidden_after,
                expected.pref_written,
                &expected.pref_value,
                &expected.active_tab_after,
                expected.active_tab_moved,
                expected.next_section_found,
                expected.request_update_called,
            ),
            "case: {id} hidden={hidden:?} sections={sections:?} active={active}"
        );
    }
}

// Security: exotic inputs never panic; passthroughs stay exact.
#[test]
fn security_inert_inputs_no_panic() {
    // Injection-flavored ids are inert data (the pref string is a
    // field — no interpretation happens here).
    let input = inp(
        "<script>alert(1)</script>",
        &["; rm -rf /"],
        &["javascript:alert(2)", "data:text/html,x"],
        "; rm -rf /",
    );
    let result = toggle_tab_hidden(&input);
    // Guard: 2 sections - 1 hidden = 1 < 2 → blocked (hide arm).
    assert!(result.early_returned);
    // A huge section list: 10k sections, no panic.
    let huge: Vec<String> = (0..10_000).map(|i| format!("s{i}")).collect();
    let big = ToggleTabHiddenInput {
        section_id: "new".to_string(),
        hidden_ids: Vec::new(),
        section_ids: huge,
        active_tab: "s0".to_string(),
    };
    let r = toggle_tab_hidden(&big);
    assert!(!r.early_returned);
    assert_eq!(r.pref_value, "new");
}
