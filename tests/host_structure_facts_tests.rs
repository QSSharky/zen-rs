// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Integration-phase LAYER 3 tests — the structure domain adapter
// (src/host/structure_facts.rs): the structure/flags read tables.
// The adapter SERVES recorded oracle facts as the seams the ports
// take (the shapes VERIFIED at the call sites — the INTEGRATION-6
// lesson); these tests witness the wiring END-TO-END: adapter ->
// DONE port -> recorded/expected observable.

use rewritten_rust::host::structure_facts::StructureFacts;
use rewritten_rust::zen::folders::{depth, is_inside_collapsed_subfolder, normalize_group_items};

// --- A. THE FACT TABLES ------------------------------------------------------

#[test]
fn unit_parents_table() {
    // The parentElement table: the recorded Some/None + BOTH seam
    // decompositions (the Option form + the u64 form) + the MISS
    // domains + the re-record REPLACES.
    let mut facts = StructureFacts::new();
    facts.record_parent(42, Some(7));
    facts.record_parent(43, None);
    assert_eq!(
        facts.parent_element_option_seam()(42),
        Some(7),
        "the recorded parent"
    );
    assert_eq!(
        facts.parent_element_option_seam()(43),
        None,
        "the recorded null parent"
    );
    assert_eq!(
        facts.parent_element_option_seam()(99),
        None,
        "the MISS -> None (RECORDED)"
    );
    assert_eq!(facts.parent_element_seam()(42), 7, "the parent handle");
    assert_eq!(
        facts.parent_element_seam()(43),
        0,
        "the null parent -> 0 (RECORDED)"
    );
    assert_eq!(
        facts.parent_element_seam()(99),
        0,
        "the MISS -> 0 (RECORDED)"
    );
    facts.record_parent(42, Some(8));
    assert_eq!(
        facts.parent_element_option_seam()(42),
        Some(8),
        "the re-record REPLACES"
    );
}

#[test]
fn unit_groups_table() {
    // The .group table: ONE table serves BOTH seam families (the
    // MERGE-by-JS-method) + the u64 decomposition + the MISS
    // domains + the re-record REPLACES.
    let mut facts = StructureFacts::new();
    facts.record_group(42, Some(9));
    facts.record_group(43, None);
    assert_eq!(facts.group_seam()(42), Some(9), "the recorded group");
    assert_eq!(facts.group_seam()(43), None, "the recorded undefined group");
    assert_eq!(facts.group_seam()(99), None, "the MISS -> None (RECORDED)");
    assert_eq!(facts.group_handle_seam()(42), 9, "the group handle");
    assert_eq!(
        facts.group_handle_seam()(43),
        0,
        "the undefined group -> 0 (RECORDED)"
    );
    assert_eq!(facts.group_handle_seam()(99), 0, "the MISS -> 0 (RECORDED)");
    facts.record_group(42, Some(10));
    assert_eq!(facts.group_seam()(42), Some(10), "the re-record REPLACES");
}

#[test]
fn unit_browser_tabs_and_ambient() {
    // The getTabForBrowser table + the AMBIENT ()-form answer
    // (the host-captured receiver — the on_focus/on_mute leg).
    let mut facts = StructureFacts::new();
    facts.record_browser_tab(5, Some(77));
    assert_eq!(
        facts.tab_for_browser_seam()(5),
        Some(77),
        "the recorded tab"
    );
    assert_eq!(
        facts.tab_for_browser_seam()(6),
        None,
        "the MISS -> None (RECORDED)"
    );
    assert_eq!(
        facts.tab_for_browser_ambient_seam()(),
        None,
        "the ambient MISS -> None"
    );
    facts.record_ambient_browser_tab(Some(88));
    assert_eq!(
        facts.tab_for_browser_ambient_seam()(),
        Some(88),
        "the recorded ambient answer"
    );
    facts.record_ambient_browser_tab(None);
    assert_eq!(
        facts.tab_for_browser_ambient_seam()(),
        None,
        "the re-record (the null receiver leg)"
    );
}

