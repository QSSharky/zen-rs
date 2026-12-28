// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `_handle_tab_selection` —
// zen/spaces/manager_getters.rs (B272); original
// src/zen/spaces/ZenSpaceManager.mjs:2676-2728 (Q2748). Pins from
// probe b272_probe.js 55/55 (H1-H10; Node v24 host-language
// reimplementation; NOT original-code runs). The legs: the record leg
// (the old-workspace last-selected write via getTabOrGlanceParent),
// the show leg (the last-selected tab when _shouldShowTab accepts),
// the DEAD else-if condition (:2702 — !tabToSelect is always true in
// the else branch; recorded NOT fixed), the find leg (the first
// unpinned visible tab, the last-element fallback, the
// _shouldChangeToTab null gate with its :2713 short-circuit), the
// visually-selected write (:2719-2721) and the old-tab unselect
// write (:2724-2726). The tabs ride as opaque u64 handles; the
// containerTabId?.toString() STRING leg (:2681) stays IN the port;
// the ambient reads (gBrowser.selectedTab, lastSelectedWorkspaceTabs)
// are host-extracted values; the awaits are host-side (the
// sync-port convention B224/B228).
use rewritten_rust::zen::spaces::_handle_tab_selection;
use rewritten_rust::zen::spaces::Workspace;
use std::cell::RefCell;

fn ws(uuid: &str) -> Workspace {
    Workspace {
        uuid: uuid.to_string(),
        container_tab_id: 0,
    }
}

// The call configuration (the host-side input values).
struct Cfg {
    uuid: &'static str,
    cid: Option<i64>,
    on_init: bool,
    prev: &'static str,
    cur: Option<u64>,
    last: Option<u64>,
    vt: Vec<u64>,
    pinned: Vec<u64>,
    closing: Vec<u64>,
    show: bool,
    change: bool,
    empty: Option<u64>,
}

// The witnesses (every seam records its call arguments).
struct Wit {
    records: RefCell<Vec<(String, u64)>>,
    visually: RefCell<Vec<u64>>,
    selected: RefCell<Vec<(u64, bool)>>,
    glance_args: RefCell<Vec<Option<u64>>>,
    show_args: RefCell<Vec<(u64, String, Option<String>, usize)>>,
    change_args: RefCell<Vec<u64>>,
    visible_reads: RefCell<u32>,
}

impl Wit {
    fn new() -> Self {
        Self {
            records: RefCell::new(Vec::new()),
            visually: RefCell::new(Vec::new()),
            selected: RefCell::new(Vec::new()),
            glance_args: RefCell::new(Vec::new()),
            show_args: RefCell::new(Vec::new()),
            change_args: RefCell::new(Vec::new()),
            visible_reads: RefCell::new(0),
        }
    }
}

// One call through the full seam set. getTabOrGlanceParent returns the
// tab itself, or 0 for None (the probe mkH shape).
fn run(cfg: &Cfg, wit: &Wit, workspaces: &[Workspace]) -> Option<u64> {
    _handle_tab_selection(
        cfg.uuid,
        cfg.cid,
        cfg.on_init,
        cfg.prev,
        cfg.cur,
        cfg.last,
        workspaces,
        || {
            wit.visible_reads.replace_with(|v| *v + 1);
            cfg.vt.clone()
        },
        |t| cfg.pinned.contains(&t),
        |t| cfg.closing.contains(&t),
        |t, u, c, ws_slice| {
            wit.show_args.borrow_mut().push((
                t,
                u.to_string(),
                c.map(|s| s.to_string()),
                ws_slice.len(),
            ));
            cfg.show
        },
        cfg.empty,
        |t| {
            wit.change_args.borrow_mut().push(t);
            cfg.change
        },
        |t| {
            wit.glance_args.borrow_mut().push(t);
            t.unwrap_or(0)
        },
        |id, t| wit.records.borrow_mut().push((id.to_string(), t)),
        |t| wit.visually.borrow_mut().push(t),
        |t, v| wit.selected.borrow_mut().push((t, v)),
    )
}

