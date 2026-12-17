// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `changeFolderToSpace(folder,
// workspaceId, { hasDndSwitch = false } = {})` —
// `src/zen/folders/ZenFolders.mjs:699` (Q1143 — size 37): the
// folder→workspace conversion (the loose == guard, the
// destructuring default, the per-tab loop with the in-loop map
// delete, the CustomEvent literal, the boxed .then tail). Pins
// from probe b163_probe.js C1–C10, P20–P22 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenFolders.mjs:699 — the queue row Q1143 (exact
// line, no range).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::folders_ops::change_folder_to_space;

/// The shared operation log — every seam call appends
/// «handle:operation»; the GLOBAL order is the pin (the probe
/// SEQ model).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rec(log: &Log, handle: u64, op: &str) {
    log.borrow_mut().push(format!("{handle}:{op}"));
}

fn assert_entries(got: &[String], want: &[&str]) {
    assert_eq!(got.len(), want.len(), "length: got {got:?}");
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert_eq!(g, w, "entry {i}");
    }
}

/// The handle spaces (DISJOINT): folder 1; workspace element 55;
/// pinned container 66; last child 67; promise 77; the workspace
/// manager 90; tabs 41/42 with groups 51/52 and browsers 61/62.
const WS_ELEMENT: u64 = 55;
const PINNED: u64 = 66;
const LAST_CHILD: u64 = 67;
const PROMISE: u64 = 77;
const WS_MGR: u64 = 90;

/// The scenario — all host-side state.
#[derive(Debug, Clone)]
struct CfsScen {
    folder_attr: Option<String>,
    workspace_id: &'static str,
    has_dnd_switch: Option<bool>,
    tabs: Vec<(u64, u64, u64)>,
    last_selected: Option<u64>,
}

fn scen() -> CfsScen {
    CfsScen {
        folder_attr: Some("ws0".to_string()),
        workspace_id: "ws1",
        has_dnd_switch: None,
        tabs: vec![(41, 51, 61), (42, 52, 62)],
        last_selected: Some(41),
    }
}

/// The run state — the log + the STORED .then box (the
/// stored-callback pattern: the host FIRES it, the port never
/// calls it) + the fired effects.
struct CfsRun {
    log: Log,
    stored: Rc<RefCell<Option<Box<dyn FnOnce()>>>>,
    moves: Rc<RefCell<Vec<(u64, i64, bool)>>>,
    events: Rc<RefCell<Vec<(u64, String, bool)>>>,
}

impl CfsRun {
    fn new() -> CfsRun {
        CfsRun {
            log: new_log(),
            stored: Rc::new(RefCell::new(None)),
            moves: Rc::new(RefCell::new(Vec::new())),
            events: Rc::new(RefCell::new(Vec::new())),
        }
    }
}

fn fire_then(run: &CfsRun) {
    let cb = run
        .stored
        .borrow_mut()
        .take()
        .expect("the host contract: the .then box is stored");
    cb();
}

