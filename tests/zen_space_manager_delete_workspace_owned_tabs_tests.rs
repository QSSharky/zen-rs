// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `#deleteWorkspaceOwnedTabs()` —
// `src/zen/spaces/ZenSpaceManager.mjs:1765-1775` (Q2714): the
// workspace-owned tab filter + the removeTabs call. Pins from
// probe b312_probe.js (22/22 — Node v24 host-language
// reimplementation; NOT original-code runs). Attribute-name
// literals live IN the port (the B115 selector-template precedent);
// the removeTabs options literal is host-side.
use rewritten_rust::zen::spaces::delete_workspace_owned_tabs;
use std::cell::RefCell;

/// Tab model for the seams: (workspace-id, essential, empty-tab,
/// group) keyed by the u64 handle.
struct TabSpec {
    ws_id: Option<String>,
    essential: bool,
    empty_tab: bool,
    group: bool,
}

impl TabSpec {
    fn new(ws_id: Option<&str>) -> Self {
        Self {
            ws_id: ws_id.map(String::from),
            essential: false,
            empty_tab: false,
            group: false,
        }
    }
    fn with_essential(mut self) -> Self {
        self.essential = true;
        self
    }
    fn with_empty(mut self) -> Self {
        self.empty_tab = true;
        self
    }
    fn with_group(mut self) -> Self {
        self.group = true;
        self
    }
}

type Specs = std::collections::HashMap<u64, TabSpec>;

fn get_attribute<'a>(seeds: &'a Specs) -> impl Fn(u64, &str) -> Option<String> + 'a {
    move |tab: u64, name: &str| match name {
        "zen-workspace-id" => seeds.get(&tab).and_then(|t| t.ws_id.clone()),
        _ => None,
    }
}

fn has_attribute<'a>(seeds: &'a Specs) -> impl Fn(u64, &str) -> bool + 'a {
    move |tab: u64, name: &str| match name {
        "zen-essential" => seeds.get(&tab).map_or(false, |t| t.essential),
        "zen-empty-tab" => seeds.get(&tab).map_or(false, |t| t.empty_tab),
        _ => false,
    }
}

fn has_group<'a>(seeds: &'a Specs) -> impl Fn(u64) -> bool + 'a {
    move |tab: u64| seeds.get(&tab).map_or(false, |t| t.group)
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_basic_filter() {
    // P1: three tabs, one matches all operands — only it rides.
    let mut seeds = Specs::new();
    seeds.insert(1, TabSpec::new(Some("u1")));
    seeds.insert(2, TabSpec::new(Some("u2")));
    seeds.insert(3, TabSpec::new(Some("u1")).with_essential());
    let removed = RefCell::new(Vec::<u64>::new());
    delete_workspace_owned_tabs(
        &[1, 2, 3],
        "u1",
        get_attribute(&seeds),
        has_attribute(&seeds),
        has_group(&seeds),
        |tabs: &[u64]| {
            removed.borrow_mut().extend_from_slice(tabs);
        },
    );
    assert_eq!(removed.borrow().as_slice(), [1]);
}

#[test]
fn unit_workspace_mismatch_skips_further_reads() {
    // P2: the `&&` chain short-circuits — a workspace mismatch
    // skips BOTH hasAttribute reads AND the group read.
    let mut seeds = Specs::new();
    seeds.insert(
        1,
        TabSpec::new(Some("u2"))
            .with_essential()
            .with_empty()
            .with_group(),
    );
    let essential_calls = RefCell::new(0usize);
    let empty_calls = RefCell::new(0usize);
    let group_calls = RefCell::new(0usize);
    delete_workspace_owned_tabs(
        &[1],
        "u1",
        |t: u64, n: &str| match n {
            "zen-workspace-id" => seeds.get(&t).and_then(|s| s.ws_id.clone()),
            _ => None,
        },
        |t: u64, n: &str| {
            if n == "zen-essential" {
                *essential_calls.borrow_mut() += 1;
            }
            if n == "zen-empty-tab" {
                *empty_calls.borrow_mut() += 1;
            }
            seeds.get(&t).map_or(false, |s| {
                (n == "zen-essential" && s.essential) || (n == "zen-empty-tab" && s.empty_tab)
            })
        },
        |_t: u64| {
            *group_calls.borrow_mut() += 1;
            true
        },
        |_tabs: &[u64]| {},
    );
    assert_eq!(*essential_calls.borrow(), 0);
    assert_eq!(*empty_calls.borrow(), 0);
    assert_eq!(*group_calls.borrow(), 0);
}