// H1: the last-selected tab IS visible -> the show leg takes it; the
// record leg fires (the old id differs); the visually/selected writes
// follow; the find leg NEVER reads visibleTabs.
#[test]
fn h1_last_selected_visible_takes_the_show_leg() {
    let cfg = Cfg {
        uuid: "ws-b",
        cid: None,
        on_init: false,
        prev: "ws-a",
        cur: Some(7),
        last: Some(5),
        vt: vec![1, 2],
        pinned: vec![],
        closing: vec![],
        show: true,
        change: true,
        empty: Some(3),
    };
    let wit = Wit::new();
    let workspaces = [ws("ws-a"), ws("ws-b")];
    let out = run(&cfg, &wit, &workspaces);
    assert_eq!(out, Some(5));
    assert_eq!(&*wit.records.borrow(), &[("ws-a".to_string(), 7u64)][..]);
    assert_eq!(&*wit.glance_args.borrow(), &[Some(7u64)][..]);
    assert_eq!(
        &*wit.show_args.borrow(),
        &[(5, "ws-b".to_string(), None, 2usize)][..],
        "the seam receives the call shape (:2694-2699)"
    );
    assert_eq!(&*wit.visually.borrow(), &[5u64][..]);
    assert_eq!(&*wit.selected.borrow(), &[(7u64, false)][..]);
    assert_eq!(
        *wit.visible_reads.borrow(),
        0,
        "the show leg skips the find"
    );
    assert!(
        wit.change_args.borrow().is_empty(),
        "the show leg never reached the :2713 gate"
    );
}

// H2: the last selected NOT visible + !onInit -> the empty leg; the
// empty tab IS closing -> the find leg overrides (:2708).
#[test]
fn h2_invisible_last_falls_to_empty_then_closing_forces_find() {
    let cfg = Cfg {
        uuid: "ws-b",
        cid: None,
        on_init: false,
        prev: "ws-a",
        cur: Some(7),
        last: Some(5),
        vt: vec![1, 2],
        pinned: vec![],
        closing: vec![3],
        show: false,
        change: true,
        empty: Some(3),
    };
    let wit = Wit::new();
    let workspaces = [ws("ws-a")];
    let out = run(&cfg, &wit, &workspaces);
    assert_eq!(out, Some(1), "the find leg picked the first unpinned");
    assert_eq!(*wit.visible_reads.borrow(), 1);
    assert_eq!(&*wit.change_args.borrow(), &[1u64][..]);
    assert_eq!(&*wit.visually.borrow(), &[1u64][..]);
}

// H3: the last selected NOT visible + onInit -> the else-if FAILS
// (!onInit) -> tabToSelect stays null -> the find leg; NO visually
// write (onInit).
#[test]
fn h3_on_init_skips_the_empty_leg() {
    let cfg = Cfg {
        uuid: "ws-b",
        cid: None,
        on_init: true,
        prev: "ws-a",
        cur: Some(7),
        last: Some(5),
        vt: vec![1, 2],
        pinned: vec![],
        closing: vec![],
        show: false,
        change: true,
        empty: Some(3),
    };
    let wit = Wit::new();
    let workspaces = [ws("ws-a")];
    let out = run(&cfg, &wit, &workspaces);
    assert_eq!(out, Some(1), "the find leg runs from null");
    assert!(wit.visually.borrow().is_empty(), "onInit blocks the write");
    assert_eq!(&*wit.selected.borrow(), &[(7u64, false)][..]);
}