fn run_change(s: &CfsScen, run: &CfsRun) {
    let log = &run.log;
    let stored = run.stored.clone();
    let moves = run.moves.clone();
    let events = run.events.clone();
    // (the 'static-bound move_tab_to closure captures OWNED Rc
    // clones — the borrowed log reference would escape (the
    // B149/B148 boxed-closure lesson).)
    let log_for_move = run.log.clone();
    let attr = s.folder_attr.clone();
    let tabs = s.tabs.clone();
    let last_selected = Rc::new(RefCell::new(s.last_selected));
    change_folder_to_space(
        1,
        s.workspace_id,
        s.has_dnd_switch,
        |f, a| {
            let shown = match &attr {
                Some(v) => format!("\"{v}\""),
                None => "null".to_string(),
            };
            rec(log, f, &format!("getAttribute({a})={shown}"));
            attr.clone()
        },
        |ws| {
            rec(log, WS_ELEMENT, &format!("workspaceElement({ws})"));
            WS_ELEMENT
        },
        |we| {
            rec(log, we, "pinnedTabsContainer read");
            PINNED
        },
        |pc| {
            rec(log, pc, "lastChild read");
            LAST_CHILD
        },
        |f, lc| rec(log, PINNED, &format!("insertBefore({f},{lc})")),
        |f| tabs.iter().map(|(t, _, _)| *t).collect(),
        |el, k, v| rec(log, el, &format!("setAttribute({k},{v})")),
        |t| {
            tabs.iter()
                .find(|(tb, _, _)| *tb == t)
                .map(|(_, g, _)| *g)
                .expect("the host contract: the tab has a group")
        },
        |t| {
            tabs.iter()
                .find(|(tb, _, _)| *tb == t)
                .map(|(_, _, b)| *b)
                .expect("the host contract: the tab has a linked browser")
        },
        |b| rec(log, b, "TabStateFlusher.flush"),
        |ws| {
            let cur = *last_selected.borrow();
            let shown = match cur {
                Some(v) => v.to_string(),
                None => "undefined".to_string(),
            };
            rec(log, WS_MGR, &format!("lastSelected({ws}) read -> {shown}"));
            cur
        },
        |ws| {
            rec(log, WS_MGR, &format!("lastSelected({ws}) DELETE"));
            *last_selected.borrow_mut() = None;
        },
        |f, t, b| {
            rec(log, f, &format!("dispatchEvent({t},bubbles={b})"));
            events.borrow_mut().push((f, t.to_string(), b));
        },
        |ws| {
            rec(log, WS_MGR, &format!("changeWorkspaceWithID({ws})"));
            PROMISE
        },
        |_p, cb| {
            rec(log, WS_MGR, "then(cb) registered");
            *stored.borrow_mut() = Some(cb);
        },
        move |f, ei, fu| {
            rec(
                &log_for_move,
                f,
                &format!("moveTabTo(elementIndex={ei},forceUngrouped={fu})"),
            );
            moves.borrow_mut().push((f, ei, fu));
        },
    );
}

/// The IN-TEST reference — an independent replica of the JS
/// semantics (the probe model translated to Rust); the matrix
/// compares the port against it on EVERY combination.
fn ref_change_log(s: &CfsScen) -> Vec<String> {
    let mut out = Vec::new();
    let shown = match &s.folder_attr {
        Some(v) => format!("\"{v}\""),
        None => "null".to_string(),
    };
    out.push(format!("1:getAttribute(zen-workspace-id)={shown}"));
    // (the LOOSE ==: Some(attr) vs the string → the strict
    // equality; the ABSENT attribute never equals a real id.)
    if s.folder_attr.as_deref() == Some(s.workspace_id) {
        return out;
    }
    out.push(format!(
        "{}:workspaceElement({})",
        WS_ELEMENT, s.workspace_id
    ));
    let has_dnd = s.has_dnd_switch.unwrap_or(false);
    if !has_dnd {
        out.push(format!("{WS_ELEMENT}:pinnedTabsContainer read"));
        out.push(format!("{PINNED}:lastChild read"));
        out.push(format!("{PINNED}:insertBefore(1,{LAST_CHILD})"));
    }
    let mut last_selected = s.last_selected;
    for &(tab, group, browser) in &s.tabs {
        out.push(format!(
            "{tab}:setAttribute(zen-workspace-id,{})",
            s.workspace_id
        ));
        out.push(format!(
            "{group}:setAttribute(zen-workspace-id,{})",
            s.workspace_id
        ));
        out.push(format!("{browser}:TabStateFlusher.flush"));
        let shown_ls = match last_selected {
            Some(v) => v.to_string(),
            None => "undefined".to_string(),
        };
        out.push(format!(
            "{}:lastSelected({}) read -> {shown_ls}",
            WS_MGR, s.workspace_id
        ));
        if last_selected == Some(tab) {
            last_selected = None;
            out.push(format!(
                "{}:lastSelected({}) DELETE",
                WS_MGR, s.workspace_id
            ));
        }
    }
    out.push("1:dispatchEvent(ZenFolderChangedWorkspace,bubbles=true)".to_string());
    if !has_dnd {
        out.push(format!(
            "{}:changeWorkspaceWithID({})",
            WS_MGR, s.workspace_id
        ));
        out.push(format!("{WS_MGR}:then(cb) registered"));
    }
    out
}

