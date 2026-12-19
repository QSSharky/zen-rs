// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `renderItems()` —
// src/zen/library/sections/ZenLibraryHistorySection.mjs:758-782
// (Q1626 — size 25 > 20 → PER-BRANCH unit tests required by GOAL §3
// (the branch_<case> naming); SYNC, PUBLIC). The guard chain over the
// visits state + the two template shapes. Pins from probe
// b346_probe.js IT1-IT12 (Node v24 host-language reimplementation;
// NOT original-code runs). FAMILY: the B346 render template trio
// (decision 6 — QUESTIONS.md:205; the RenderNode descriptor is the
// B343 anchor downloads.rs:1079, sibling-module reference — the B344
// style). The three in-family legs ride as seams (the B243/B343
// recorded-call precedent): render_empty (FnOnce — at most one call),
// render_group_header + render_visits (Fn — the repeat legs fire per
// group). The « » whitespace between the interpolations is NOT
// modelled (the B343 rule — IT9).
use rewritten_rust::zen::library::sections::downloads::RenderNode;
use rewritten_rust::zen::library::sections::history::{
    render_items, RenderItemsContent, RenderVisits, VisitKeyParts, VisitsKey,
};
use std::cell::Cell;
use std::cell::RefCell;

/// The run_-helper MIRRORS the port signature argument-for-argument
/// (the B270 convention — the FOUR-argument order is structurally
/// pinned: visits, render_empty, render_group_header, render_visits).
#[allow(clippy::type_complexity)]
fn run_render_items(
    visits: Option<&RenderVisits>,
    render_empty: impl FnOnce() -> RenderNode,
    render_group_header: impl Fn(&VisitsKey) -> RenderNode,
    render_visits: impl Fn(&[VisitKeyParts]) -> Vec<RenderNode>,
) -> Option<RenderItemsContent> {
    render_items(visits, render_empty, render_group_header, render_visits)
}

fn vkey(guid: &str, date_ms: i64) -> VisitKeyParts {
    VisitKeyParts {
        guid: guid.to_string(),
        date_ms,
    }
}

fn day_key(ms: i64) -> VisitsKey {
    VisitsKey::Day(ms)
}

fn site_key(name: &str) -> VisitsKey {
    VisitsKey::Site(name.to_string())
}

/// The EMPTY-MARKER stub (the probe's renderEmpty leg marker).
fn empty_marker() -> RenderNode {
    RenderNode::Element {
        tag: "div",
        attrs: vec![("data-l10n-id", "EMPTY-MARKER".to_string())],
        children: vec![],
    }
}

/// The header stub — an h3 carrying «HDR:» + the key description.
fn hdr_node(key: &VisitsKey) -> RenderNode {
    let desc = match key {
        VisitsKey::Day(day) => format!("D{day}"),
        VisitsKey::Site(site) => format!("S:{site}"),
    };
    RenderNode::Element {
        tag: "h3",
        attrs: vec![],
        children: vec![RenderNode::Text(format!("HDR:{desc}"))],
    }
}

/// The visits stub — one span per visit («V» + the guid).
fn visit_nodes(list: &[VisitKeyParts]) -> Vec<RenderNode> {
    list.iter()
        .map(|v| RenderNode::Element {
            tag: "span",
            attrs: vec![],
            children: vec![RenderNode::Text(format!("V:{}", v.guid))],
        })
        .collect()
}

/// The recorded-legs bundle (the E0716 discipline: the borrows are
/// scoped inside the closures; the counters live OUTSIDE).
struct Rec {
    empty_calls: Cell<usize>,
    hdr_keys: RefCell<Vec<String>>,
    visits_lists: RefCell<Vec<Vec<String>>>,
}

impl Rec {
    fn new() -> Rec {
        Rec {
            empty_calls: Cell::new(0),
            hdr_keys: RefCell::new(Vec::new()),
            visits_lists: RefCell::new(Vec::new()),
        }
    }
    fn run(&self, visits: Option<&RenderVisits>) -> Option<RenderItemsContent> {
        run_render_items(
            visits,
            || {
                self.empty_calls.set(self.empty_calls.get() + 1);
                empty_marker()
            },
            |key| {
                let desc = match key {
                    VisitsKey::Day(day) => format!("D{day}"),
                    VisitsKey::Site(site) => format!("S:{site}"),
                };
                self.hdr_keys.borrow_mut().push(desc);
                hdr_node(key)
            },
            |list| {
                self.visits_lists
                    .borrow_mut()
                    .push(list.iter().map(|v| v.guid.clone()).collect());
                visit_nodes(list)
            },
        )
    }
}

fn group_div(children: Vec<RenderNode>) -> RenderNode {
    RenderNode::Element {
        tag: "div",
        attrs: vec![("class", "zen-library-group".to_string())],
        children,
    }
}

