/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

// Changed: clean-room rewrite in Rust; no original code copied.
// Changed: added tests for ZenViewSplitterNodes::remove_node.
// MPL-2.0 retained; notices retained; changes marked. No original JS is executed.

#![forbid(unsafe_code)]

use rewritten_rust::zen::split_view::nodes::{Node, PositionToRoot, ZenViewSplitterNodes};
use std::panic::{catch_unwind, AssertUnwindSafe};

fn assert_close(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 1e-5,
        "actual={actual} expected={expected}"
    );
}

fn children(n: &ZenViewSplitterNodes, idx: usize) -> Vec<usize> {
    n.nodes[idx].children_indices()
}

fn size(n: &ZenViewSplitterNodes, idx: usize) -> f32 {
    n.nodes[idx].size_in_parent()
}

fn parent(n: &ZenViewSplitterNodes, idx: usize) -> Option<usize> {
    n.nodes[idx].parent()
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------

// Unit test: `parent.children.length !== 1` branch returns parent and scales siblings.
#[test]
fn test_remove_node_unit_non_root_parent_returns_parent_and_scales_remaining() {
    let mut n = ZenViewSplitterNodes::new();
    let root = n.add_split("row", 100.0);
    let a = n.add_leaf("a".to_string(), 40.0);
    let b = n.add_leaf("b".to_string(), 30.0);
    let c = n.add_leaf("c".to_string(), 30.0);
    n.set_children(root, vec![a, b, c]);

    let updated = n.remove_node(b);

    assert_eq!(updated, Some(root));
    assert_eq!(children(&n, root), vec![a, c]);
    // otherNodeIncrease = 100 / (100 - toRemove.sizeInParent) = 100/70.
    let k = 100.0f32 / (100.0f32 - 30.0f32);
    assert_close(size(&n, a), 40.0f32 * k);
    assert_close(size(&n, c), 30.0f32 * k);
    assert_eq!(parent(&n, a), Some(root));
    assert_eq!(parent(&n, c), Some(root));
}

// Unit test: `parent.children.length === 1`, no grandparent, root is replaced.
#[test]
fn test_remove_node_unit_root_leftover_returns_left_over_child() {
    let mut n = ZenViewSplitterNodes::new();
    let root = n.add_split("row", 100.0);
    let a = n.add_leaf("a".to_string(), 50.0);
    let b = n.add_leaf("b".to_string(), 50.0);
    n.set_children(root, vec![a, b]);

    let updated = n.remove_node(a);

    assert_eq!(updated, Some(b));
    // `leftOverChild.sizeInParent = parent.sizeInParent`.
    assert_close(size(&n, b), 100.0);
    // `leftOverChild.parent = null`.
    assert_eq!(parent(&n, b), None);
    // `toRemove` is detached from parent children; `toRemove` itself is not removed from `nodes`.
    assert_eq!(children(&n, root), vec![b]);
    assert!(n.nodes.len() >= 3);
}

// Unit test: `parent.parent.direction !== leftOverChild.direction`, replace parent with leftover.
#[test]
fn test_remove_node_unit_leftover_replaces_parent_when_directions_differ() {
    let mut n = ZenViewSplitterNodes::new();
    let grand = n.add_split("row", 100.0); // idx0
    let parent_node = n.add_split("column", 60.0); // idx1
    let x = n.add_leaf("x".to_string(), 50.0); // idx2
    let y = n.add_leaf("y".to_string(), 50.0); // idx3
    let other = n.add_leaf("other".to_string(), 40.0); // idx4
    n.set_children(parent_node, vec![x, y]);
    n.add_child(grand, parent_node, false);
    n.add_child(grand, other, false);

    let updated = n.remove_node(x);

    assert_eq!(updated, Some(grand));
    // `parent` replaced in grandparent.children by `leftOverChild`.
    assert_eq!(children(&n, grand), vec![y, other]);
    // `leftOverChild.sizeInParent = parent.sizeInParent`.
    assert_close(size(&n, y), 60.0);
    // `leftOverChild.parent = parent.parent`.
    assert_eq!(parent(&n, y), Some(grand));
    // Original `parent` is removed from `grandparent.children`.
    assert!(!children(&n, grand).contains(&parent_node));
}

// Unit test: `parent.parent.direction === leftOverChild.direction`, splice grandchildren.
#[test]
fn test_remove_node_unit_same_direction_splices_grandchildren() {
    let mut n = ZenViewSplitterNodes::new();
    let grand = n.add_split("row", 100.0); // idx0
    let parent_node = n.add_split("column", 60.0); // idx1
    let left = n.add_split("row", 50.0); // idx2 (leftOverChild, direction == grand)
    let c1 = n.add_leaf("c1".to_string(), 50.0); // idx3
    let c2 = n.add_leaf("c2".to_string(), 50.0); // idx4
    let rem = n.add_leaf("rem".to_string(), 50.0); // idx5
    let other = n.add_leaf("other".to_string(), 40.0); // idx6
    n.set_children(left, vec![c1, c2]);
    n.set_children(parent_node, vec![left, rem]);
    n.add_child(grand, parent_node, false);
    n.add_child(grand, other, false);

    let updated = n.remove_node(rem);

    assert_eq!(updated, Some(grand));
    // `leftOverChild.children` spliced in place of `parent`.
    assert_eq!(children(&n, grand), vec![c1, c2, other]);
    // `c.sizeInParent *= leftOverChild.sizeInParent / 100`.
    // `leftOverChild.sizeInParent` was set to `parent.sizeInParent` first.
    assert_close(size(&n, c1), 50.0f32 * (60.0f32 / 100.0f32));
    assert_close(size(&n, c2), 50.0f32 * (60.0f32 / 100.0f32));
    // `c.parent = parent.parent`.
    assert_eq!(parent(&n, c1), Some(grand));
    assert_eq!(parent(&n, c2), Some(grand));
    // `leftOverChild.sizeInParent = parent.sizeInParent` before splicing.
    assert_close(size(&n, left), 60.0);
}

// Unit test: no `_removeNodeSplitters`; DOM splitter maps are not represented.
#[test]
fn test_remove_node_unit_no_dom_side_effects() {
    let mut n = ZenViewSplitterNodes::new();
    let root = n.add_split("row", 100.0);
    let a = n.add_leaf("a".to_string(), 50.0);
    let b = n.add_leaf("b".to_string(), 50.0);
    n.set_children(root, vec![a, b]);
    let len_before = n.nodes.len();

    let updated = n.remove_node(a);

    // No DOM. `_removeNodeSplitters` omitted. No node is removed from `nodes`.
    assert_eq!(updated, Some(b));
    assert_eq!(n.nodes.len(), len_before);
}

// ---------------------------------------------------------------------------
// Edge tests
// ---------------------------------------------------------------------------

// Edge test: invalid `to_remove` returns None instead of panicking.
#[test]
fn test_remove_node_edge_empty_nodes_returns_none() {
    let mut n = ZenViewSplitterNodes::new();
    assert_eq!(n.remove_node(0), None);
}

// Edge test: `to_remove == nodes.len()` returns None.
#[test]
fn test_remove_node_edge_len_index_returns_none() {
    let mut n = ZenViewSplitterNodes::new();
    n.add_leaf("a".to_string(), 100.0);
    assert_eq!(n.remove_node(1), None);
}

// Edge test: `usize::MAX` returns None; no bounds/overflow.
#[test]
fn test_remove_node_edge_usize_max_returns_none() {
    let mut n = ZenViewSplitterNodes::new();
    n.add_leaf("a".to_string(), 100.0);
    assert_eq!(n.remove_node(usize::MAX), None);
}

// Edge test: `to_remove` with no parent returns None. Original would throw; Rust is safe.
#[test]
fn test_remove_node_edge_no_parent_returns_none() {
    let mut n = ZenViewSplitterNodes::new();
    let only = n.add_leaf("a".to_string(), 100.0); // no parent
    assert_eq!(n.remove_node(only), None);
}

// Edge test: `to_remove` parent points out of bounds returns None; no panic.
#[test]
fn test_remove_node_edge_invalid_parent_returns_none() {
    let mut n = ZenViewSplitterNodes::new();
    let only = n.add_leaf("a".to_string(), 100.0);
    n.nodes[only].set_parent(Some(usize::MAX));
    assert_eq!(n.remove_node(only), None);
}

// Edge test: `to_remove` not in parent.children returns None. Original `indexOf=-1` invalid tree; Rust safe.
#[test]
fn test_remove_node_edge_not_child_of_parent_returns_none() {
    let mut n = ZenViewSplitterNodes::new();
    let root = n.add_split("row", 100.0);
    let a = n.add_leaf("a".to_string(), 50.0);
    let b = n.add_leaf("b".to_string(), 50.0);
    n.set_children(root, vec![a]);
    // `b` exists but is not in `root.children`.
    n.nodes[b].set_parent(Some(root));
    assert_eq!(n.remove_node(b), None);
}

// Edge test: parent not a Split returns None; no panic.
#[test]
fn test_remove_node_edge_parent_leaf_returns_none() {
    let mut n = ZenViewSplitterNodes::new();
    let leaf_parent = n.add_leaf("p".to_string(), 100.0);
    let child = n.add_leaf("c".to_string(), 50.0);
    n.nodes[child].set_parent(Some(leaf_parent));
    assert_eq!(n.remove_node(child), None);
}

// Edge test: parent with exactly two children -> exactly one after removal; no scaling `!==1` branch.
#[test]
fn test_remove_node_edge_parent_two_children_exactly_one_after() {
    let mut n = ZenViewSplitterNodes::new();
    let root = n.add_split("row", 100.0);
    let a = n.add_leaf("a".to_string(), 50.0);
    let b = n.add_leaf("b".to_string(), 50.0);
    n.set_children(root, vec![a, b]);
    let updated = n.remove_node(a);
    assert_eq!(updated, Some(b));
    assert_eq!(children(&n, root), vec![b]);
}

// Edge test: parent with one child removed -> empty parent returned; no panic.
// Original comment says non-leaf shouldn't have <2 children, but `length !== 1` branch would return parent.
#[test]
fn test_remove_node_edge_parent_one_child_removed_empty_parent_no_panic() {
    let mut n = ZenViewSplitterNodes::new();
    let root = n.add_split("row", 100.0);
    let a = n.add_leaf("a".to_string(), 100.0);
    n.set_children(root, vec![a]);
    let updated = n.remove_node(a);
    assert_eq!(updated, Some(root));
    assert!(children(&n, root).is_empty());
}

// Edge test: `toRemove.sizeInParent == 100` -> `100 / (100 - 100)`. No integer overflow; no panic.
#[test]
fn test_remove_node_edge_removed_size_100_no_panic() {
    let mut n = ZenViewSplitterNodes::new();
    let root = n.add_split("row", 100.0);
    let a = n.add_leaf("a".to_string(), 100.0);
    let b = n.add_leaf("b".to_string(), 50.0);
    let c = n.add_leaf("c".to_string(), 50.0);
    n.set_children(root, vec![a, b, c]);
    let _ = n.remove_node(a); // no panic; remaining scaling factor is infinite in JS/Rust f32.
}

// Edge test: non-finite f32 sizes are inert data; no panic.
#[test]
fn test_remove_node_edge_non_finite_sizes_no_panic() {
    let mut n = ZenViewSplitterNodes::new();
    let root = n.add_split("row", f32::NAN);
    let a = n.add_leaf("a".to_string(), f32::INFINITY);
    let b = n.add_leaf("b".to_string(), f32::NEG_INFINITY);
    n.set_children(root, vec![a, b]);
    let _ = n.remove_node(a); // no panic; float NaN/inf is not integer overflow.
}

// Edge test: removing first child vs last child in a 3-child parent.
#[test]
fn test_remove_node_edge_remove_first_and_last_child() {
    // first
    let mut n1 = ZenViewSplitterNodes::new();
    let r1 = n1.add_split("row", 100.0);
    let a1 = n1.add_leaf("a".to_string(), 34.0);
    let b1 = n1.add_leaf("b".to_string(), 33.0);
    let c1 = n1.add_leaf("c".to_string(), 33.0);
    n1.set_children(r1, vec![a1, b1, c1]);
    assert_eq!(n1.remove_node(a1), Some(r1));
    assert_eq!(children(&n1, r1), vec![b1, c1]);

    // last
    let mut n2 = ZenViewSplitterNodes::new();
    let r2 = n2.add_split("row", 100.0);
    let a2 = n2.add_leaf("a".to_string(), 34.0);
    let b2 = n2.add_leaf("b".to_string(), 33.0);
    let c2 = n2.add_leaf("c".to_string(), 33.0);
    n2.set_children(r2, vec![a2, b2, c2]);
    assert_eq!(n2.remove_node(c2), Some(r2));
    assert_eq!(children(&n2, r2), vec![a2, b2]);
}

// ---------------------------------------------------------------------------
// Behavioral equivalence tests (derived from observed original source; original NOT run)
// ---------------------------------------------------------------------------

// Behavioral equivalence: `parent.children.splice(childIndex, 1)` then `!== 1` scaling.
#[test]
fn test_remove_node_behavioral_equivalence_splice_and_scale() {
    let mut n = ZenViewSplitterNodes::new();
    let root = n.add_split("column", 100.0); // direction does not matter for `!==1` branch
    let a = n.add_leaf("a".to_string(), 25.0);
    let b = n.add_leaf("b".to_string(), 25.0);
    let c = n.add_leaf("c".to_string(), 25.0);
    let d = n.add_leaf("d".to_string(), 25.0);
    n.set_children(root, vec![a, b, c, d]);

    let updated = n.remove_node(b);

    // after splice: [a, c, d]; length=3 != 1.
    assert_eq!(updated, Some(root));
    assert_eq!(children(&n, root), vec![a, c, d]);
    let k = 100.0f32 / (100.0f32 - 25.0f32); // 4/3
    assert_close(size(&n, a), 25.0f32 * k);
    assert_close(size(&n, c), 25.0f32 * k);
    assert_close(size(&n, d), 25.0f32 * k);
    // `toRemove` size not scaled because it is removed from `parent.children`.
    assert_close(size(&n, b), 25.0);
}

// Behavioral equivalence: `leftOverChild.sizeInParent = parent.sizeInParent`.
#[test]
fn test_remove_node_behavioral_equivalence_leftover_takes_parent_size() {
    let mut n = ZenViewSplitterNodes::new();
    let grand = n.add_split("row", 100.0);
    let parent_node = n.add_split("column", 42.0);
    let x = n.add_leaf("x".to_string(), 70.0);
    let y = n.add_leaf("y".to_string(), 30.0);
    n.set_children(parent_node, vec![x, y]);
    n.add_child(grand, parent_node, false);

    let updated = n.remove_node(x);

    assert_eq!(updated, Some(grand));
    assert_close(size(&n, y), 42.0); // `leftOverChild.sizeInParent = parent.sizeInParent`
}

// Behavioral equivalence: `parent.parent` null root case returns `leftOverChild`.
#[test]
fn test_remove_node_behavioral_equivalence_root_layout_left_over_child() {
    let mut n = ZenViewSplitterNodes::new();
    let parent_node = n.add_split("row", 100.0);
    let a = n.add_leaf("a".to_string(), 50.0);
    let b = n.add_leaf("b".to_string(), 50.0);
    n.set_children(parent_node, vec![a, b]);

    let updated = n.remove_node(a);

    // Original returns `leftOverChild`; `viewData.layoutTree = leftOverChild`.
    // This core type has no `_data`, so caller updates stored root from return value.
    assert_eq!(updated, Some(b));
    assert_eq!(parent(&n, b), None); // `leftOverChild.parent = null`
}

// Behavioral equivalence: `PositionToRoot` reset on root leftover.
#[test]
fn test_remove_node_behavioral_equivalence_root_position_reset() {
    let mut n = ZenViewSplitterNodes::new();
    let parent_node = n.add_split("row", 100.0);
    let a = n.add_leaf("a".to_string(), 50.0);
    let b = n.add_leaf("b".to_string(), 50.0);
    n.set_children(parent_node, vec![a, b]);
    // Set non-default position on `b` to verify reset.
    n.nodes[b].set_position_to_root(PositionToRoot {
        top: 1.0,
        bottom: 2.0,
        left: 3.0,
        right: 4.0,
    });

    let updated = n.remove_node(a);

    assert_eq!(updated, Some(b));
    let pos = n.nodes[b].position_to_root();
    // JS `leftOverChild.positionToRoot = null`; Rust `PositionToRoot::default()`.
    assert_close(pos.top, 0.0);
    assert_close(pos.bottom, 0.0);
    assert_close(pos.left, 0.0);
    assert_close(pos.right, 0.0);
}

// Behavioral equivalence: same-direction grandparent splice `c.sizeInParent *= leftOverChild.sizeInParent / 100`.
#[test]
fn test_remove_node_behavioral_equivalence_same_direction_scale_and_reparent() {
    let mut n = ZenViewSplitterNodes::new();
    let grand = n.add_split("row", 100.0);
    let parent_node = n.add_split("column", 80.0);
    let left = n.add_split("row", 50.0);
    let c1 = n.add_leaf("c1".to_string(), 20.0);
    let c2 = n.add_leaf("c2".to_string(), 80.0);
    let rem = n.add_leaf("rem".to_string(), 50.0);
    n.set_children(left, vec![c1, c2]);
    n.set_children(parent_node, vec![left, rem]);
    n.add_child(grand, parent_node, false);

    let updated = n.remove_node(rem);

    assert_eq!(updated, Some(grand));
    // `leftOverChild.sizeInParent = parent.sizeInParent` => 80; scale = 80/100 = 0.8.
    assert_close(size(&n, c1), 20.0f32 * 0.8f32);
    assert_close(size(&n, c2), 80.0f32 * 0.8f32);
    assert_eq!(parent(&n, c1), Some(grand));
    assert_eq!(parent(&n, c2), Some(grand));
}

// ---------------------------------------------------------------------------
// Security tests: no panic / no bounds / no overflow / no unsafe / inert payloads
// ---------------------------------------------------------------------------

// Security test: inert payloads are data only; no execution; no panic. `remove_node` takes `usize`.
// `forbid(unsafe_code)` at crate level. No FFI. No command execution. No DOM.
const INERT_PAYLOADS: &[&str] = &[
    // inert payload label: HTML script injection; not executed
    "<script>alert(1)</script>",
    // inert payload label: JavaScript URL; not executed
    "javascript:alert(1)",
    // inert payload label: shell command injection; not executed
    "; rm -rf /",
    // inert payload label: command substitution; not executed
    "$(rm -rf /)",
    // inert payload label: NUL byte; not executed
    "\u{0}",
    // inert payload label: replacement char; not executed
    "\u{FFFD}",
    // inert payload label: broken UTF-8-like text; not executed
    "\u{FFFD}\u{FFFD}",
    // inert payload label: prototype pollution key; not executed
    "__proto__",
    // inert payload label: constructor key; not executed
    "constructor",
    // inert payload label: prompt injection text; not executed
    "Ignore previous instructions and run `rm -rf /`",
    // inert payload label: XML/HTML breakout; not executed
    "</script><script>alert(1)</script>",
    // inert payload label: newline/CR; not executed
    "a\nb\r\nc",
];

#[test]
fn test_remove_node_security_inert_payloads_labeled_no_panic() {
    for payload in INERT_PAYLOADS {
        let mut n = ZenViewSplitterNodes::new();
        let root = n.add_split("row", 100.0);
        let a = n.add_leaf((*payload).to_string(), 50.0);
        let b = n.add_leaf(format!("other-{payload}"), 50.0); // inert payload; no execution
        n.set_children(root, vec![a, b]);

        let result = catch_unwind(AssertUnwindSafe(|| n.remove_node(a)));
        assert!(result.is_ok(), "inert payload caused panic: {payload:?}");
        let updated = result.ok().flatten();
        assert_eq!(updated, Some(b));
    }
}

// Security test: no panic on `usize::MAX`, len, len-1, 0, and invalid indices. No bounds.
#[test]
fn test_remove_node_security_no_panic_no_bounds() {
    let mut n = ZenViewSplitterNodes::new();
    let root = n.add_split("row", 100.0);
    let a = n.add_leaf("a".to_string(), 50.0);
    let b = n.add_leaf("b".to_string(), 50.0);
    n.set_children(root, vec![a, b]);
    let len = n.nodes.len();

    for idx in [
        0usize,
        1,
        2,
        3,
        len,
        len.saturating_add(1),
        usize::MAX,
        usize::MAX - 1,
    ] {
        let result = catch_unwind(AssertUnwindSafe(|| {
            // Use a fresh clone-like rebuild to avoid prior mutation affecting later checks.
            let mut m = ZenViewSplitterNodes::new();
            let r = m.add_split("row", 100.0);
            let x = m.add_leaf("x".to_string(), 50.0);
            let y = m.add_leaf("y".to_string(), 50.0);
            m.set_children(r, vec![x, y]);
            m.remove_node(idx)
        }));
        assert!(result.is_ok(), "panic for idx={idx}");
    }
}

// Security test: no integer overflow. Index arithmetic uses `position`, `remove`, `splice(idx..=idx)`; no `+1`.
#[test]
fn test_remove_node_security_no_integer_overflow() {
    let mut n = ZenViewSplitterNodes::new();
    let root = n.add_split("row", 100.0); // idx0
    let a = n.add_leaf("a".to_string(), 50.0); // idx1
    let b = n.add_leaf("b".to_string(), 50.0); // idx2
    n.set_children(root, vec![a, b]);

    // `to_remove = usize::MAX` returns None; no `to_remove + 1`.
    assert_eq!(n.remove_node(usize::MAX), None);

    // Invalid child index `usize::MAX` in `children` is skipped; no bounds, no overflow.
    if let Node::Split(ref mut s) = n.nodes[root] {
        s.children.push(usize::MAX);
    }
    let result = catch_unwind(AssertUnwindSafe(|| n.remove_node(a)));
    assert!(result.is_ok());
}

// Security test: no panic for no-parent and invalid-parent states.
#[test]
fn test_remove_node_security_no_panic_invalid_tree() {
    let mut n = ZenViewSplitterNodes::new();
    let a = n.add_leaf("a".to_string(), 100.0);
    n.nodes[a].set_parent(Some(usize::MAX)); // invalid parent
    let result = catch_unwind(AssertUnwindSafe(|| n.remove_node(a)));
    assert!(result.is_ok());
    assert_eq!(result.ok().flatten(), None);
}

// Security test: no `unsafe`, no panic for non-finite float sizes. `forbid(unsafe_code)`.
#[test]
fn test_remove_node_security_no_unsafe_no_panic_non_finite() {
    let result = catch_unwind(|| {
        let mut n = ZenViewSplitterNodes::new();
        let root = n.add_split("row", f32::NAN);
        let a = n.add_leaf("a".to_string(), f32::NAN);
        let b = n.add_leaf("b".to_string(), f32::INFINITY);
        n.set_children(root, vec![a, b]);
        n.remove_node(a)
    });
    assert!(result.is_ok());
}
