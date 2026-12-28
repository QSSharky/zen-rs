// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `perform_workspace_change` —
// zen/spaces/manager_getters.rs (B272); original
// src/zen/spaces/ZenSpaceManager.mjs:2018-2074 (Q2730). Pins from
// probe b272_probe.js 55/55 (T1-T9; Node v24 host-language
// reimplementation; NOT original-code runs). The skeleton: the
// options fold (alwaysChange || onInit), the EARLY leg (same uuid +
// !alwaysChange -> cancelSwipe + return; the activeWorkspace write
// happens BEFORE the guard), the proceed leg (popup timer, the
// container-active loop, empty-tab-first, the pinned || fallback legs,
// the DOUBLE invalidate — the race-condition comment :2042-2043, the
// whileScrolling-gated organize, the awaited selection + warmup legs,
// findIndex (-1 -> None), the awaited state update). The tabs and the
// ambient containers ride as opaque u64 handles + documented seams
// (the manager_getters convention); the awaits are host-side (the
// sync-port convention B224/B228).
use rewritten_rust::zen::spaces::perform_workspace_change;
use rewritten_rust::zen::spaces::Workspace;
use std::cell::RefCell;

fn ws(uuid: &str) -> Workspace {
    Workspace {
        uuid: uuid.to_string(),
        container_tab_id: 0,
    }
}

// T1: same uuid + !alwaysChange -> the EARLY leg: the active write
// happens, the swipe animation cancels, NOTHING else runs (the trace
// order probe T1f: active, swipe-cancel).
#[test]
fn t1_same_uuid_without_always_change_takes_the_early_leg() {
    let workspace = ws("ws-a");
    let previous = ws("ws-a");
    let workspaces = [ws("ws-a"), ws("ws-b")];
    let active = RefCell::new(Vec::<String>::new());
    let swipe = RefCell::new(0u32);
    let popup = RefCell::new(0u32);
    let containers = RefCell::new(Vec::<(String, bool)>::new());
    let empty_first = RefCell::new(0u32);
    let invalidate = RefCell::new(0u32);
    let organize = RefCell::new(Vec::<String>::new());
    let hs = RefCell::new(0u32);
    let update = RefCell::new(0u32);
    perform_workspace_change(
        &workspace,
        false,
        false,
        false,
        &previous,
        &workspaces,
        None,
        Some(100),
        Some(200),
        |u| active.borrow_mut().push(u.to_string()),
        || {
            swipe.replace_with(|v| *v + 1);
        },
        || {
            popup.replace_with(|v| *v + 1);
        },
        |u, a| containers.borrow_mut().push((u.to_string(), a)),
        || {
            empty_first.replace_with(|v| *v + 1);
        },
        |_| {},
        |_| {},
        || {
            invalidate.replace_with(|v| *v + 1);
        },
        |w| organize.borrow_mut().push(w.uuid.clone()),
        |_, _, _| {
            hs.replace_with(|v| *v + 1);
            None
        },
        |_| false,
        |_| {},
        |_, _, _, _, _| {
            update.replace_with(|v| *v + 1);
        },
    );
    assert_eq!(
        &*active.borrow(),
        &["ws-a".to_string()][..],
        "the active write precedes the guard"
    );
    assert_eq!(*swipe.borrow(), 1);
    assert_eq!(*popup.borrow(), 0, "the early leg skips the popup timer");
    assert!(
        containers.borrow().is_empty(),
        "the early leg skips the loop"
    );
    assert_eq!(*empty_first.borrow(), 0);
    assert_eq!(
        *invalidate.borrow(),
        0,
        "the early leg skips the invalidates"
    );
    assert!(organize.borrow().is_empty());
    assert_eq!(*hs.borrow(), 0, "the early leg skips the selection");
    assert_eq!(*update.borrow(), 0, "the early leg skips the state update");
}

