// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#serializeItems(children, { pinned })`
// — `src/zen/share/ZenShareManager.mjs:194` (Q2313 — size 38 —
// PRIVATE): the three-branch dispatch (tab/folder/tab-group) + the
// skip-attribute chain + the split-view ternary + the member-tab
// fallback loop. Citation: ZenShareManager.mjs:194 — the queue row
// Q2313 (own line, exact, no range). Pins from probe b332_probe.js
// S1-S15 (Node host-language reimplementation; NOT original-code
// runs). The S15 unmatched-child case is TYPE-LEVEL: the Rust enum
// makes it unrepresentable (the host does not pass such children).
use rewritten_rust::zen::share::{
    serialize_items, SerializeItemsInput, SerializedFolder, SerializedSplitGroup, SerializedTab,
    ShareItem,
};
use std::cell::RefCell;
use std::rc::Rc;

struct Env {
    tab_calls: Vec<(u64, bool)>,
    folder_calls: Vec<u64>,
    split_calls: Vec<u64>,
    queries: Vec<(u64, String)>,
    attrs: Vec<(u64, &'static str)>,
    tab_results: Vec<(u64, Option<SerializedTab>)>,
    split_results: Vec<(u64, Option<SerializedSplitGroup>)>,
    group_tabs: Vec<(u64, Vec<u64>)>,
}

impl Env {
    fn new() -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Env {
            tab_calls: Vec::new(),
            folder_calls: Vec::new(),
            split_calls: Vec::new(),
            queries: Vec::new(),
            attrs: Vec::new(),
            tab_results: Vec::new(),
            split_results: Vec::new(),
            group_tabs: Vec::new(),
        }))
    }
    fn has_attribute(&mut self, h: u64, attr: &str) -> bool {
        self.queries.push((h, attr.to_string()));
        self.attrs.iter().any(|(a, b)| *a == h && *b == attr)
    }
    fn serialize_tab(&mut self, h: u64, pinned: bool) -> Option<SerializedTab> {
        self.tab_calls.push((h, pinned));
        // the default result mirrors the probe mock: Some(tab) unless
        // overridden with None
        if let Some((_, result)) = self.tab_results.iter().find(|(x, _)| *x == h) {
            return result.clone();
        }
        Some(SerializedTab {
            kind: "tab",
            url: format!("u{h}"),
            label: None,
            image: None,
            is_pinned: false,
        })
    }
    fn serialize_folder(&mut self, h: u64) -> SerializedFolder {
        self.folder_calls.push(h);
        SerializedFolder {
            kind: "folder",
            name: format!("F{h}"),
            items: Vec::new(),
        }
    }
    fn serialize_split_group(&mut self, h: u64) -> Option<SerializedSplitGroup> {
        self.split_calls.push(h);
        if let Some((_, result)) = self.split_results.iter().find(|(x, _)| *x == h) {
            return result.clone();
        }
        Some(SerializedSplitGroup {
            kind: "splitView",
            tabs: Vec::new(),
        })
    }
    fn group_tabs(&mut self, h: u64) -> Vec<u64> {
        self.group_tabs
            .iter()
            .find(|(x, _)| *x == h)
            .map(|(_, t)| t.clone())
            .unwrap_or_default()
    }
}

// The builder helpers are FREE functions (an Rc<RefCell<Env>> is not
// a valid `self` receiver — E0307).
fn with_attr(env: Rc<RefCell<Env>>, h: u64, attr: &'static str) -> Rc<RefCell<Env>> {
    env.borrow_mut().attrs.push((h, attr));
    env
}

fn with_tab_result(
    env: Rc<RefCell<Env>>,
    h: u64,
    result: Option<SerializedTab>,
) -> Rc<RefCell<Env>> {
    env.borrow_mut().tab_results.push((h, result));
    env
}

fn with_split_result(
    env: Rc<RefCell<Env>>,
    h: u64,
    result: Option<SerializedSplitGroup>,
) -> Rc<RefCell<Env>> {
    env.borrow_mut().split_results.push((h, result));
    env
}