fn text_of(node: &RenderNode) -> String {
    match node {
        RenderNode::Text(s) => s.clone(),
        RenderNode::Element { children, .. } => {
            if children.len() == 1 {
                text_of(&children[0])
            } else {
                String::new()
            }
        }
    }
}

#[test]
fn branch_null_state() {
    // IT1/IT2 (probe — branch: the falsy guard): None → None (the JS
    // `!this.visits` → null). NO leg fires.
    let rec = Rec::new();
    assert_eq!(rec.run(None), None);
    assert_eq!(rec.empty_calls.get(), 0);
    assert!(rec.hdr_keys.borrow().is_empty());
    assert!(rec.visits_lists.borrow().is_empty());
}

#[test]
fn branch_flat_empty() {
    // IT3 (probe — branch: the Array length guard): [] → One(EMPTY-
    // MARKER); render_empty fires EXACTLY once; render_visits zero.
    let rec = Rec::new();
    let out = rec.run(Some(&RenderVisits::Flat(vec![])));
    assert_eq!(out, Some(RenderItemsContent::One(empty_marker())));
    assert_eq!(rec.empty_calls.get(), 1);
    assert!(rec.visits_lists.borrow().is_empty());
}

#[test]
fn branch_flat_nonempty() {
    // IT4 (probe — branch: the Array shape): [v1, v2] → One(div.zen-
    // library-group) with the FLATTENED renderVisits children; the leg
    // receives the EXACT list (the recorded guids = the input).
    let rec = Rec::new();
    let list = vec![vkey("a", 1), vkey("b", 2)];
    let out = rec.run(Some(&RenderVisits::Flat(list.clone())));
    assert_eq!(
        out,
        Some(RenderItemsContent::One(group_div(vec![
            RenderNode::Element {
                tag: "span",
                attrs: vec![],
                children: vec![RenderNode::Text("V:a".to_string())],
            },
            RenderNode::Element {
                tag: "span",
                attrs: vec![],
                children: vec![RenderNode::Text("V:b".to_string())],
            },
        ])))
    );
    assert_eq!(rec.empty_calls.get(), 0);
    let expected: Vec<Vec<String>> = vec![vec!["a".to_string(), "b".to_string()]];
    assert_eq!(*rec.visits_lists.borrow(), expected);
}

#[test]
fn branch_grouped_empty() {
    // IT5 (probe — branch: the Map size guard): Grouped([]) — size 0 →
    // One(EMPTY-MARKER); render_empty fires EXACTLY once.
    let rec = Rec::new();
    let out = rec.run(Some(&RenderVisits::Grouped(vec![])));
    assert_eq!(out, Some(RenderItemsContent::One(empty_marker())));
    assert_eq!(rec.empty_calls.get(), 1);
    assert!(rec.hdr_keys.borrow().is_empty());
}

#[test]
fn branch_grouped_repeat() {
    // IT6 (probe — branch: the repeat): one group [d1 → [x]] → Many
    // with ONE div: children = [HDR:d1, V:x] (header FIRST, the visits
    // flattened after it).
    let rec = Rec::new();
    let out = rec.run(Some(&RenderVisits::Grouped(vec![(
        day_key(1),
        vec![vkey("x", 10)],
    )])));
    match out {
        Some(RenderItemsContent::Many(nodes)) => {
            assert_eq!(nodes.len(), 1);
            match &nodes[0] {
                RenderNode::Element { children, .. } => {
                    assert_eq!(children.len(), 2);
                    assert_eq!(text_of(&children[0]), "HDR:D1");
                    assert_eq!(text_of(&children[1]), "V:x");
                }
                RenderNode::Text(_) => panic!("element expected"),
            }
        }
        _ => panic!("Many expected"),
    }
    assert_eq!(rec.empty_calls.get(), 0);
}

#[test]
fn branch_grouped_insertion_order() {
    // IT7 (probe — branch: the repeat order): TWO groups → Many with
    // the divs in INSERTION order (the JS Map semantics).
    let rec = Rec::new();
    let out = rec.run(Some(&RenderVisits::Grouped(vec![
        (day_key(1), vec![vkey("x", 10)]),
        (site_key("s"), vec![]),
    ])));
    match out {
        Some(RenderItemsContent::Many(nodes)) => {
            assert_eq!(nodes.len(), 2);
            assert_eq!(text_of(&node_child(&nodes[0], 0)), "HDR:D1");
            assert_eq!(text_of(&node_child(&nodes[1], 0)), "HDR:S:s");
        }
        _ => panic!("Many expected"),
    }
    assert_eq!(
        *rec.hdr_keys.borrow(),
        vec!["D1".to_string(), "S:s".to_string()]
    );
}