// H4: no last selected, !onInit, emptyTab null -> the find leg takes
// the FIRST unpinned visible tab.
#[test]
fn h4_no_last_no_empty_finds_first_unpinned() {
    let cfg = Cfg {
        uuid: "ws-b",
        cid: None,
        on_init: false,
        prev: "ws-a",
        cur: Some(7),
        last: None,
        vt: vec![1, 2],
        pinned: vec![1],
        closing: vec![],
        show: true,
        change: true,
        empty: None,
    };
    let wit = Wit::new();
    let workspaces = [ws("ws-a")];
    let out = run(&cfg, &wit, &workspaces);
    assert_eq!(out, Some(2), "tab 1 IS pinned -> tab 2");
    // The record leg fired with glance(Some(7)) -> 7 (the P2 None-leg
    // -> 0 is a DIFFERENT case).
    assert_eq!(&*wit.records.borrow(), &[("ws-a".to_string(), 7u64)][..]);
}

// H5: all visible tabs pinned + the list NON-empty -> the LAST
// element fallback (:2710-2711).
#[test]
fn h5_all_pinned_falls_back_to_the_last_visible() {
    let cfg = Cfg {
        uuid: "ws-b",
        cid: None,
        on_init: false,
        prev: "ws-a",
        cur: Some(7),
        last: None,
        vt: vec![1, 2],
        pinned: vec![1, 2],
        closing: vec![],
        show: true,
        change: true,
        empty: None,
    };
    let wit = Wit::new();
    let workspaces = [ws("ws-a")];
    let out = run(&cfg, &wit, &workspaces);
    assert_eq!(out, Some(2), "the last-element fallback");
}

// H6: all pinned + the list EMPTY -> the null leg; shouldChange is
// NOT called (the :2713 short-circuit witness — !tabToSelect first).
#[test]
fn h6_empty_visible_list_nulls_without_should_change() {
    let cfg = Cfg {
        uuid: "ws-b",
        cid: None,
        on_init: false,
        prev: "ws-a",
        cur: Some(7),
        last: None,
        vt: vec![],
        pinned: vec![],
        closing: vec![],
        show: true,
        change: true,
        empty: None,
    };
    let wit = Wit::new();
    let workspaces = [ws("ws-a")];
    let out = run(&cfg, &wit, &workspaces);
    assert_eq!(out, None);
    assert!(
        wit.change_args.borrow().is_empty(),
        "the short-circuit skips _shouldChangeToTab"
    );
    assert_eq!(*wit.visible_reads.borrow(), 1);
}

// H7: a found tab but _shouldChangeToTab false -> null (:2713-2715).
#[test]
fn h7_should_change_false_nulls_the_found_tab() {
    let cfg = Cfg {
        uuid: "ws-b",
        cid: None,
        on_init: false,
        prev: "ws-a",
        cur: Some(7),
        last: None,
        vt: vec![1],
        pinned: vec![],
        closing: vec![],
        show: true,
        change: false,
        empty: None,
    };
    let wit = Wit::new();
    let workspaces = [ws("ws-a")];
    let out = run(&cfg, &wit, &workspaces);
    assert_eq!(out, None);
    assert_eq!(&*wit.change_args.borrow(), &[1u64][..]);
}

// H8: the visually-selected write follows the result + !onInit; the
// selected write SKIPS when the result IS the current tab.
#[test]
fn h8_visually_selected_and_selected_write_rules() {
    let cfg_same = Cfg {
        uuid: "ws-b",
        cid: None,
        on_init: false,
        prev: "ws-a",
        cur: Some(5),
        last: Some(5),
        vt: vec![],
        pinned: vec![],
        closing: vec![],
        show: true,
        change: true,
        empty: None,
    };
    let wit = Wit::new();
    let out = run(&cfg_same, &wit, &[ws("ws-a")]);
    assert_eq!(out, Some(5));
    assert_eq!(&*wit.visually.borrow(), &[5u64][..], "the result write");
    assert!(
        wit.selected.borrow().is_empty(),
        "the result IS the current tab -> no unselect"
    );

    let cfg_init = Cfg {
        uuid: "ws-b",
        cid: None,
        on_init: true,
        prev: "ws-a",
        cur: Some(5),
        last: Some(5),
        vt: vec![],
        pinned: vec![],
        closing: vec![],
        show: true,
        change: true,
        empty: None,
    };
    let wit_init = Wit::new();
    run(&cfg_init, &wit_init, &[ws("ws-a")]);
    assert!(
        wit_init.visually.borrow().is_empty(),
        "onInit blocks the visually write"
    );
}

