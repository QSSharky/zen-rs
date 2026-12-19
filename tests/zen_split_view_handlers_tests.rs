// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B374 (2026-12-20): backs queue Q2816 handleTabBrowserDiscarded
// — original ZenViewSplitter.mjs:175-185; Q2817 onTabSelect —
// :192-201; Q2886 onAfterWorkspaceSessionRestore — :2543-2552.
// Ground truth: probe b374_probe.js 33/33 (pins D1-D8, T1-T7,
// R1-R6, W1-W2). The three split-view-group lifecycle handlers
// share this bin (the family-cluster precedent — one module,
// the group-attribute/onLocationChange legs). Tabs are String
// ids (the B329 module convention); the gBrowser-global reads
// and the optional-chaining collapses are host-side (the B372
// host-resolution anchor).
#![forbid(unsafe_code)]

use rewritten_rust::zen::split_view::ZenViewSplitter;
use std::cell::RefCell;

// --- handleTabBrowserDiscarded (Q2816, :175-185) ---

/// D1/D2: the guard false (no group OR no attribute — the host
/// collapses the optional chaining) — ZERO seam calls.
#[test]
fn discarded_guard_false_zero_calls() {
    let mut s = ZenViewSplitter::new();
    let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
    {
        let calls = &calls;
        s.handle_tab_browser_discarded(
            false,
            &["t1".to_string()],
            |_| None,
            |list| calls.borrow_mut().push(list.to_vec()),
        );
    }
    assert_eq!(calls.borrow().len(), 0);
}

/// D3: attribute + two tabs, NO glance — ONE call with the
/// WHOLE list (:178).
#[test]
fn discarded_whole_list_unload() {
    let mut s = ZenViewSplitter::new();
    let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
    {
        let calls = &calls;
        let tabs = ["t1".to_string(), "t2".to_string()];
        s.handle_tab_browser_discarded(
            true,
            &tabs,
            |_| None,
            |list| calls.borrow_mut().push(list.to_vec()),
        );
    }
    assert_eq!(
        *calls.borrow(),
        vec![vec!["t1".to_string(), "t2".to_string()]]
    );
}

/// D4: t2 carries glance g2 — TWO calls, ORDER: the whole list
/// FIRST (:178), then the single-element glance list (:181).
#[test]
fn discarded_order_whole_then_glance() {
    let mut s = ZenViewSplitter::new();
    let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
    {
        let calls = &calls;
        let tabs = ["t1".to_string(), "t2".to_string()];
        s.handle_tab_browser_discarded(
            true,
            &tabs,
            |t| {
                if t == "t2" {
                    Some("g2".to_string())
                } else {
                    None
                }
            },
            |list| calls.borrow_mut().push(list.to_vec()),
        );
    }
    assert_eq!(
        *calls.borrow(),
        vec![
            vec!["t1".to_string(), "t2".to_string()],
            vec!["g2".to_string()]
        ]
    );
}

/// D5: attribute + EMPTY tabs — the seam STILL fires with []
/// (the guard gates, the list may be empty — the Q2716
/// contrast witness).
#[test]
fn discarded_empty_list_still_unloads() {
    let mut s = ZenViewSplitter::new();
    let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
    {
        let calls = &calls;
        s.handle_tab_browser_discarded(
            true,
            &[],
            |_| None,
            |list| {
                calls.borrow_mut().push(list.to_vec());
            },
        );
    }
    assert_eq!(*calls.borrow(), vec![Vec::<String>::new()]);
}

/// D6: glance falsy (None — the host collapse of
/// undefined/null) — SKIPPED, no per-glance call.
#[test]
fn discarded_falsy_glance_skipped() {
    let mut s = ZenViewSplitter::new();
    let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
    {
        let calls = &calls;
        let tabs = ["t1".to_string(), "t2".to_string()];
        s.handle_tab_browser_discarded(
            true,
            &tabs,
            |_| None,
            |list| calls.borrow_mut().push(list.to_vec()),
        );
    }
    assert_eq!(calls.borrow().len(), 1);
}

/// D7: TWO glance tabs — one call PER glance, each a
/// SINGLE-element list (the [t.glanceTab] wrap).
#[test]
fn discarded_multiple_glances_single_lists() {
    let mut s = ZenViewSplitter::new();
    let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
    {
        let calls = &calls;
        let tabs = ["t1".to_string(), "t2".to_string(), "t3".to_string()];
        s.handle_tab_browser_discarded(
            true,
            &tabs,
            |t| match t {
                "t1" => Some("g1".to_string()),
                "t3" => Some("g3".to_string()),
                _ => None,
            },
            |list| calls.borrow_mut().push(list.to_vec()),
        );
    }
    assert_eq!(
        *calls.borrow(),
        vec![
            vec!["t1".to_string(), "t2".to_string(), "t3".to_string()],
            vec!["g1".to_string()],
            vec!["g3".to_string()]
        ]
    );
}