#[test]
fn unit_is_zen_folders_table() {
    // The isZenFolder table: BOTH seam decompositions — the BOOL
    // form (undefined equals falsy — the B145 convention) + the
    // OPTION form (None = undefined).
    let mut facts = StructureFacts::new();
    facts.record_is_zen_folder(42, Some(true));
    facts.record_is_zen_folder(43, Some(false));
    facts.record_is_zen_folder(44, None);
    assert!(facts.is_zen_folder_seam()(42), "the recorded true");
    assert!(!facts.is_zen_folder_seam()(43), "the recorded false");
    assert!(
        !facts.is_zen_folder_seam()(44),
        "the undefined -> falsy (the B145 convention)"
    );
    assert!(
        !facts.is_zen_folder_seam()(99),
        "the MISS -> false (RECORDED)"
    );
    assert_eq!(
        facts.is_zen_folder_option_seam()(42),
        Some(true),
        "the recorded true"
    );
    assert_eq!(
        facts.is_zen_folder_option_seam()(43),
        Some(false),
        "the recorded false"
    );
    assert_eq!(
        facts.is_zen_folder_option_seam()(44),
        None,
        "the recorded undefined"
    );
    assert_eq!(
        facts.is_zen_folder_option_seam()(99),
        None,
        "the MISS -> None (RECORDED)"
    );
}

#[test]
fn unit_collapsed_table() {
    // The collapsed table: the recorded flags + the MISS false.
    let mut facts = StructureFacts::new();
    facts.record_collapsed(11, true);
    facts.record_collapsed(12, false);
    assert!(facts.collapsed_seam()(11), "the recorded true");
    assert!(!facts.collapsed_seam()(12), "the recorded false");
    assert!(!facts.collapsed_seam()(99), "the MISS -> false (RECORDED)");
}

#[test]
fn unit_tab_group_labels_table() {
    // The isTabGroupLabel probe table: the recorded answers + the
    // MISS false (the {true, false} contract domain).
    let mut facts = StructureFacts::new();
    facts.record_tab_group_label(31, true);
    facts.record_tab_group_label(32, false);
    assert!(facts.tab_group_label_seam()(31), "the recorded true");
    assert!(!facts.tab_group_label_seam()(32), "the recorded false");
    assert!(
        !facts.tab_group_label_seam()(99),
        "the MISS -> false (RECORDED)"
    );
}

// --- B. THE END-TO-END COMPOSITIONS --------------------------------------------

#[test]
fn normalize_group_items_end_to_end() {
    // The END-TO-END composition (folders/folders_ops.rs:245 —
    // normalize_group_items, Q1169 DONE): the THREE structural
    // domains in ONE port (the label probe + the .group read +
    // the parentElement read) + the TWO-PASS order (the filter
    // COMPLETES before ANY map read — probe P8) + the arm
    // PRIORITY (isTabGroup checked FIRST — the label recorded
    // true for item 1 does NOT win) + the optional-chain leg (an
    // absent group skips the attribute probe — probe P7).
    let mut facts = StructureFacts::new();
    // item 1: the TAB-GROUP arm (firstChild) — the label recorded
    // true (the arm-priority witness).
    facts.record_tab_group_label(1, true);
    // item 4: the LABEL + split-view arm — the group 9 carries the
    // attribute (the VERBATIM literal — the B145/B146 family).
    facts.record_tab_group_label(4, true);
    facts.record_group(4, Some(9));
    // item 5: the LABEL arm, absent group — the parentElement leg.
    facts.record_tab_group_label(5, true);
    facts.record_group(5, None);
    facts.record_parent(5, Some(42));
    // item 6: the LABEL arm, group WITHOUT the attribute — the
    // parentElement leg (the probe P7: the attribute false).
    facts.record_tab_group_label(6, true);
    facts.record_group(6, Some(10));
    facts.record_parent(6, Some(43));
    // item 7: the IDENTITY arm (the label false).
    facts.record_tab_group_label(7, false);

    let log = std::cell::RefCell::new(Vec::<(String, u64)>::new());
    let has_attr = |item: u64, lit: &str| {
        log.borrow_mut().push((lit.to_owned(), item));
        (item == 9 && lit == "split-view-group") || (item == 2 && lit == "zen-empty-tab")
    };
    let result = normalize_group_items(
        &[1, 2, 4, 5, 6, 7],
        has_attr,
        |item: u64| item == 1,
        |item: u64| item * 100,
        facts.tab_group_label_seam(),
        facts.group_seam(),
        facts.parent_element_seam(),
    );
    assert_eq!(
        result,
        vec![100, 9, 42, 43, 7],
        "the THREE arms + the identity + the zen-empty-tab filter"
    );

    // The pass ORDER witness (probe P8): the filter pass
    // COMPLETES before ANY map-phase attribute probe.
    let entries = log.borrow();
    let last_filter = entries
        .iter()
        .rposition(|(lit, _)| lit == "zen-empty-tab")
        .expect("the filter pass runs");
    let first_map = entries
        .iter()
        .position(|(lit, _)| lit == "split-view-group")
        .expect("the split-view probe fires");
    assert!(
        first_map > last_filter,
        "the filter pass COMPLETES before ANY map read (probe P8)"
    );
}