fn with_group_tabs(env: Rc<RefCell<Env>>, h: u64, tabs: Vec<u64>) -> Rc<RefCell<Env>> {
    env.borrow_mut().group_tabs.push((h, tabs));
    env
}

// The seams share ONE RefCell env (lesson 80: independent capture
// legs — the five FnMut closures each borrow the shared recorder).
fn run(env: &Rc<RefCell<Env>>, children: Vec<SerializeItemsInput>, pinned: bool) -> Vec<ShareItem> {
    let e1 = Rc::clone(env);
    let e2 = Rc::clone(env);
    let e3 = Rc::clone(env);
    let e4 = Rc::clone(env);
    let e5 = Rc::clone(env);
    serialize_items(
        children,
        pinned,
        move |h, a| e1.borrow_mut().has_attribute(h, a),
        move |h, p| e2.borrow_mut().serialize_tab(h, p),
        move |h| e3.borrow_mut().serialize_folder(h),
        move |h| e4.borrow_mut().serialize_split_group(h),
        move |h| e5.borrow_mut().group_tabs(h),
    )
}

// S1: empty list → empty result, no seam calls.
#[test]
fn items_empty_list() {
    let env = Env::new();
    let out = run(&env, Vec::new(), false);
    assert!(out.is_empty());
    let e = env.borrow();
    assert!(e.tab_calls.is_empty() && e.folder_calls.is_empty() && e.split_calls.is_empty());
}

// S2: tab → serialize_tab called with (handle, pinned), result pushed.
#[test]
fn items_tab_pushed() {
    let env = Env::new();
    let out = run(&env, vec![SerializeItemsInput::Tab(7)], false);
    assert_eq!(out.len(), 1);
    assert!(matches!(&out[0], ShareItem::Tab(t) if t.url == "u7"));
    assert_eq!(env.borrow().tab_calls, vec![(7, false)]);
}

// S3: zen-empty-tab → skipped, serialize_tab NEVER called (leg).
#[test]
fn items_empty_tab_skipped() {
    let env = with_attr(Env::new(), 1, "zen-empty-tab");
    let out = run(&env, vec![SerializeItemsInput::Tab(1)], false);
    assert!(out.is_empty());
    assert!(env.borrow().tab_calls.is_empty());
}

// S4: zen-glance-tab → skipped.
#[test]
fn items_glance_tab_skipped() {
    let env = with_attr(Env::new(), 2, "zen-glance-tab");
    let out = run(&env, vec![SerializeItemsInput::Tab(2)], false);
    assert!(out.is_empty());
    assert!(env.borrow().tab_calls.is_empty());
}

// S5: BOTH attrs → the || SHORT-CIRCUITS: zen-glance-tab never
// queried (query-sequence witness).
#[test]
fn items_skip_attrs_short_circuit() {
    let env = with_attr(
        with_attr(Env::new(), 3, "zen-empty-tab"),
        3,
        "zen-glance-tab",
    );
    let out = run(&env, vec![SerializeItemsInput::Tab(3)], false);
    assert!(out.is_empty());
    // the FIRST query short-circuited the second
    let q = env.borrow().queries.clone();
    assert_eq!(q.len(), 1);
    assert_eq!(q[0].0, 3);
    assert_eq!(q[0].1, "zen-empty-tab");
}

// S6: serialize_tab → None → NOT pushed (truthiness guard).
#[test]
fn items_tab_null_not_pushed() {
    let env = with_tab_result(Env::new(), 4, None);
    let out = run(&env, vec![SerializeItemsInput::Tab(4)], false);
    assert!(out.is_empty());
    assert_eq!(env.borrow().tab_calls.len(), 1);
}

// S7: folder → pushed UNCONDITIONALLY (no truthiness guard).
#[test]
fn items_folder_pushed_unconditional() {
    let env = Env::new();
    let out = run(&env, vec![SerializeItemsInput::Folder(5)], false);
    assert_eq!(out.len(), 1);
    assert!(matches!(&out[0], ShareItem::Folder(f) if f.name == "F5"));
    assert_eq!(env.borrow().folder_calls, vec![5]);
}