/// The glance loop READS EVERY tab (the :179 iteration — the
/// seam-visibility witness).
#[test]
fn discarded_glance_loop_reads_every_tab() {
    let mut s = ZenViewSplitter::new();
    let seen: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let seen = &seen;
        let glance = |t: &str| -> Option<String> {
            seen.borrow_mut().push(t.to_string());
            None
        };
        let tabs = ["a".to_string(), "b".to_string(), "c".to_string()];
        s.handle_tab_browser_discarded(true, &tabs, glance, |_| {});
    }
    assert_eq!(
        *seen.borrow(),
        vec!["a".to_string(), "b".to_string(), "c".to_string()]
    );
}

/// W1: the method body touches NO struct state (the :175-185
/// body reads/writes no this.* — the impl-method shape is
/// convention, not necessity).
#[test]
fn discarded_no_struct_state_touch() {
    let mut s = ZenViewSplitter::new();
    s.can_drop = true;
    s.last_opened_tab = Some("old".to_string());
    s.current_view = 2;
    s.handle_tab_browser_discarded(
        true,
        &["t1".to_string()],
        |_| Some("g1".to_string()),
        |_| {},
    );
    assert!(s.can_drop);
    assert_eq!(s.last_opened_tab.as_deref(), Some("old"));
    assert_eq!(s.current_view, 2);
}

// --- onTabSelect (Q2817, :192-201) ---

/// T1: previousTab === selectedTab AND canDrop — the EARLY
/// return (:194-196): NO write, NO location.
#[test]
fn tab_select_early_return_equal_and_candrop() {
    let mut s = ZenViewSplitter::new();
    s.can_drop = true;
    s.last_opened_tab = Some("old".to_string());
    let loc: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let loc = &loc;
        s.on_tab_select(
            Some("sel"),
            "sel",
            |_, _| false,
            "lb",
            |b| loc.borrow_mut().push(b.to_string()),
        );
    }
    assert_eq!(s.last_opened_tab.as_deref(), Some("old"));
    assert_eq!(loc.borrow().len(), 0);
}

/// T2: previousTab === selectedTab BUT canDrop false — the
/// guard needs BOTH (:194 &&) — the write + location FIRE.
#[test]
fn tab_select_equal_but_candrop_false() {
    let mut s = ZenViewSplitter::new();
    s.can_drop = false;
    let loc: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let loc = &loc;
        s.on_tab_select(
            Some("sel"),
            "sel",
            |_, _| false,
            "lb",
            |b| loc.borrow_mut().push(b.to_string()),
        );
    }
    assert_eq!(s.last_opened_tab.as_deref(), Some("sel"));
    assert_eq!(*loc.borrow(), vec!["lb".to_string()]);
}

/// T6: canDrop true BUT previousTab !== selectedTab — no
/// early return; write + location.
#[test]
fn tab_select_not_equal_candrop_true() {
    let mut s = ZenViewSplitter::new();
    s.can_drop = true;
    let loc: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let loc = &loc;
        s.on_tab_select(
            Some("prev"),
            "sel",
            |_, _| false,
            "lb",
            |b| loc.borrow_mut().push(b.to_string()),
        );
    }
    assert_eq!(s.last_opened_tab.as_deref(), Some("prev"));
    assert_eq!(loc.borrow().len(), 1);
}

/// T3: previousTab NULL — falsy (:197 `previousTab &&`) — NO
/// write, but the location DOES fire (:200).
#[test]
fn tab_select_null_previous_no_write() {
    let mut s = ZenViewSplitter::new();
    s.last_opened_tab = Some("old".to_string());
    let loc: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let loc = &loc;
        s.on_tab_select(
            None,
            "sel",
            |_, _| false,
            "lb",
            |b| loc.borrow_mut().push(b.to_string()),
        );
    }
    assert_eq!(s.last_opened_tab.as_deref(), Some("old"));
    assert_eq!(*loc.borrow(), vec!["lb".to_string()]);
}

/// T4: previousTab HAS zen-empty-tab — the write-guard
/// (:197-199) blocks the write; location fires.
#[test]
fn tab_select_zen_empty_tab_blocks_write() {
    let mut s = ZenViewSplitter::new();
    s.last_opened_tab = Some("old".to_string());
    let loc: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let loc = &loc;
        s.on_tab_select(
            Some("p"),
            "sel",
            |t, _| t == "p",
            "lb",
            |b| loc.borrow_mut().push(b.to_string()),
        );
    }
    assert_eq!(s.last_opened_tab.as_deref(), Some("old"));
    assert_eq!(loc.borrow().len(), 1);
}

/// T5 + T7: the normal path — the write stores previousTab
/// ITSELF (:198 — the identity witness under String ids).
#[test]
fn tab_select_write_stores_previous() {
    let mut s = ZenViewSplitter::new();
    s.last_opened_tab = None;
    s.on_tab_select(Some("w"), "sel", |_, _| false, "lb", |_| {});
    assert_eq!(s.last_opened_tab.as_deref(), Some("w"));
}