#[test]
fn is_inside_collapsed_subfolder_end_to_end() {
    // The END-TO-END composition (folders/folders_ops.rs:937 —
    // is_inside_collapsed_subfolder, Q1192 DONE): the split-view
    // MAPPING (`tab.group?.hasAttribute("split-view-group") ?
    // tab.group.group : tab.group`) + the ANCESTOR WALK (the
    // guard EXCLUDES the target group itself — its OWN collapsed
    // is NEVER read, P14) + the EARLY true (the walk stops) + the
    // top-of-chain false. The chains ride DISJOINT handles (no
    // re-record between legs — the E0502 discipline).
    let mut facts = StructureFacts::new();
    // chain A (the EARLY-true leg): tab 77 -> group 88 -> 99.
    facts.record_group(77, Some(88));
    facts.record_group(88, Some(99));
    facts.record_group(99, None);
    facts.record_collapsed(88, true);
    // chain B (the guard leg): tab 78 -> group 89 (the target).
    facts.record_group(78, Some(89));
    facts.record_collapsed(89, true); // MUST NOT be read (P14).
                                      // chain C (the split-view mapping): tab 79 -> 90 -> 91.
    facts.record_group(79, Some(90));
    facts.record_group(90, Some(91));
    facts.record_group(91, None);
    facts.record_collapsed(91, false);
    // chain D (the absent-group leg): tab 80 -> None.
    facts.record_group(80, None);
    // chain E (the full walk): tab 81 -> 92 -> 93 -> None.
    facts.record_group(81, Some(92));
    facts.record_group(92, Some(93));
    facts.record_group(93, None);
    facts.record_collapsed(92, false);
    facts.record_collapsed(93, false);

    // LEG A — the collapsed ANCESTOR -> true EARLY (the walk
    // stops; the 99 collapsed NEVER read).
    let (result_a, reads_a) = {
        let reads = std::cell::RefCell::new(Vec::new());
        let collapsed = |h: u64| {
            reads.borrow_mut().push(h);
            facts.collapsed_seam()(h)
        };
        let result = is_inside_collapsed_subfolder(
            77,
            50,
            facts.group_seam(),
            |_h: u64, _lit: &str| false,
            facts.group_seam(),
            collapsed,
        );
        let snapshot = reads.borrow().clone();
        (result, snapshot)
    };
    assert!(result_a, "the collapsed ancestor -> true");
    assert_eq!(reads_a, vec![88], "the EARLY stop — only the 88 read");

    // LEG B — the guard: the target group ITSELF exits the loop
    // (its OWN collapsed is NEVER read — P14).
    let (result_b, reads_b) = {
        let reads = std::cell::RefCell::new(Vec::new());
        let collapsed = |h: u64| {
            reads.borrow_mut().push(h);
            facts.collapsed_seam()(h)
        };
        let result = is_inside_collapsed_subfolder(
            78,
            89,
            facts.group_seam(),
            |_h: u64, _lit: &str| false,
            facts.group_seam(),
            collapsed,
        );
        let snapshot = reads.borrow().clone();
        (result, snapshot)
    };
    assert!(!result_b, "the target group exits the loop");
    assert!(
        reads_b.is_empty(),
        "the target group's OWN collapsed is NEVER read (P14)"
    );

    // LEG C — the split-view MAPPING: the folder starts at
    // `tab.group.group` (91) — the 90 collapsed is SKIPPED.
    let (result_c, reads_c) = {
        let reads = std::cell::RefCell::new(Vec::new());
        let collapsed = |h: u64| {
            reads.borrow_mut().push(h);
            facts.collapsed_seam()(h)
        };
        let result = is_inside_collapsed_subfolder(
            79,
            50,
            facts.group_seam(),
            |h: u64, lit: &str| lit == "split-view-group" && h == 90,
            facts.group_seam(),
            collapsed,
        );
        let snapshot = reads.borrow().clone();
        (result, snapshot)
    };
    assert!(!result_c, "the chain 91 -> None ends at the top");
    assert_eq!(
        reads_c,
        vec![91],
        "the mapping SKIPPED the 90 collapsed (the tab.group.group leg)"
    );

    // LEG D — the absent group: the else branch reads tab.group =
    // None -> the walk NEVER starts.
    let result_d = is_inside_collapsed_subfolder(
        80,
        50,
        facts.group_seam(),
        |_h: u64, _lit: &str| false,
        facts.group_seam(),
        |_h: u64| false,
    );
    assert!(!result_d, "the absent group -> the null folder -> false");

    // LEG E — the FULL walk to the top (both ancestors read).
    let (result_e, reads_e) = {
        let reads = std::cell::RefCell::new(Vec::new());
        let collapsed = |h: u64| {
            reads.borrow_mut().push(h);
            facts.collapsed_seam()(h)
        };
        let result = is_inside_collapsed_subfolder(
            81,
            50,
            facts.group_seam(),
            |_h: u64, _lit: &str| false,
            facts.group_seam(),
            collapsed,
        );
        let snapshot = reads.borrow().clone();
        (result, snapshot)
    };
    assert!(!result_e, "the walk ends at the top (None)");
    assert_eq!(reads_e, vec![92, 93], "the FULL walk (both ancestors)");
}