// T2: same uuid + alwaysChange=true -> the FULL leg (the guard's
// third condition blocks the early return; no swipe cancel).
#[test]
fn t2_same_uuid_with_always_change_runs_the_full_leg() {
    let workspace = ws("ws-a");
    let previous = ws("ws-a");
    let workspaces = [ws("ws-a")];
    let swipe = RefCell::new(0u32);
    let popup = RefCell::new(0u32);
    let invalidate = RefCell::new(0u32);
    let update = RefCell::new(0u32);
    perform_workspace_change(
        &workspace,
        false,
        true,
        false,
        &previous,
        &workspaces,
        None,
        Some(100),
        Some(200),
        |_| {},
        || {
            swipe.replace_with(|v| *v + 1);
        },
        || {
            popup.replace_with(|v| *v + 1);
        },
        |_, _| {},
        || {},
        |_| {},
        |_| {},
        || {
            invalidate.replace_with(|v| *v + 1);
        },
        |_| {},
        |_, _, _| None,
        |_| false,
        |_| {},
        |_, _, _, _, _| {
            update.replace_with(|v| *v + 1);
        },
    );
    assert_eq!(*swipe.borrow(), 0, "alwaysChange blocks the early leg");
    assert_eq!(*popup.borrow(), 1);
    assert_eq!(*invalidate.borrow(), 2, "the DOUBLE invalidate");
    assert_eq!(*update.borrow(), 1);
}

// T3: same uuid + onInit=true (alwaysChange=false) -> the :2023 fold
// (alwaysChange || onInit) forces the FULL leg.
#[test]
fn t3_on_init_folds_into_always_change() {
    let workspace = ws("ws-a");
    let previous = ws("ws-a");
    let workspaces = [ws("ws-a")];
    let swipe = RefCell::new(0u32);
    let hs_on_init = RefCell::new(Vec::<bool>::new());
    let update_on_init = RefCell::new(Vec::<bool>::new());
    perform_workspace_change(
        &workspace,
        true,
        false,
        false,
        &previous,
        &workspaces,
        None,
        Some(100),
        Some(200),
        |_| {},
        || {
            swipe.replace_with(|v| *v + 1);
        },
        || {},
        |_, _| {},
        || {},
        |_| {},
        |_| {},
        || {},
        |_| {},
        |_, on_init, _| {
            hs_on_init.borrow_mut().push(on_init);
            None
        },
        |_| false,
        |_| {},
        |_, on_init, _, _, _| update_on_init.borrow_mut().push(on_init),
    );
    assert_eq!(*swipe.borrow(), 0, "the fold blocks the early leg");
    assert_eq!(
        &*hs_on_init.borrow(),
        &[true][..],
        "onInit reaches the selection seam"
    );
    assert_eq!(
        &*update_on_init.borrow(),
        &[true][..],
        "onInit reaches the update seam"
    );
}

// T4: different uuid -> the FULL leg; the selection seam receives
// (workspace, onInit, previous.uuid); organize receives previous;
// the update seam receives the full call shape (:2070-2073).
#[test]
fn t4_different_uuid_passes_previous_uuid_and_call_shape() {
    let workspace = ws("ws-b");
    let previous = ws("ws-a");
    let workspaces = [ws("ws-a"), ws("ws-b")];
    let organized = RefCell::new(Vec::<String>::new());
    let hs_args = RefCell::new(Vec::<(String, bool, String)>::new());
    let update = RefCell::new(Vec::<(String, bool, Option<u64>, Option<usize>, String)>::new());
    perform_workspace_change(
        &workspace,
        false,
        false,
        false,
        &previous,
        &workspaces,
        None,
        Some(100),
        Some(200),
        |_| {},
        || {},
        || {},
        |_, _| {},
        || {},
        |_| {},
        |_| {},
        || {},
        |w| organized.borrow_mut().push(w.uuid.clone()),
        |w, on_init, prev| {
            hs_args
                .borrow_mut()
                .push((w.uuid.clone(), on_init, prev.to_string()));
            Some(10)
        },
        |_| false,
        |_| {},
        |w, on_init, tab, idx, prev| {
            update
                .borrow_mut()
                .push((w.uuid.clone(), on_init, tab, idx, prev.uuid.clone()));
        },
    );
    assert_eq!(&*organized.borrow(), &["ws-a".to_string()][..]);
    assert_eq!(
        &*hs_args.borrow(),
        &[("ws-b".to_string(), false, "ws-a".to_string())][..]
    );
    assert_eq!(
        &*update.borrow(),
        &[(
            "ws-b".to_string(),
            false,
            Some(10),
            Some(0),
            "ws-a".to_string()
        )][..],
        "findIndex 0 — previous IS the first workspace"
    );
}

