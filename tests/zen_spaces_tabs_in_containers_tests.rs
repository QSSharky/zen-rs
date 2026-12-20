// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `tabs_in_containers` —
// zen/spaces/manager_getters.rs (B405); original
// src/zen/spaces/ZenSpaceManager.mjs:3522-3536 (Q2780). Pins from
// probe b405_probe.js 53/53 (TC1-TC10; Node v24 host-language
// reimplementation; NOT original-code runs). The container-major
// nested walk; the group legs walk WITHOUT an isTab re-check (TC2);
// the push seam (the Q2781 NS delegate) sees the GROWING list.
// QUIRKS (recorded, NOT fixed): the None container slots throw in
// JS (host supplies real containers — the Q2710 doc quirk 1).
use rewritten_rust::zen::spaces::{tabs_in_containers, TabsInContainersChild, WorkspaceTabFacts};
use std::cell::RefCell;

fn facts(id: u64) -> WorkspaceTabFacts {
    WorkspaceTabFacts {
        id,
        zen_workspace_id: None,
        visible: true,
        pinned: false,
    }
}

fn tab_child(id: u64) -> TabsInContainersChild {
    TabsInContainersChild {
        element: facts(id),
        is_tab: true,
        is_tab_group: false,
        group_tabs: vec![],
    }
}

fn group_child(id: u64, group_tabs: Vec<u64>) -> TabsInContainersChild {
    TabsInContainersChild {
        element: facts(id),
        is_tab: false,
        is_tab_group: true,
        group_tabs: group_tabs.into_iter().map(facts).collect(),
    }
}

fn other_child(id: u64) -> TabsInContainersChild {
    TabsInContainersChild {
        element: facts(id),
        is_tab: false,
        is_tab_group: false,
        group_tabs: vec![],
    }
}

type Log = RefCell<Vec<(usize, u64)>>;

fn run(containers: &[Vec<TabsInContainersChild>], log: &Log) -> Vec<u64> {
    tabs_in_containers(containers, |tabs, child| {
        log.borrow_mut().push((tabs.len(), child.id));
        tabs.push(child.clone());
    })
    .into_iter()
    .map(|facts| facts.id)
    .collect()
}

#[test]
fn unit_tab_child_pushed() {
    // TC1: a tab child → the push seam fires with the element.
    let log = Log::new(Vec::new());
    let result = run(&[vec![tab_child(1)]], &log);
    assert_eq!(result, vec![1]);
    assert_eq!(*log.borrow(), vec![(0, 1)]);
}

#[test]
fn unit_group_child_tabs_pushed_without_recheck() {
    // TC2: a group child → each tab.tabs pushed DIRECTLY (NO isTab
    // re-check per group tab — the JS walks tab.tabs as-is).
    let log = Log::new(Vec::new());
    let result = run(&[vec![group_child(10, vec![11, 12])]], &log);
    assert_eq!(result, vec![11, 12]);
    assert_eq!(*log.borrow(), vec![(0, 11), (1, 12)]);
}

#[test]
fn unit_neither_predicate_skipped() {
    // TC3: neither tab nor group → SKIPPED (both predicates false).
    let log = Log::new(Vec::new());
    let result = run(&[vec![other_child(5)]], &log);
    assert!(result.is_empty());
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_container_major_order() {
    // TC4: the container-major walk — containers in order, children
    // in order.
    let log = Log::new(Vec::new());
    let result = run(
        &[vec![tab_child(1)], vec![tab_child(2), tab_child(3)]],
        &log,
    );
    assert_eq!(result, vec![1, 2, 3]);
}

#[test]
fn unit_empty_containers_empty_result() {
    // TC5: empty containers → [].
    let log = Log::new(Vec::new());
    let result = run(&[], &log);
    assert!(result.is_empty());
}

#[test]
fn unit_empty_children_empty_result() {
    // TC6: a container without children → [].
    let log = Log::new(Vec::new());
    let result = run(&[vec![]], &log);
    assert!(result.is_empty());
}

#[test]
fn unit_empty_group_nothing_pushed() {
    // TC7: a group with empty tabs → nothing.
    let log = Log::new(Vec::new());
    let result = run(&[vec![group_child(7, vec![])]], &log);
    assert!(result.is_empty());
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_mixed_containers() {
    // TC8: tab + group + other in ONE container — the walk order
    // holds (tab first, group second, other skipped).
    let log = Log::new(Vec::new());
    let result = run(
        &[vec![tab_child(1), group_child(2, vec![3]), other_child(4)]],
        &log,
    );
    assert_eq!(result, vec![1, 3]);
}

#[test]
fn unit_push_seam_sees_growing_list() {
    // TC9: the push seam observes the GROWING list (the length at
    // each push — 0 then 1).
    let log = Log::new(Vec::new());
    run(&[vec![tab_child(1), tab_child(2)]], &log);
    assert_eq!(*log.borrow(), vec![(0, 1), (1, 2)]);
}

#[test]
fn unit_result_is_new_array() {
    // TC10: the result is a NEW array (the content equals the walk
    // order — the identity is host-side, the port builds fresh).
    let containers = vec![vec![tab_child(1)]];
    let log = Log::new(Vec::new());
    let result = run(&containers, &log);
    assert_eq!(result, vec![1]);
    // The input structure is untouched (the port never mutates it).
    assert_eq!(containers[0][0].element.id, 1);
    assert!(containers[0][0].is_tab);
}

#[test]
fn unit_purity_repeated_calls_stable() {
    // Purity: two identical calls → identical results.
    let log1 = Log::new(Vec::new());
    let log2 = Log::new(Vec::new());
    let containers = vec![vec![tab_child(1), group_child(2, vec![3])]];
    let first = run(&containers, &log1);
    let second = run(&containers, &log2);
    assert_eq!(first, second);
    assert_eq!(*log1.borrow(), *log2.borrow());
}
