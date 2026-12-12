// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::folders::{child_active_groups, FolderElement};

/// The observed branch literal (`ZenFolder.mjs:130`).
const COLLAPSIBLE: &str = "zen-workspace-collapsible-pins";

/// Build an element with the observed members.
fn element(identity: u64, tag_name: &str, parent: Option<Box<FolderElement>>) -> FolderElement {
    FolderElement {
        identity,
        tag_name: String::from(tag_name),
        parent_element: parent,
    }
}

/// Run the unit; records what the query target saw (the receiver tag, or
/// `None` for the folded side) and whether the selector literal pinned.
/// The target answers `answer` (host state at the seam boundary).
fn run(folder_element: &FolderElement, answer: Vec<u64>) -> (Vec<u64>, Option<u64>, bool) {
    let mut seen: Option<u64> = None;
    let mut selector_ok = false;
    let result = child_active_groups(folder_element, |receiver, selector| {
        seen = receiver.map(|node| node.identity);
        selector_ok = selector == "zen-folder[has-active]";
        answer
            .iter()
            .copied()
            .map(|id| element(id, "zen-folder", None))
            .collect()
    });
    let ids = result.iter().map(|node| node.identity).collect();
    (ids, seen, selector_ok)
}

/// Independent reference model: the branch routing as a pure function of
/// the tag and the parent tag — the receiver the original's expression
/// selects. The detached-parent side: the original's direct dereference
/// would throw; the unit is total and the fold reaches the target as `None`
/// (recorded). Distinct code path from the unit.
fn reference_receiver(tag: &str, parent: Option<u64>) -> Option<u64> {
    if tag == COLLAPSIBLE {
        parent
    } else {
        Some(1)
    }
}

#[test]
fn unit_collapsible_pins_branch_queries_the_parent() {
    // Observed contract (`ZenFolder.mjs:129-136`): under the branch tag the
    // receiver is `this.parentElement` — the target sees the parent (2),
    // the selector is the pinned literal, and the array answers.
    let parent = element(2, "zen-folder", None);
    let root = element(1, COLLAPSIBLE, Some(Box::new(parent)));
    let (ids, seen, selector_ok) = run(&root, vec![10, 11]);
    assert_eq!(seen, Some(2));
    assert!(selector_ok);
    assert_eq!(ids, vec![10, 11]);
}

#[test]
fn edge_other_tags_and_detached_parent() {
    // The else branch: the receiver is `this` (1) — for the observed tag
    // domain (`ZenFolders.mjs:35` compares the same member; the patch side
    // compares `"tab-group"`/`"zen-folder"` —
    // `Tabbrowser-sys-mjs.patch:1038`).
    for tag in ["zen-folder", "tab-group", ""] {
        let root = element(1, tag, Some(Box::new(element(2, "zen-folder", None))));
        let (ids, seen, selector_ok) = run(&root, vec![7]);
        assert_eq!(seen, Some(1), "tag={tag:?}");
        assert!(selector_ok, "tag={tag:?}");
        assert_eq!(ids, vec![7], "tag={tag:?}");
    }
    // The detached-parent side: the original's direct `.parentElement`
    // dereference would throw there; the unit is total and the fold is
    // visible to the target (`None`) — recorded, not dropped.
    let detached = element(1, COLLAPSIBLE, None);
    let (ids, seen, selector_ok) = run(&detached, vec![]);
    assert_eq!(seen, None);
    assert!(selector_ok);
    assert!(ids.is_empty());
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over tags × parent shapes: the routing pins against the
    // reference receiver; the answer pins as-is (the unit answers the
    // target's result, both branches — the `Array.from` fold).
    let tags = [COLLAPSIBLE, "zen-folder", "tab-group", ""];
    let self_answer = [7u64];
    let parent_answer = [10u64, 11];
    for tag in tags {
        for parent in [Some(2u64), None] {
            let root = match parent {
                Some(parent_id) => element(
                    1,
                    tag,
                    Some(Box::new(element(parent_id, "zen-folder", None))),
                ),
                None => element(1, tag, None),
            };
            let is_branch = tag == COLLAPSIBLE;
            let answer: Vec<u64> = if is_branch {
                match parent {
                    Some(_) => parent_answer.to_vec(),
                    None => vec![],
                }
            } else {
                self_answer.to_vec()
            };
            let (ids, seen, selector_ok) = run(&root, answer.clone());
            assert_eq!(ids, answer, "tag={tag:?} parent={parent:?}");
            assert!(selector_ok, "tag={tag:?}");
            assert_eq!(
                seen,
                reference_receiver(tag, parent),
                "tag={tag:?} parent={parent:?}"
            );
        }
    }
}

#[test]
fn receiver_and_selector_pin() {
    // Distinct identity tags pin the receiver selection: the branch tag
    // routes to the parent (2), never the folder (1) or an arbitrary
    // element; the else routes to the folder (1). The selector literal pins
    // character-wise through the recorded flag.
    let parent = element(2, "zen-folder", None);
    let branch_root = element(1, COLLAPSIBLE, Some(Box::new(parent)));
    let (_, branch_seen, branch_sel) = run(&branch_root, vec![]);
    assert_eq!(branch_seen, Some(2));
    assert!(branch_sel);
    let self_root = element(
        1,
        "zen-folder",
        Some(Box::new(element(2, "zen-folder", None))),
    );
    let (_, self_seen, self_sel) = run(&self_root, vec![]);
    assert_eq!(self_seen, Some(1));
    assert!(self_sel);
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated calls over the same carrier and target
    // agree; the carrier survives the call untouched (tag and parent).
    let parent = element(2, "zen-folder", None);
    let root = element(1, COLLAPSIBLE, Some(Box::new(parent)));
    for _ in 0..3 {
        let first = run(&root, vec![3]);
        assert_eq!(first.0, vec![3]);
        assert_eq!(first.1, Some(2));
        assert_eq!(root.tag_name, COLLAPSIBLE);
        assert!(root.parent_element.is_some());
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — used as the carrier's `tag_name` (the one string seam
    // the unit reads): the tag is compared, never interpreted — each inert
    // tag misses the literal and routes to the else branch (the self
    // receiver). The query target and its `Vec` answer are host state. No
    // DOM, no command execution, no panic.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let root = element(1, payload, Some(Box::new(element(2, "zen-folder", None))));
        let (ids, seen, _) = run(&root, vec![5]);
        assert_eq!(seen, Some(1), "payload={payload:?}");
        assert_eq!(ids, vec![5], "payload={payload:?}");
    }
}
