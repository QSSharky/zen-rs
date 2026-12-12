/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

// Changed: clean-room rewrite in Rust; no original code copied.
// Changed: added ZenViewSplitterNodes::remove_node (MPL-2.0 retained; notices retained).

use std::f32;

#[derive(Debug, Clone, Default)]
pub struct PositionToRoot {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

#[derive(Debug, Clone)]
pub struct nsSplitLeafNode {
    pub tab: Option<String>,
    pub size_in_parent: f32,
    pub position_to_root: PositionToRoot,
    pub parent: Option<usize>,
}

impl nsSplitLeafNode {
    pub fn new(tab: Option<String>, size_in_parent: f32) -> Self {
        Self {
            tab,
            size_in_parent,
            position_to_root: PositionToRoot::default(),
            parent: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct nsSplitNode {
    pub direction: String, // "row" or "column"
    pub children: Vec<usize>,
    pub leaf: nsSplitLeafNode,
}

impl nsSplitNode {
    pub fn new(direction: &str, size_in_parent: f32) -> Self {
        Self {
            direction: direction.to_string(),
            children: Vec::new(),
            leaf: nsSplitLeafNode::new(None, size_in_parent),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Node {
    Leaf(nsSplitLeafNode),
    Split(nsSplitNode),
}

impl Node {
    pub fn size_in_parent(&self) -> f32 {
        match self {
            Node::Leaf(l) => l.size_in_parent,
            Node::Split(s) => s.leaf.size_in_parent,
        }
    }

    pub fn parent(&self) -> Option<usize> {
        match self {
            Node::Leaf(l) => l.parent,
            Node::Split(s) => s.leaf.parent,
        }
    }

    pub fn set_parent(&mut self, parent: Option<usize>) {
        match self {
            Node::Leaf(l) => l.parent = parent,
            Node::Split(s) => s.leaf.parent = parent,
        }
    }

    pub fn position_to_root(&self) -> PositionToRoot {
        match self {
            Node::Leaf(l) => l.position_to_root.clone(),
            Node::Split(s) => s.leaf.position_to_root.clone(),
        }
    }

    pub fn set_position_to_root(&mut self, pos: PositionToRoot) {
        match self {
            Node::Leaf(l) => l.position_to_root = pos,
            Node::Split(s) => s.leaf.position_to_root = pos,
        }
    }

    pub fn size_in_parent_mut(&mut self) -> &mut f32 {
        match self {
            Node::Leaf(l) => &mut l.size_in_parent,
            Node::Split(s) => &mut s.leaf.size_in_parent,
        }
    }

    pub fn direction(&self) -> Option<&str> {
        match self {
            Node::Split(s) => Some(s.direction.as_str()),
            _ => None,
        }
    }

    pub fn children_indices(&self) -> Vec<usize> {
        match self {
            Node::Split(s) => s.children.clone(),
            _ => Vec::new(),
        }
    }
}

pub struct ZenViewSplitterNodes {
    pub nodes: Vec<Node>,
}

impl ZenViewSplitterNodes {
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    pub fn add_leaf(&mut self, tab: String, size_in_parent: f32) -> usize {
        let index = self.nodes.len();
        self.nodes
            .push(Node::Leaf(nsSplitLeafNode::new(Some(tab), size_in_parent)));
        index
    }

    pub fn add_split(&mut self, direction: &str, size_in_parent: f32) -> usize {
        let index = self.nodes.len();
        self.nodes
            .push(Node::Split(nsSplitNode::new(direction, size_in_parent)));
        index
    }

    pub fn set_children(&mut self, parent_index: usize, children_indices: Vec<usize>) {
        if parent_index >= self.nodes.len() {
            return;
        }
        for &child_index in &children_indices {
            if child_index < self.nodes.len() {
                self.nodes[child_index].set_parent(Some(parent_index));
            }
        }
        if let Node::Split(ref mut node) = self.nodes[parent_index] {
            node.children = children_indices;
        }
    }

    pub fn add_child(&mut self, parent_index: usize, child_index: usize, prepend: bool) {
        if parent_index >= self.nodes.len() || child_index >= self.nodes.len() {
            return;
        }
        self.nodes[child_index].set_parent(Some(parent_index));
        if let Node::Split(ref mut node) = self.nodes[parent_index] {
            if prepend {
                node.children.insert(0, child_index);
            } else {
                node.children.push(child_index);
            }
        }
    }

    pub fn get_split_node_from_tab(&self, tab: &str) -> Option<usize> {
        self.nodes
            .iter()
            .enumerate()
            .find_map(|(i, node)| match node {
                Node::Leaf(l) if l.tab.as_deref() == Some(tab) => Some(i),
                _ => None,
            })
    }

    /// Pure layout computation from `applyGridLayout`.
    /// Sets `positionToRoot` recursively. DOM `style.inset`, splitters, `_tabToSplitNode`, `maybeDisableOpeningTabOnSplitView` omitted in core.
    pub fn apply_grid_layout(&mut self, node_index: usize) {
        if node_index >= self.nodes.len() {
            return;
        }
        // ensure position_to_root
        let cur = self.nodes[node_index].position_to_root();
        let mut pos = cur;
        if pos.top == 0.0 && pos.bottom == 0.0 && pos.left == 0.0 && pos.right == 0.0 {
            pos = PositionToRoot {
                top: 0.0,
                bottom: 0.0,
                left: 0.0,
                right: 0.0,
            };
        }
        self.nodes[node_index].set_position_to_root(pos.clone());

        let children = self.nodes[node_index].children_indices();
        if children.is_empty() {
            // leaf
            return;
        }

        let node_root_position = self.nodes[node_index].position_to_root();
        let root_to_node_width_ratio =
            (100.0 - node_root_position.right - node_root_position.left) / 100.0;
        let root_to_node_height_ratio =
            (100.0 - node_root_position.bottom - node_root_position.top) / 100.0;

        let _splitters_needed = children.len().saturating_sub(1);
        let mut left_offset = node_root_position.left;
        let mut top_offset = node_root_position.top;
        let direction = self.nodes[node_index]
            .direction()
            .unwrap_or("row")
            .to_string();

        for &child_idx in &children {
            if child_idx >= self.nodes.len() {
                continue;
            }
            let child_width = self.width_in_parent(child_idx);
            let child_height = self.height_in_parent(child_idx);
            let child_size_in_parent = self.nodes[child_idx].size_in_parent();
            let child_root_position = PositionToRoot {
                top: top_offset,
                right: 100.0 - (left_offset + child_width * root_to_node_width_ratio),
                bottom: 100.0 - (top_offset + child_height * root_to_node_height_ratio),
                left: left_offset,
            };
            self.nodes[child_idx].set_position_to_root(child_root_position.clone());
            self.apply_grid_layout(child_idx);

            if direction == "column" {
                top_offset += child_size_in_parent * root_to_node_height_ratio;
            } else {
                left_offset += child_size_in_parent * root_to_node_width_ratio;
            }
            // splitter styling omitted (DOM)
        }
        // maybeDisableOpeningTabOnSplitView omitted (DOM)
    }

    pub fn height_in_parent(&self, node_index: usize) -> f32 {
        if node_index >= self.nodes.len() {
            return 100.0;
        }
        let node = &self.nodes[node_index];
        let size = node.size_in_parent();
        if let Some(parent_idx) = node.parent() {
            if parent_idx < self.nodes.len() {
                if let Node::Split(ref parent) = self.nodes[parent_idx] {
                    if parent.direction == "column" {
                        return size;
                    }
                }
            }
        }
        100.0
    }

    pub fn width_in_parent(&self, node_index: usize) -> f32 {
        if node_index >= self.nodes.len() {
            return 100.0;
        }
        let node = &self.nodes[node_index];
        let size = node.size_in_parent();
        if let Some(parent_idx) = node.parent() {
            if parent_idx < self.nodes.len() {
                if let Node::Split(ref parent) = self.nodes[parent_idx] {
                    if parent.direction == "row" {
                        return size;
                    }
                }
            }
        }
        100.0
    }

    /// Clean-room port of `ZenViewSplitter.removeNode` (`src/zen/split-view/ZenViewSplitter.mjs:641-680`).
    ///
    /// Removes `to_remove` from its parent's `children` and adjusts `size_in_parent`
    /// like the original. Returns the node that has to be updated:
    /// `Some(parent)`, `Some(grandparent)`, or `Some(left_over_child)`.
    /// Returns `None` for invalid input instead of panicking.
    ///
    /// Omitted on purpose: DOM splitters and `_removeNodeSplitters`
    /// (`ZenViewSplitter.mjs:642`, `668`, `670`, `687-696`). No DOM is touched.
    /// Original root case updates `viewData.layoutTree` (`673-679`); this core type
    /// has no `_data`/`SplitData`, so callers use the returned `Some(left_over_child)`
    /// to update their stored root. `positionToRoot=null` in JS is represented as
    /// `PositionToRoot::default()` because Rust `PositionToRoot` is not `Option`.
    /// Does not remove `to_remove` from `nodes`; it only detaches it from its parent.
    pub fn remove_node(&mut self, to_remove: usize) -> Option<usize> {
        // Safe lookup: `to_remove` may be out of bounds; never index blindly.
        let to_remove_node = self.nodes.get(to_remove)?;
        let parent_index = to_remove_node.parent().filter(|&p| p < self.nodes.len())?;
        let removed_size_in_parent = to_remove_node.size_in_parent();
        let parent_size_in_parent = self.nodes[parent_index].size_in_parent();

        // `indexOf(toRemove)` in JS; invalid trees return None instead of `splice(-1, 1)`.
        let child_index = self.nodes[parent_index]
            .children_indices()
            .iter()
            .position(|&c| c == to_remove)?;

        // `parent.children.splice(childIndex, 1)`.
        match self.nodes[parent_index] {
            Node::Split(ref mut parent) => {
                if child_index < parent.children.len() {
                    parent.children.remove(child_index);
                } else {
                    return None;
                }
            }
            Node::Leaf(_) => return None,
        }

        let parent_children_after = self.nodes[parent_index].children_indices();

        // Original checks `parent.children.length !== 1`, not just `> 1`.
        if parent_children_after.len() != 1 {
            let other_node_increase = 100.0f32 / (100.0f32 - removed_size_in_parent);
            for &child in &parent_children_after {
                if child < self.nodes.len() {
                    *self.nodes[child].size_in_parent_mut() *= other_node_increase;
                }
            }
            return Some(parent_index);
        }

        // `parent.children.length === 1`: leftover node takes place of parent.
        let left_over_child = match parent_children_after.first() {
            Some(&c) => c,
            None => return None,
        };
        if left_over_child >= self.nodes.len() {
            return None;
        }

        // `leftOverChild.sizeInParent = parent.sizeInParent`.
        *self.nodes[left_over_child].size_in_parent_mut() = parent_size_in_parent;

        let grandparent_index = match self.nodes[parent_index].parent() {
            Some(g) if g < self.nodes.len() => g,
            Some(_) => return None,
            None => {
                // No `parent.parent`: `parent` is root.
                // `leftOverChild.parent = null`.
                self.nodes[left_over_child].set_parent(None);
                // JS `leftOverChild.positionToRoot = null`; no `Option` here.
                self.nodes[left_over_child].set_position_to_root(PositionToRoot::default());
                return Some(left_over_child);
            }
        };

        // `idx = parent.parent.children.indexOf(parent)`.
        let idx = match self.nodes[grandparent_index]
            .children_indices()
            .iter()
            .position(|&c| c == parent_index)
        {
            Some(i) => i,
            None => return None,
        };

        let same_direction =
            self.nodes[grandparent_index].direction() == self.nodes[left_over_child].direction();

        if !same_direction {
            // `parent.parent.direction !== leftOverChild.direction`.
            // `leftOverChild.parent = parent.parent; parent.parent.children[idx] = leftOverChild`.
            self.nodes[left_over_child].set_parent(Some(grandparent_index));
            match self.nodes[grandparent_index] {
                Node::Split(ref mut grandparent) => {
                    if idx < grandparent.children.len() {
                        grandparent.children[idx] = left_over_child;
                    } else {
                        return None;
                    }
                }
                Node::Leaf(_) => return None,
            }
        } else {
            // `node cannot have same direction as it's parent`.
            // Splice `leftOverChild.children` in place of `parent`; scale and re-parent children.
            let left_over_children = self.nodes[left_over_child].children_indices();
            let scale = parent_size_in_parent / 100.0f32;
            for &child in &left_over_children {
                if child < self.nodes.len() {
                    *self.nodes[child].size_in_parent_mut() *= scale;
                    self.nodes[child].set_parent(Some(grandparent_index));
                }
            }
            match self.nodes[grandparent_index] {
                Node::Split(ref mut grandparent) => {
                    if idx < grandparent.children.len() {
                        grandparent
                            .children
                            .splice(idx..=idx, left_over_children.iter().copied());
                    } else {
                        return None;
                    }
                }
                Node::Leaf(_) => return None,
            }
        }

        // `_removeNodeSplitters(leftOverChild, false)` and `_removeNodeSplitters(parent, false)` omitted.
        Some(grandparent_index)
    }
}

/// `applyGridLayout` root case `leftOverChild.positionToRoot=null`. `PositionToRoot` not `Option`; reset to default.
pub fn reset_position_to_root(nodes: &mut [Node], node_index: usize) {
    if node_index >= nodes.len() {
        return;
    }
    nodes[node_index].set_position_to_root(PositionToRoot::default());
}