// T5: whileScrolling=true -> organize SKIPPED; the DOUBLE invalidate
// and everything else still run.
#[test]
fn t5_while_scrolling_skips_the_organize_leg() {
    let workspace = ws("ws-b");
    let previous = ws("ws-a");
    let workspaces = [ws("ws-a"), ws("ws-b")];
    let organized = RefCell::new(Vec::<String>::new());
    let invalidate = RefCell::new(0u32);
    perform_workspace_change(
        &workspace,
        false,
        false,
        true,
        &previous,
        &workspaces,
        None,
        Some(100),
        Some(200),
        |_| {},
        || {},
        || {},
        |_, _| {},
        || {},
        |_| {},
        |_| {},
        || {
            invalidate.replace_with(|v| *v + 1);
        },
        |w| organized.borrow_mut().push(w.uuid.clone()),
        |_, _, _| None,
        |_| false,
        |_| {},
        |_, _, _, _, _| {},
    );
    assert!(organized.borrow().is_empty(), "the whileScrolling gate");
    assert_eq!(
        *invalidate.borrow(),
        2,
        "the gate does NOT touch the invalidates"
    );
}

// T6: the pinned || fallback legs — thisPinned undefined -> BOTH legs
// take the ambient values (100/200 — INDEPENDENT fallbacks);
// thisPinned=5 -> BOTH legs get 5.
#[test]
fn t6_pinned_legs_take_the_manager_value_else_the_ambient() {
    let workspace = ws("ws-b");
    let previous = ws("ws-a");
    let workspaces = [ws("ws-a"), ws("ws-b")];
    let gb = RefCell::new(Vec::<Option<u64>>::new());
    let tc = RefCell::new(Vec::<Option<u64>>::new());
    let run = |this_pinned: Option<u64>,
               gb_out: &RefCell<Vec<Option<u64>>>,
               tc_out: &RefCell<Vec<Option<u64>>>| {
        perform_workspace_change(
            &workspace,
            false,
            false,
            false,
            &previous,
            &workspaces,
            this_pinned,
            Some(100),
            Some(200),
            |_| {},
            || {},
            || {},
            |_, _| {},
            || {},
            |v| gb_out.borrow_mut().push(v),
            |v| tc_out.borrow_mut().push(v),
            || {},
            |_| {},
            |_, _, _| None,
            |_| false,
            |_| {},
            |_, _, _, _, _| {},
        );
    };
    run(None, &gb, &tc);
    assert_eq!(&*gb.borrow(), &[Some(100u64)][..]);
    assert_eq!(
        &*tc.borrow(),
        &[Some(200u64)][..],
        "the legs fall back INDEPENDENTLY"
    );
    run(Some(5), &gb, &tc);
    assert_eq!(&*gb.borrow(), &[Some(100u64), Some(5u64)][..]);
    assert_eq!(&*tc.borrow(), &[Some(200u64), Some(5u64)][..]);
}