#[test]
fn branch_size_quirk() {
    // IT8 (probe — the QUIRK): a Map with ONE entry whose group is
    // EMPTY — .size counts ENTRIES (1, TRUTHY) → the repeat branch
    // runs (NOT render_empty); the div carries the header + ZERO
    // visit children.
    let rec = Rec::new();
    let out = rec.run(Some(&RenderVisits::Grouped(vec![(day_key(1), vec![])])));
    match out {
        Some(RenderItemsContent::Many(nodes)) => {
            assert_eq!(nodes.len(), 1);
            assert_eq!(node_children(&nodes[0]).len(), 1);
        }
        _ => panic!("Many expected"),
    }
    assert_eq!(rec.empty_calls.get(), 0);
    let expected: Vec<Vec<String>> = vec![Vec::new()];
    assert_eq!(*rec.visits_lists.borrow(), expected);
}

#[test]
fn unit_whitespace_rule() {
    // IT9 (probe — the B343 whitespace rule): the « » between
    // ${header} and ${visits} is NOT a child — children = [header,
    // ...visits] EXACTLY (3 visits → 4 children, no Text nodes).
    let rec = Rec::new();
    let out = rec.run(Some(&RenderVisits::Grouped(vec![(
        site_key("k"),
        vec![vkey("v1", 1), vkey("v2", 2), vkey("v3", 3)],
    )])));
    match out {
        Some(RenderItemsContent::Many(nodes)) => {
            let children = node_children(&nodes[0]);
            assert_eq!(children.len(), 4);
            assert_eq!(text_of(&children[0]), "HDR:S:k");
            for (i, child) in children.iter().enumerate().skip(1) {
                assert_eq!(text_of(child), format!("V:v{i}"));
            }
        }
        _ => panic!("Many expected"),
    }
}

#[test]
fn unit_leg_lists_exact() {
    // IT10 (probe): the render_visits leg receives each group list
    // EXACTLY (the recorded guid sequences = the group contents, in
    // order — the identity analogue for the owned carrier).
    let rec = Rec::new();
    let out = rec.run(Some(&RenderVisits::Grouped(vec![
        (day_key(1), vec![vkey("x", 1)]),
        (day_key(2), vec![vkey("y", 2), vkey("z", 3)]),
    ])));
    assert!(matches!(out, Some(RenderItemsContent::Many(_))));
    let expected: Vec<Vec<String>> = vec![
        vec!["x".to_string()],
        vec!["y".to_string(), "z".to_string()],
    ];
    assert_eq!(*rec.visits_lists.borrow(), expected);
}

#[test]
fn unit_leg_order() {
    // IT11 (probe): the leg call ORDER — renderGroupHeader per group
    // (insertion order); render_empty NOT called (the non-empty Map).
    let rec = Rec::new();
    let out = rec.run(Some(&RenderVisits::Grouped(vec![
        (site_key("k1"), vec![vkey("x", 1)]),
        (site_key("k2"), vec![vkey("y", 2)]),
    ])));
    assert!(matches!(out, Some(RenderItemsContent::Many(_))));
    assert_eq!(
        *rec.hdr_keys.borrow(),
        vec!["S:k1".to_string(), "S:k2".to_string()]
    );
    assert_eq!(rec.empty_calls.get(), 0);
}

#[test]
fn unit_x1000_determinism() {
    // IT12 (probe): deterministic per shape class over 1000 inputs —
    // the five shapes (null/empty-array/flat/one-group-map/empty-map)
    // yield equal results for equal inputs.
    for i in 0..1000i64 {
        let shape = match i % 5 {
            0 => None,
            1 => Some(RenderVisits::Flat(vec![])),
            2 => Some(RenderVisits::Flat(vec![vkey("a", i)])),
            3 => Some(RenderVisits::Grouped(vec![(
                day_key(i),
                vec![vkey("x", i)],
            )])),
            _ => Some(RenderVisits::Grouped(vec![])),
        };
        let rec1 = Rec::new();
        let rec2 = Rec::new();
        assert_eq!(rec1.run(shape.as_ref()), rec2.run(shape.as_ref()), "i {i}");
        assert_eq!(rec1.empty_calls.get(), rec2.empty_calls.get());
    }
}

fn node_children(node: &RenderNode) -> Vec<RenderNode> {
    match node {
        RenderNode::Element { children, .. } => children.clone(),
        RenderNode::Text(_) => vec![],
    }
}

fn node_child(node: &RenderNode, index: usize) -> RenderNode {
    let children = node_children(node);
    children
        .get(index)
        .cloned()
        .unwrap_or_else(|| RenderNode::Text(String::new()))
}