#[test]
fn unit_guard_hit_early_return() {
    // C1: attr == workspaceId → the EARLY return — NOTHING else
    // happens (no workspaceElement read, no loop, no event, no
    // promise).
    let mut s = scen();
    s.folder_attr = Some("ws1".to_string());
    let run = CfsRun::new();
    run_change(&s, &run);
    assert_entries(
        &run.log.borrow(),
        &["1:getAttribute(zen-workspace-id)=\"ws1\""],
    );
    assert!(run.stored.borrow().is_none());
}

#[test]
fn unit_guard_miss_full_sequence() {
    // C2: the FULL 17-entry sequence (guard miss; no dnd; 2 tabs;
    // lastSelected hits t1): the guard read, the unconditional
    // workspaceElement, the DOM branch, the per-tab triplets with
    // the in-loop DELETE, the event, the promise tail.
    let s = scen();
    let run = CfsRun::new();
    run_change(&s, &run);
    assert_entries(
        &run.log.borrow(),
        &[
            "1:getAttribute(zen-workspace-id)=\"ws0\"",
            "55:workspaceElement(ws1)",
            "55:pinnedTabsContainer read",
            "66:lastChild read",
            "66:insertBefore(1,67)",
            "41:setAttribute(zen-workspace-id,ws1)",
            "51:setAttribute(zen-workspace-id,ws1)",
            "61:TabStateFlusher.flush",
            "90:lastSelected(ws1) read -> 41",
            "90:lastSelected(ws1) DELETE",
            "42:setAttribute(zen-workspace-id,ws1)",
            "52:setAttribute(zen-workspace-id,ws1)",
            "62:TabStateFlusher.flush",
            "90:lastSelected(ws1) read -> undefined",
            "1:dispatchEvent(ZenFolderChangedWorkspace,bubbles=true)",
            "90:changeWorkspaceWithID(ws1)",
            "90:then(cb) registered",
        ],
    );
}

#[test]
fn unit_dnd_switch_skips_dom_and_promise() {
    // C3 + P20: hasDndSwitch=TRUE — NO insertBefore, NO promise
    // tail; the workspaceElement read STILL happens (the read is
    // UNCONDITIONAL — before the branch); and the PER-TAB LOOP +
    // the event run anyway (the loop is UNCONDITIONAL too — the
    // probe C3 used an empty tab set; here 2 tabs prove the
    // loop's independence from the dnd switch).
    let mut s = scen();
    s.has_dnd_switch = Some(true);
    let run = CfsRun::new();
    run_change(&s, &run);
    assert_entries(
        &run.log.borrow(),
        &[
            "1:getAttribute(zen-workspace-id)=\"ws0\"",
            "55:workspaceElement(ws1)",
            "41:setAttribute(zen-workspace-id,ws1)",
            "51:setAttribute(zen-workspace-id,ws1)",
            "61:TabStateFlusher.flush",
            "90:lastSelected(ws1) read -> 41",
            "90:lastSelected(ws1) DELETE",
            "42:setAttribute(zen-workspace-id,ws1)",
            "52:setAttribute(zen-workspace-id,ws1)",
            "62:TabStateFlusher.flush",
            "90:lastSelected(ws1) read -> undefined",
            "1:dispatchEvent(ZenFolderChangedWorkspace,bubbles=true)",
        ],
    );
    let got = run.log.borrow().clone();
    assert!(!got.iter().any(|e| e.contains("insertBefore")));
    assert!(!got.iter().any(|e| e.contains("changeWorkspaceWithID")));
    assert!(run.stored.borrow().is_none());
    assert!(run.moves.borrow().is_empty());
}

#[test]
fn unit_default_has_dnd_false() {
    // C4: the DESTRUCTURING DEFAULT — has_dnd_switch None (the
    // absent property) → false: the DOM branch AND the promise
    // tail both happen.
    let s = scen();
    let run = CfsRun::new();
    run_change(&s, &run);
    let got = run.log.borrow().clone();
    assert!(got.iter().any(|e| e == "66:insertBefore(1,67)"));
    assert!(run.stored.borrow().is_some());
}