// H9: the selected-write patterns — same tab -> none; current NULL ->
// none; different -> write(false).
#[test]
fn h9_selected_write_patterns() {
    // (a) same -> no write (covered by H8a).
    // (b) current null -> no write; the record leg still fires with
    // glance(None) -> 0.
    let cfg_null = Cfg {
        uuid: "ws-b",
        cid: None,
        on_init: false,
        prev: "ws-a",
        cur: None,
        last: Some(5),
        vt: vec![],
        pinned: vec![],
        closing: vec![],
        show: true,
        change: true,
        empty: None,
    };
    let wit_null = Wit::new();
    let out_null = run(&cfg_null, &wit_null, &[ws("ws-a")]);
    assert_eq!(out_null, Some(5));
    assert!(
        wit_null.selected.borrow().is_empty(),
        "no current -> no write"
    );
    assert_eq!(&*wit_null.glance_args.borrow(), &[None][..]);
    assert_eq!(
        &*wit_null.records.borrow(),
        &[("ws-a".to_string(), 0u64)][..]
    );

    // (c) different -> write(current, false).
    let cfg_diff = Cfg {
        uuid: "ws-b",
        cid: None,
        on_init: false,
        prev: "ws-a",
        cur: Some(7),
        last: None,
        vt: vec![1],
        pinned: vec![],
        closing: vec![],
        show: true,
        change: true,
        empty: None,
    };
    let wit_diff = Wit::new();
    run(&cfg_diff, &wit_diff, &[ws("ws-a")]);
    assert_eq!(&*wit_diff.selected.borrow(), &[(7u64, false)][..]);
}

// H10: the record leg conditions — the old id DIFFERS -> record; the
// SAME uuid -> none; the EMPTY string (JS falsy) -> none.
#[test]
fn h10_record_leg_conditions() {
    let base = || Cfg {
        uuid: "ws-b",
        cid: None,
        on_init: false,
        prev: "ws-a",
        cur: Some(7),
        last: None,
        vt: vec![1],
        pinned: vec![],
        closing: vec![],
        show: true,
        change: true,
        empty: None,
    };
    // (a) differs -> record.
    let cfg_a = base();
    let wit_a = Wit::new();
    run(&cfg_a, &wit_a, &[ws("ws-a")]);
    assert_eq!(wit_a.records.borrow().len(), 1);
    // (b) same uuid -> no record.
    let mut cfg_b = base();
    cfg_b.prev = "ws-b";
    let wit_b = Wit::new();
    run(&cfg_b, &wit_b, &[ws("ws-a")]);
    assert!(wit_b.records.borrow().is_empty());
    // (c) empty string -> falsy -> no record.
    let mut cfg_c = base();
    cfg_c.prev = "";
    let wit_c = Wit::new();
    run(&cfg_c, &wit_c, &[ws("ws-a")]);
    assert!(wit_c.records.borrow().is_empty());
}

// P1: the containerTabId?.toString() STRING leg (:2681) — 0 -> "0"
// (the STRING is TRUTHY even though the NUMBER was not), None ->
// None, 5 -> "5". The seam receives the STRING leg.
#[test]
fn p1_container_tab_id_string_leg_reaches_the_seam() {
    let mk = |cid: Option<i64>| Cfg {
        uuid: "ws-b",
        cid,
        on_init: false,
        prev: "ws-a",
        cur: Some(7),
        last: Some(5),
        vt: vec![],
        pinned: vec![],
        closing: vec![],
        show: true,
        change: true,
        empty: None,
    };
    let cases = [(Some(0i64), Some("0")), (None, None), (Some(5), Some("5"))];
    for (cid, expect) in cases {
        let cfg = mk(cid);
        let wit = Wit::new();
        run(&cfg, &wit, &[ws("ws-a")]);
        let got = wit.show_args.borrow()[0].2.clone();
        assert_eq!(
            got,
            expect.map(|s| s.to_string()),
            "cid {cid:?} -> {expect:?}"
        );
    }
}