#[test]
fn unit_null_ws_id_never_matches() {
    // P3: `===` STRICT — a null attribute value NEVER equals the
    // string id; the essential read is skipped (cond1 false).
    let mut seeds = Specs::new();
    seeds.insert(1, TabSpec::new(None));
    let essential_calls = RefCell::new(0usize);
    let removed = RefCell::new(Vec::<u64>::new());
    delete_workspace_owned_tabs(
        &[1],
        "u1",
        get_attribute(&seeds),
        |_t: u64, _n: &str| {
            *essential_calls.borrow_mut() += 1;
            false
        },
        has_group(&seeds),
        |tabs: &[u64]| {
            removed.borrow_mut().extend_from_slice(tabs);
        },
    );
    assert_eq!(removed.borrow().as_slice(), [] as [u64; 0]);
    assert_eq!(*essential_calls.borrow(), 0);
}

#[test]
fn unit_essential_skip_skips_cond3() {
    // P4: the essential skip (cond2 false) — cond3 is never
    // evaluated: the empty-tab read and the group read skip.
    let mut seeds = Specs::new();
    seeds.insert(1, TabSpec::new(Some("u1")).with_essential());
    let group_calls = RefCell::new(0usize);
    let removed = RefCell::new(Vec::<u64>::new());
    delete_workspace_owned_tabs(
        &[1],
        "u1",
        get_attribute(&seeds),
        |t: u64, n: &str| match n {
            "zen-essential" => seeds.get(&t).map_or(false, |s| s.essential),
            _ => false,
        },
        |_t: u64| {
            *group_calls.borrow_mut() += 1;
            true
        },
        |tabs: &[u64]| {
            removed.borrow_mut().extend_from_slice(tabs);
        },
    );
    assert_eq!(removed.borrow().as_slice(), [] as [u64; 0]);
    assert_eq!(*group_calls.borrow(), 0);
}

#[test]
fn unit_empty_tab_without_group_excluded() {
    // P5: empty tab WITHOUT a group — cond3 `true && !false` =
    // true -> `!true` = false — EXCLUDED.
    let mut seeds = Specs::new();
    seeds.insert(1, TabSpec::new(Some("u1")).with_empty());
    let removed = RefCell::new(Vec::<u64>::new());
    delete_workspace_owned_tabs(
        &[1],
        "u1",
        get_attribute(&seeds),
        has_attribute(&seeds),
        has_group(&seeds),
        |tabs: &[u64]| {
            removed.borrow_mut().extend_from_slice(tabs);
        },
    );
    assert_eq!(removed.borrow().as_slice(), [] as [u64; 0]);
}

#[test]
fn unit_empty_tab_with_group_kept() {
    // P6: empty tab WITH a group — cond3 `true && !true` = false
    // -> KEPT.
    let mut seeds = Specs::new();
    seeds.insert(1, TabSpec::new(Some("u1")).with_empty().with_group());
    let removed = RefCell::new(Vec::<u64>::new());
    delete_workspace_owned_tabs(
        &[1],
        "u1",
        get_attribute(&seeds),
        has_attribute(&seeds),
        has_group(&seeds),
        |tabs: &[u64]| {
            removed.borrow_mut().extend_from_slice(tabs);
        },
    );
    assert_eq!(removed.borrow().as_slice(), [1]);
}