#[test]
fn depth_end_to_end() {
    // The END-TO-END composition (folders/folders_ops.rs:168 —
    // depth, Q1135 DONE): the ancestor-chain counter — the loop
    // CONDITION reads isZenFolder per DEFINED owner (null/
    // undefined -> falsy -> NO read — the optional chain, the
    // B138 Option pattern); undefined equals false (the B145
    // convention). Probe b147_probe.js P1/P2.
    let mut facts = StructureFacts::new();
    // the zen chain: 10 -> 20 -> 30 (the owners 20/30 zen).
    facts.record_group(10, Some(20));
    facts.record_group(20, Some(30));
    facts.record_group(30, None);
    facts.record_is_zen_folder(20, Some(true));
    facts.record_is_zen_folder(30, Some(true));
    // the absent-group handle.
    facts.record_group(40, None);
    // the non-zen first owner.
    facts.record_group(61, Some(60));
    facts.record_is_zen_folder(60, Some(false));
    // the UNDEFINED flag (the B145 convention).
    facts.record_group(71, Some(70));
    facts.record_is_zen_folder(70, None);

    // LEG 1 — the chain walk: TWO zen owners -> 2.
    let (level_1, reads_1) = {
        let reads = std::cell::RefCell::new(Vec::new());
        let zen = |h: u64| {
            reads.borrow_mut().push(h);
            facts.is_zen_folder_seam()(h)
        };
        let level = depth(10, facts.group_seam(), zen);
        let snapshot = reads.borrow().clone();
        (level, snapshot)
    };
    assert_eq!(level_1, 2, "the chain 20 -> 30 counts TWO");
    assert_eq!(
        reads_1,
        vec![20, 30],
        "the condition reads per DEFINED owner"
    );

    // LEG 2 — the absent owner: falsy WITHOUT the read (the
    // optional-chain leg).
    let (level_2, reads_2) = {
        let reads = std::cell::RefCell::new(Vec::new());
        let zen = |h: u64| {
            reads.borrow_mut().push(h);
            facts.is_zen_folder_seam()(h)
        };
        let level = depth(40, facts.group_seam(), zen);
        let snapshot = reads.borrow().clone();
        (level, snapshot)
    };
    assert_eq!(level_2, 0, "the absent owner -> 0");
    assert!(
        reads_2.is_empty(),
        "the optional chain: NO read (the B138 pattern)"
    );

    // LEG 3 — the non-zen first owner: break IMMEDIATELY.
    let (level_3, reads_3) = {
        let reads = std::cell::RefCell::new(Vec::new());
        let zen = |h: u64| {
            reads.borrow_mut().push(h);
            facts.is_zen_folder_seam()(h)
        };
        let level = depth(61, facts.group_seam(), zen);
        let snapshot = reads.borrow().clone();
        (level, snapshot)
    };
    assert_eq!(level_3, 0, "the non-zen owner breaks");
    assert_eq!(reads_3, vec![60], "the ONE condition read");

    // LEG 4 — the UNDEFINED flag equals falsy (the B145): the
    // read FIRES (the owner defined) but the flag falsifies.
    let (level_4, reads_4) = {
        let reads = std::cell::RefCell::new(Vec::new());
        let zen = |h: u64| {
            reads.borrow_mut().push(h);
            facts.is_zen_folder_seam()(h)
        };
        let level = depth(71, facts.group_seam(), zen);
        let snapshot = reads.borrow().clone();
        (level, snapshot)
    };
    assert_eq!(level_4, 0, "the undefined flag -> falsy -> 0");
    assert_eq!(reads_4, vec![70], "the read FIRES (the owner defined)");
}