// P2: getTabOrGlanceParent receives None when the current tab is
// absent (the port models Option<u64>: the JS null/undefined leg).
#[test]
fn p2_glance_parent_receives_none_when_no_current_tab() {
    let cfg = Cfg {
        uuid: "ws-b",
        cid: None,
        on_init: false,
        prev: "ws-a",
        cur: None,
        last: Some(5),
        vt: vec![],
        pinned: vec![],
        closing: vec![],
        show: true,
        change: true,
        empty: None,
    };
    let wit = Wit::new();
    run(&cfg, &wit, &[ws("ws-a")]);
    assert_eq!(&*wit.glance_args.borrow(), &[None][..]);
}

// P3: the DEAD-condition witness — the else-if (:2702) fires whenever
// the first condition fails (tabToSelect is ALWAYS null there): a
// null emptyTab does not block the find leg.
#[test]
fn p3_dead_condition_witness_find_leg_after_null_empty() {
    let cfg = Cfg {
        uuid: "ws-b",
        cid: None,
        on_init: false,
        prev: "ws-a",
        cur: Some(7),
        last: None,
        vt: vec![1],
        pinned: vec![],
        closing: vec![],
        show: true,
        change: true,
        empty: None,
    };
    let wit = Wit::new();
    let out = run(&cfg, &wit, &[ws("ws-a")]);
    assert_eq!(out, Some(1), "the find leg ran after the null empty leg");
}

// P4: a closing last-selected tab — the show leg took it, but :2708
// (.closing) forces the find leg; the find result wins.
#[test]
fn p4_closing_last_selected_forces_the_find_leg() {
    let cfg = Cfg {
        uuid: "ws-b",
        cid: None,
        on_init: false,
        prev: "ws-a",
        cur: Some(9),
        last: Some(5),
        vt: vec![1],
        pinned: vec![],
        closing: vec![5],
        show: true,
        change: true,
        empty: None,
    };
    let wit = Wit::new();
    let out = run(&cfg, &wit, &[ws("ws-a")]);
    assert_eq!(out, Some(1), "the find leg overrode the closing tab");
    assert_eq!(&*wit.records.borrow(), &[("ws-a".to_string(), 9u64)][..]);
    assert_eq!(&*wit.visually.borrow(), &[1u64][..]);
    assert_eq!(&*wit.selected.borrow(), &[(9u64, false)][..]);
}

// T: the FULL leg trace order — record, show, visually, selected (the
// order IS the contract: :2685 -> :2692 -> :2719 -> :2724). The
// write sequences witness the order (each leg fires exactly once, in
// the original's sequence).
#[test]
fn t_full_leg_trace_order() {
    let cfg = Cfg {
        uuid: "ws-b",
        cid: None,
        on_init: false,
        prev: "ws-a",
        cur: Some(7),
        last: Some(5),
        vt: vec![1],
        pinned: vec![],
        closing: vec![],
        show: true,
        change: true,
        empty: None,
    };
    let wit = Wit::new();
    run(&cfg, &wit, &[ws("ws-a")]);
    assert_eq!(&*wit.records.borrow(), &[("ws-a".to_string(), 7u64)][..]);
    assert_eq!(wit.show_args.borrow().len(), 1);
    assert_eq!(&*wit.visually.borrow(), &[5u64][..]);
    assert_eq!(&*wit.selected.borrow(), &[(7u64, false)][..]);
}