#[test]
fn unit_non_empty_never_reads_group() {
    // P7: a non-empty tab never reaches the group read (the
    // cond3 first operand short-circuits).
    let mut seeds = Specs::new();
    seeds.insert(1, TabSpec::new(Some("u1")));
    let group_calls = RefCell::new(0usize);
    let removed = RefCell::new(Vec::<u64>::new());
    delete_workspace_owned_tabs(
        &[1],
        "u1",
        get_attribute(&seeds),
        has_attribute(&seeds),
        |_t: u64| {
            *group_calls.borrow_mut() += 1;
            false
        },
        |tabs: &[u64]| {
            removed.borrow_mut().extend_from_slice(tabs);
        },
    );
    assert_eq!(removed.borrow().as_slice(), [1]);
    assert_eq!(*group_calls.borrow(), 0);
}

#[test]
fn unit_collection_order() {
    // P8/P14: the collection order = the iteration order; all
    // matches ride in order.
    let mut seeds = Specs::new();
    seeds.insert(1, TabSpec::new(Some("u1")));
    seeds.insert(2, TabSpec::new(Some("u2")));
    seeds.insert(3, TabSpec::new(Some("u1")));
    seeds.insert(4, TabSpec::new(Some("u1")));
    let removed = RefCell::new(Vec::<u64>::new());
    delete_workspace_owned_tabs(
        &[1, 2, 3, 4],
        "u1",
        get_attribute(&seeds),
        has_attribute(&seeds),
        has_group(&seeds),
        |tabs: &[u64]| {
            removed.borrow_mut().extend_from_slice(tabs);
        },
    );
    assert_eq!(removed.borrow().as_slice(), [1, 3, 4]);
}

#[test]
fn unit_remove_called_once_on_empty_result() {
    // P9: removeTabs is called EXACTLY ONCE even for an EMPTY
    // filtered list (unconditional call).
    let mut seeds = Specs::new();
    seeds.insert(1, TabSpec::new(Some("u2")));
    let calls = RefCell::new(0usize);
    let removed = RefCell::new(Vec::<u64>::new());
    delete_workspace_owned_tabs(
        &[1],
        "u1",
        get_attribute(&seeds),
        has_attribute(&seeds),
        has_group(&seeds),
        |tabs: &[u64]| {
            *calls.borrow_mut() += 1;
            removed.borrow_mut().extend_from_slice(tabs);
        },
    );
    assert_eq!(*calls.borrow(), 1);
    assert_eq!(removed.borrow().len(), 0);
}

#[test]
fn unit_empty_input_one_call() {
    // P15: the empty input yields ONE removeTabs call with an
    // empty slice.
    let calls = RefCell::new(0usize);
    delete_workspace_owned_tabs(
        &[],
        "u1",
        |_: u64, _: &str| None,
        |_: u64, _: &str| false,
        |_: u64| false,
        |tabs: &[u64]| {
            *calls.borrow_mut() += 1;
            assert!(tabs.is_empty());
        },
    );
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn unit_falsy_workspace_id_no_guard() {
    // P13: the empty workspace id rides WITHOUT any guard — a tab
    // with an empty ws-id matches.
    let mut seeds = Specs::new();
    seeds.insert(1, TabSpec::new(Some("")));
    let removed = RefCell::new(Vec::<u64>::new());
    delete_workspace_owned_tabs(
        &[1],
        "",
        get_attribute(&seeds),
        has_attribute(&seeds),
        has_group(&seeds),
        |tabs: &[u64]| {
            removed.borrow_mut().extend_from_slice(tabs);
        },
    );
    assert_eq!(removed.borrow().as_slice(), [1]);
}

#[test]
fn unit_purity_x1000() {
    // P12: the filter is PURE — 1000 identical runs, same result.
    let mut seeds = Specs::new();
    seeds.insert(1, TabSpec::new(Some("u1")));
    seeds.insert(2, TabSpec::new(Some("u2")));
    for _ in 0..1000 {
        let removed = RefCell::new(Vec::<u64>::new());
        delete_workspace_owned_tabs(
            &[1, 2],
            "u1",
            get_attribute(&seeds),
            has_attribute(&seeds),
            has_group(&seeds),
            |tabs: &[u64]| {
                removed.borrow_mut().extend_from_slice(tabs);
            },
        );
        assert_eq!(removed.borrow().as_slice(), [1]);
    }
}
