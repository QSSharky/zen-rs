// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#[cfg(test)]
mod tests {
    use crate::zen::split_view::ZenViewSplitter;

    #[test]
    fn test_calculate_layout_tree_vsep() {
        let mut splitter = ZenViewSplitter::new();
        let tabs = vec!["tab1".to_string(), "tab2".to_string()];
        let root_idx = splitter.calculate_layout_tree(tabs, "vsep");
        
        let node = splitter.nodes.nodes[root_idx].borrow();
        if let crate::zen::split_view::nodes::Node::Split(ref node) = *node {
            assert_eq!(node.direction, "row");
            assert_eq!(node.children.len(), 2);
        } else {
            panic!("Expected split node");
        }
    }

    #[test]
    fn test_calculate_layout_tree_hsep() {
        let mut splitter = ZenViewSplitter::new();
        let tabs = vec!["tab1".to_string(), "tab2".to_string()];
        let root_idx = splitter.calculate_layout_tree(tabs, "hsep");
        
        let node = splitter.nodes.nodes[root_idx].borrow();
        if let crate::zen::split_view::nodes::Node::Split(ref node) = *node {
            assert_eq!(node.direction, "column");
            assert_eq!(node.children.len(), 2);
        } else {
            panic!("Expected split node");
        }
    }

    #[test]
    fn test_calculate_layout_tree_grid_even() {
        let mut splitter = ZenViewSplitter::new();
        let tabs = vec![
            "tab1".to_string(),
            "tab2".to_string(),
            "tab3".to_string(),
            "tab4".to_string(),
        ];
        let root_idx = splitter.calculate_layout_tree(tabs, "grid");
        
        let node = splitter.nodes.nodes[root_idx].borrow();
        if let crate::zen::split_view::nodes::Node::Split(ref node) = *node {
            assert_eq!(node.direction, "row");
            assert_eq!(node.children.len(), 2);
        } else {
            panic!("Expected split node");
        }
    }

    #[test]
    fn test_calculate_layout_tree_grid_odd() {
        let mut splitter = ZenViewSplitter::new();
        let tabs = vec![
            "tab1".to_string(),
            "tab2".to_string(),
            "tab3".to_string(),
            "tab4".to_string(),
            "tab5".to_string(),
        ];
        let root_idx = splitter.calculate_layout_tree(tabs, "grid");
        
        let node = splitter.nodes.nodes[root_idx].borrow();
        if let crate::zen::split_view::nodes::Node::Split(ref node) = *node {
            assert_eq!(node.direction, "row");
            assert_eq!(node.children.len(), 3);
        } else {
            panic!("Expected split node");
        }
    }
}