#[test]
fn unit_delete_once_later_reads_undefined() {
    // C5: the DELETE fires EXACTLY ONCE — the later tab reads the
    // DELETED map (undefined → the === compare false → no
    // re-delete).
    let s = scen();
    let run = CfsRun::new();
    run_change(&s, &run);
    let got = run.log.borrow().clone();
    assert_eq!(got.iter().filter(|e| e.contains("DELETE")).count(), 1);
    assert!(got.contains(&"90:lastSelected(ws1) read -> undefined".to_string()));
}

#[test]
fn unit_last_selected_mismatch_then_match() {
    // C6: the map holds t2 while the loop visits t1 FIRST — the
    // first read mismatches (NO delete), the second matches (the
    // DELETE lands at the second tab's position).
    let mut s = scen();
    s.last_selected = Some(42);
    let run = CfsRun::new();
    run_change(&s, &run);
    let got = run.log.borrow().clone();
    let reads: Vec<&String> = got
        .iter()
        .filter(|e| e.starts_with("90:lastSelected(ws1) read"))
        .collect();
    assert_eq!(reads.len(), 2);
    assert_eq!(reads[0], "90:lastSelected(ws1) read -> 42");
    assert_eq!(reads[1], "90:lastSelected(ws1) read -> 42");
    let idx_del = got.iter().position(|e| e.contains("DELETE"));
    let idx_t2 = got.iter().position(|e| e == "62:TabStateFlusher.flush");
    assert_eq!(idx_del, idx_t2.map(|i| i + 2));
}

#[test]
fn unit_event_literal_and_bubbles() {
    // C7: the CustomEvent — the VERBATIM type literal
    // «ZenFolderChangedWorkspace» + bubbles TRUE (port-owned).
    let s = scen();
    let run = CfsRun::new();
    run_change(&s, &run);
    assert_eq!(
        *run.events.borrow(),
        vec![(1u64, "ZenFolderChangedWorkspace".to_string(), true)]
    );
}

#[test]
fn unit_then_box_stored_then_host_fired() {
    // C8: the port STORES the boxed .then callback (it never
    // fires it); the HOST fires it → moveTabTo(folder,
    // {elementIndex: 0, forceUngrouped: true}) — the VERBATIM
    // options literals.
    let s = scen();
    let run = CfsRun::new();
    run_change(&s, &run);
    assert!(run.stored.borrow().is_some());
    assert!(run.moves.borrow().is_empty());
    fire_then(&run);
    assert_eq!(*run.moves.borrow(), vec![(1u64, 0i64, true)]);
    let got = run.log.borrow().clone();
    assert_eq!(
        got.last().unwrap(),
        "1:moveTabTo(elementIndex=0,forceUngrouped=true)"
    );
}

#[test]
fn unit_per_tab_order() {
    // C9: per tab the ORDER — the tab setAttribute → the GROUP
    // setAttribute → the flush(linkedBrowser) → the lastSelected
    // check.
    let s = scen();
    let run = CfsRun::new();
    run_change(&s, &run);
    let got = run.log.borrow().clone();
    let i_tab = got
        .iter()
        .position(|e| e == "41:setAttribute(zen-workspace-id,ws1)");
    let i_group = got
        .iter()
        .position(|e| e == "51:setAttribute(zen-workspace-id,ws1)");
    let i_flush = got.iter().position(|e| e == "61:TabStateFlusher.flush");
    let i_read = got
        .iter()
        .position(|e| e == "90:lastSelected(ws1) read -> 41");
    assert!(i_tab < i_group && i_group < i_flush && i_flush < i_read);
}