// T7: the warmup leg — linkedBrowser true -> warmup(tab); false or a
// null selection -> NO warmup (the ?. optional chaining + the falsy
// gate :2062).
#[test]
fn t7_warmup_leg_follows_linked_browser() {
    let workspace = ws("ws-b");
    let previous = ws("ws-a");
    let workspaces = [ws("ws-a"), ws("ws-b")];
    let warmup = RefCell::new(Vec::<u64>::new());
    let update_tab = RefCell::new(Vec::<Option<u64>>::new());
    let run = |selection: Option<u64>,
               linked: bool,
               warm_out: &RefCell<Vec<u64>>,
               tab_out: &RefCell<Vec<Option<u64>>>| {
        perform_workspace_change(
            &workspace,
            false,
            false,
            false,
            &previous,
            &workspaces,
            None,
            Some(100),
            Some(200),
            |_| {},
            || {},
            || {},
            |_, _| {},
            || {},
            |_| {},
            |_| {},
            || {},
            |_| {},
            |_, _, _| selection,
            |_| linked,
            |id| warm_out.borrow_mut().push(id),
            |_, _, tab, _, _| tab_out.borrow_mut().push(tab),
        );
    };
    run(Some(10), true, &warmup, &update_tab);
    assert_eq!(&*warmup.borrow(), &[10u64][..]);
    run(Some(20), false, &warmup, &update_tab);
    assert_eq!(
        &*warmup.borrow(),
        &[10u64][..],
        "linkedBrowser false -> no warmup"
    );
    run(None, true, &warmup, &update_tab);
    assert_eq!(
        &*warmup.borrow(),
        &[10u64][..],
        "null selection -> no warmup (the ?.)"
    );
    assert_eq!(&*update_tab.borrow(), &[Some(10u64), Some(20u64), None][..]);
}

// T8: findIndex — previous present -> its index; ABSENT -> None (the
// JS -1 leg; the port models Option<usize>).
#[test]
fn t8_find_index_models_the_js_minus_one_leg() {
    let workspace = ws("ws-b");
    let previous = ws("ws-a");
    let workspaces_hit = [ws("ws-b"), ws("ws-a")];
    let workspaces_miss = [ws("ws-b")];
    let idx = RefCell::new(Vec::<Option<usize>>::new());
    let run = |wsp: &[Workspace]| {
        perform_workspace_change(
            &workspace,
            false,
            false,
            false,
            &previous,
            wsp,
            None,
            Some(100),
            Some(200),
            |_| {},
            || {},
            || {},
            |_, _| {},
            || {},
            |_| {},
            |_| {},
            || {},
            |_| {},
            |_, _, _| None,
            |_| false,
            |_| {},
            |_, _, _, i, _| idx.borrow_mut().push(i),
        );
    };
    run(&workspaces_hit);
    run(&workspaces_miss);
    assert_eq!(
        &*idx.borrow(),
        &[Some(1usize), None][..],
        "present -> index; absent -> None (-1)"
    );
}

// T9: the FULL trace order on the proceed leg — the order IS the
// contract: active, popup-timer, containers, empty-first, pinned legs,
// invalidate x1, organize, invalidate x2, selection, warmup, update.
#[test]
fn t9_full_leg_trace_order() {
    let workspace = ws("ws-b");
    let previous = ws("ws-a");
    let workspaces = [ws("ws-a"), ws("ws-b")];
    let trace = RefCell::new(Vec::<String>::new());
    perform_workspace_change(
        &workspace,
        false,
        false,
        false,
        &previous,
        &workspaces,
        None,
        Some(100),
        Some(200),
        |_| trace.borrow_mut().push("active".into()),
        || trace.borrow_mut().push("swipe".into()),
        || trace.borrow_mut().push("popup".into()),
        |_, _| trace.borrow_mut().push("container".into()),
        || trace.borrow_mut().push("empty-first".into()),
        |_| trace.borrow_mut().push("pinned-gb".into()),
        |_| trace.borrow_mut().push("pinned-tc".into()),
        || trace.borrow_mut().push("invalidate".into()),
        |_| trace.borrow_mut().push("organize".into()),
        |_, _, _| {
            trace.borrow_mut().push("selection".into());
            Some(10)
        },
        |_| true,
        |_| trace.borrow_mut().push("warmup".into()),
        |_, _, _, _, _| trace.borrow_mut().push("update".into()),
    );
    assert_eq!(
        trace.borrow().join(","),
        "active,popup,container,container,empty-first,pinned-gb,pinned-tc,invalidate,organize,invalidate,selection,warmup,update",
        "the trace order is the :2024-2073 leg sequence"
    );
}