// S8: split group (attr) → split Some pushes + CONTINUE — member
// tabs never serialize (leg witness).
#[test]
fn items_split_group_pushes_and_continues() {
    let env = with_group_tabs(
        with_attr(Env::new(), 6, "split-view-group"),
        6,
        vec![61, 62],
    );
    let out = run(&env, vec![SerializeItemsInput::TabGroup(6)], false);
    assert_eq!(out.len(), 1);
    assert!(matches!(&out[0], ShareItem::SplitView(_)));
    assert_eq!(env.borrow().split_calls, vec![6]);
    assert!(env.borrow().tab_calls.is_empty());
}

// S9: split attr present but the split result is None (degenerate)
// → FALL-THROUGH to the member tabs (:218 comment).
#[test]
fn items_degenerate_split_falls_through() {
    let env = with_group_tabs(
        with_split_result(with_attr(Env::new(), 7, "split-view-group"), 7, None),
        7,
        vec![71, 72],
    );
    let out = run(&env, vec![SerializeItemsInput::TabGroup(7)], false);
    assert_eq!(out.len(), 2);
    let e = env.borrow();
    assert_eq!(e.split_calls, vec![7]);
    assert_eq!(e.tab_calls, vec![(71, false), (72, false)]);
}

// S10: plain group (no split attr) → the split seam NOT called,
// members processed.
#[test]
fn items_plain_group_members() {
    let env = with_group_tabs(Env::new(), 8, vec![81, 82]);
    let out = run(&env, vec![SerializeItemsInput::TabGroup(8)], false);
    assert_eq!(out.len(), 2);
    let e = env.borrow();
    assert!(e.split_calls.is_empty());
    assert_eq!(e.tab_calls.len(), 2);
}

// S11: member with zen-empty-tab → skipped in the member loop
// (the member loop skips ONLY zen-empty-tab).
#[test]
fn items_member_empty_tab_skipped() {
    let env = with_group_tabs(with_attr(Env::new(), 91, "zen-empty-tab"), 9, vec![91, 92]);
    let out = run(&env, vec![SerializeItemsInput::TabGroup(9)], false);
    assert_eq!(out.len(), 1);
    assert_eq!(env.borrow().tab_calls, vec![(92, false)]);
}

// S12: member with a null serialize result → not pushed.
#[test]
fn items_member_null_dropped() {
    let env = with_group_tabs(with_tab_result(Env::new(), 101, None), 10, vec![101, 102]);
    let out = run(&env, vec![SerializeItemsInput::TabGroup(10)], false);
    assert_eq!(out.len(), 1);
    assert!(matches!(&out[0], ShareItem::Tab(t) if t.url == "u102"));
}

// S13: the branch order is preserved across the whole list.
#[test]
fn items_order_preserved() {
    let env = with_attr(Env::new(), 3, "split-view-group");
    let out = run(
        &env,
        vec![
            SerializeItemsInput::Tab(1),
            SerializeItemsInput::Folder(2),
            SerializeItemsInput::TabGroup(3),
        ],
        false,
    );
    assert_eq!(out.len(), 3);
    assert!(matches!(out[0], ShareItem::Tab(_)));
    assert!(matches!(out[1], ShareItem::Folder(_)));
    assert!(matches!(out[2], ShareItem::SplitView(_)));
}

// S14: pinned propagates to BOTH serialize_tab call sites (the tab
// branch AND the member loop).
#[test]
fn items_pinned_propagates_both_sites() {
    let env = with_group_tabs(Env::new(), 4, vec![41]);
    run(
        &env,
        vec![
            SerializeItemsInput::Tab(40),
            SerializeItemsInput::TabGroup(4),
        ],
        true,
    );
    assert_eq!(env.borrow().tab_calls, vec![(40, true), (41, true)]);
}

// S16: an empty group → the member loop runs over nothing (the
// group_tabs seam still fires exactly once).
#[test]
fn items_empty_group() {
    let env = Env::new();
    let out = run(&env, vec![SerializeItemsInput::TabGroup(5)], false);
    assert!(out.is_empty());
    assert_eq!(env.borrow().tab_calls.len(), 0);
    // the split seam did NOT fire (no attr); the member loop read
    // the (empty) tabs list — no panics, empty output
}