#[test]
fn unit_null_attr_loose_compare_continues() {
    // C10: the ABSENT folder attribute (null) vs a real string
    // id — the loose == is FALSE → the processing CONTINUES
    // (the null/undefined loose pair is unreachable — the
    // workspace id is a string by the host contract).
    let mut s = scen();
    s.folder_attr = None;
    let run = CfsRun::new();
    run_change(&s, &run);
    let got = run.log.borrow().clone();
    assert_eq!(got[0], "1:getAttribute(zen-workspace-id)=null");
    assert!(got
        .iter()
        .any(|e| e == "1:dispatchEvent(ZenFolderChangedWorkspace,bubbles=true)"));
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — 3 attrs × 3 dnd shapes × 3 tab sets × 3
    // lastSelected values = 81 combinations: the port log equals
    // the IN-TEST reference on EVERY combination.
    let attr_options: [Option<String>; 3] =
        [None, Some("ws0".to_string()), Some("ws1".to_string())];
    let dnd_options: [Option<bool>; 3] = [None, Some(false), Some(true)];
    let tab_options: [Vec<(u64, u64, u64)>; 3] =
        [vec![], vec![(41, 51, 61)], vec![(41, 51, 61), (42, 52, 62)]];
    let ls_options: [Option<u64>; 3] = [None, Some(41), Some(42)];
    let mut combos = 0;
    for attr in &attr_options {
        for &dnd in &dnd_options {
            for tabs in &tab_options {
                for &ls in &ls_options {
                    let s = CfsScen {
                        folder_attr: attr.clone(),
                        workspace_id: "ws1",
                        has_dnd_switch: dnd,
                        tabs: tabs.clone(),
                        last_selected: ls,
                    };
                    let run = CfsRun::new();
                    run_change(&s, &run);
                    let got = run.log.borrow().clone();
                    let want = ref_change_log(&s);
                    assert_eq!(
                        got, want,
                        "combo attr={attr:?} dnd={dnd:?} tabs={tabs:?} ls={ls:?}"
                    );
                    combos += 1;
                }
            }
        }
    }
    assert_eq!(combos, 81);
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 runs of BOTH scenarios (A full, B dnd)
    // INTERLEAVED — the logs never deviate (fresh run state per
    // run; the port holds no state).
    let a = scen();
    let mut b = scen();
    b.has_dnd_switch = Some(true);
    b.last_selected = None;
    let mut first_a: Option<Vec<String>> = None;
    let mut first_b: Option<Vec<String>> = None;
    for i in 0..1000 {
        let run_a = CfsRun::new();
        run_change(&a, &run_a);
        let got_a = run_a.log.borrow().clone();
        let run_b = CfsRun::new();
        run_change(&b, &run_b);
        let got_b = run_b.log.borrow().clone();
        if i == 0 {
            first_a = Some(got_a);
            first_b = Some(got_b);
        } else {
            assert_eq!(&got_a, first_a.as_ref().unwrap());
            assert_eq!(&got_b, first_b.as_ref().unwrap());
        }
    }
    assert_eq!(first_a.unwrap().len(), 17);
}

#[test]
fn unit_last_child_single_read_before_insert() {
    // P21: the lastChild read happens EXACTLY ONCE, immediately
    // before the insertBefore (the read-at-call-time pin).
    let s = scen();
    let run = CfsRun::new();
    run_change(&s, &run);
    let got = run.log.borrow().clone();
    assert_eq!(got.iter().filter(|e| *e == "66:lastChild read").count(), 1);
    let idx_lc = got.iter().position(|e| *e == "66:lastChild read");
    let idx_ib = got.iter().position(|e| e == "66:insertBefore(1,67)");
    assert_eq!(idx_ib, idx_lc.map(|i| i + 1));
}

#[test]
fn unit_single_pass_tab_order() {
    // P22: folder.tabs iterated ONCE, in order — the t1 triplet
    // BEFORE the t2 triplet; each flush exactly once.
    let s = scen();
    let run = CfsRun::new();
    run_change(&s, &run);
    let got = run.log.borrow().clone();
    let idx_t1 = got.iter().position(|e| *e == "61:TabStateFlusher.flush");
    let idx_t2 = got.iter().position(|e| *e == "62:TabStateFlusher.flush");
    assert!(idx_t1 < idx_t2);
    assert_eq!(
        got.iter()
            .filter(|e| *e == "61:TabStateFlusher.flush")
            .count(),
        1
    );
    assert_eq!(
        got.iter()
            .filter(|e| *e == "62:TabStateFlusher.flush")
            .count(),
        1
    );
}