/// B115 VERBATIM: the attribute name the port passes to the
/// seam IS «zen-empty-tab» (the :197 literal witness).
#[test]
fn tab_select_attribute_name_verbatim() {
    let mut s = ZenViewSplitter::new();
    let attrs: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let attrs = &attrs;
        let has = |t: &str, a: &str| -> bool {
            attrs.borrow_mut().push(a.to_string());
            t == "p"
        };
        s.on_tab_select(Some("p"), "sel", has, "lb", |_| {});
    }
    assert_eq!(*attrs.borrow(), vec!["zen-empty-tab".to_string()]);
}

/// W2: early return THEN normal — the location seam fires
/// ONLY on the second call (the :200 statement order).
#[test]
fn tab_select_early_then_normal_seam_order() {
    let mut s = ZenViewSplitter::new();
    s.can_drop = true;
    let loc: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let loc = &loc;
        s.on_tab_select(
            Some("sel"),
            "sel",
            |_, _| false,
            "lb1",
            |b| loc.borrow_mut().push(b.to_string()),
        );
        s.on_tab_select(
            Some("prev"),
            "sel",
            |_, _| false,
            "lb2",
            |b| loc.borrow_mut().push(b.to_string()),
        );
    }
    assert_eq!(*loc.borrow(), vec!["lb2".to_string()]);
    assert_eq!(s.last_opened_tab.as_deref(), Some("prev"));
}

// --- onAfterWorkspaceSessionRestore (Q2886, :2543-2552) ---

/// R1/R2: guard false (no attribute / no group — the host
/// collapses both legs) — NOTHING (currentView unchanged, no
/// location).
#[test]
fn restore_guard_false_nothing() {
    let mut s = ZenViewSplitter::new();
    s.current_view = 2;
    let loc: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let loc = &loc;
        s.on_after_workspace_session_restore(false, false, "lb", |b| {
            loc.borrow_mut().push(b.to_string())
        });
    }
    assert_eq!(s.current_view, 2);
    assert_eq!(loc.borrow().len(), 0);
}

/// R3: attribute BUT pinned — the !pinned operand (:2546)
/// blocks: NOTHING.
#[test]
fn restore_pinned_blocks() {
    let mut s = ZenViewSplitter::new();
    s.current_view = 2;
    let loc: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let loc = &loc;
        s.on_after_workspace_session_restore(true, true, "lb", |b| {
            loc.borrow_mut().push(b.to_string())
        });
    }
    assert_eq!(s.current_view, 2);
    assert_eq!(loc.borrow().len(), 0);
}

/// R4: attribute + NOT pinned — the write currentView = -1
/// (:2549) + onLocationChange(:2550).
#[test]
fn restore_guard_writes_minus_one() {
    let mut s = ZenViewSplitter::new();
    s.current_view = 2;
    let loc: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let loc = &loc;
        s.on_after_workspace_session_restore(true, false, "lb", |b| {
            loc.borrow_mut().push(b.to_string())
        });
    }
    assert_eq!(s.current_view, -1);
    assert_eq!(*loc.borrow(), vec!["lb".to_string()]);
}

/// R5: currentView ALREADY -1 — the write is UNCONDITIONAL
/// inside the guard (:2549 — no already-there check): it
/// fires again + location.
#[test]
fn restore_idempotent_already_minus_one() {
    let mut s = ZenViewSplitter::new();
    s.current_view = -1;
    let loc: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let loc = &loc;
        s.on_after_workspace_session_restore(true, false, "lb", |b| {
            loc.borrow_mut().push(b.to_string())
        });
    }
    assert_eq!(s.current_view, -1);
    assert_eq!(loc.borrow().len(), 1);
}

/// R6: guard false — currentView KEEPS its value (the write
/// is INSIDE the guard only).
#[test]
fn restore_guard_false_keeps_value() {
    let mut s = ZenViewSplitter::new();
    s.current_view = 5;
    s.on_after_workspace_session_restore(true, true, "lb", |_| {});
    assert_eq!(s.current_view, 5);
}

/// The location leg receives the host-extracted linkedBrowser
/// (the :2550 argument witness — capture).
#[test]
fn restore_location_gets_linked_browser() {
    let mut s = ZenViewSplitter::new();
    let loc: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let loc = &loc;
        s.on_after_workspace_session_restore(true, false, "browser-7", |b| {
            loc.borrow_mut().push(b.to_string())
        });
    }
    assert_eq!(*loc.borrow(), vec!["browser-7".to_string()]);
}

/// The struct mirrors: current_view initializes to -1 (the
/// none-active semantics) and can_drop defaults false (the
/// `_canDrop` undefined->falsy collapse — NO class
/// initializer).
#[test]
fn splitter_struct_mirrors_defaults() {
    let s = ZenViewSplitter::new();
    assert_eq!(s.current_view, -1);
    assert!(!s.can_drop);
    assert!(s.last_opened_tab.is_none());
}
