// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `moveTabToWorkspace(tab,
// workspaceID)` — `src/zen/spaces/ZenSpaceManager.mjs:1855` (Q2719
// — size 3): the PURE delegation with the single-element wrap
// `return this.moveTabsToWorkspace([tab], workspaceID);`.
// Citation: ZenSpaceManager.mjs:1855 — the queue row Q2719 (own
// line, exact, no range). Pins from probe b194_probe.js P3 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::move_tab_to_workspace;
use std::cell::Cell;

/// The IN-TEST reference — an independent wrap model.
fn ref_move<R>(tab: u64, id: &str, move_tabs: impl FnOnce(&[u64], &str) -> R) -> R {
    move_tabs(&[tab], id)
}

#[test]
fn unit_single_element_wrap() {
    // P3: the seam receives EXACTLY [tab] — length 1, the value.
    let seen = std::cell::RefCell::new(Vec::<(usize, u64)>::new());
    let _ = move_tab_to_workspace(42, "ws-x", |tabs, _id| {
        seen.replace(vec![(tabs.len(), tabs[0])]);
    });
    assert_eq!(*seen.borrow(), vec![(1, 42)]);
}

#[test]
fn unit_workspace_id_passthrough() {
    // P3: the id passes through VERBATIM — uuid AND the "" case
    // (the :3599 activeWorkspace field initialises to "").
    let seen = std::cell::RefCell::new(Vec::<String>::new());
    let _ = move_tab_to_workspace(1, "zen-workspace-42", |_tabs, id| {
        seen.replace(vec![id.to_string()]);
    });
    assert_eq!(*seen.borrow(), vec!["zen-workspace-42".to_string()]);
    let _ = move_tab_to_workspace(1, "", |_tabs, id| {
        seen.replace(vec![id.to_string()]);
    });
    assert_eq!(*seen.borrow(), vec![String::new()]);
}

#[test]
fn unit_answer_passthrough_r_generic() {
    // P3: the callee's answer is the port's answer (R generic —
    // the Q2724 precedent; the port models NO assumption about
    // the return shape).
    let out = move_tab_to_workspace(1, "ws", |_tabs, _id| 7u32);
    assert_eq!(out, 7u32);
    let out_str = move_tab_to_workspace(1, "ws", |_tabs, _id| "ans".to_string());
    assert_eq!(out_str, "ans".to_string());
    let out_bool = move_tab_to_workspace(1, "ws", |_tabs, _id| true);
    assert!(out_bool);
}

#[test]
fn unit_seam_called_exactly_once() {
    // P3: ONE wrap + ONE call per invocation — no loop, no retry.
    let calls = Cell::new(0);
    let _ = move_tab_to_workspace(1, "ws", |_tabs, _id| {
        calls.set(calls.get() + 1);
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_reference_equivalence() {
    // The port's answer + the seam's view equal the IN-TEST
    // reference's for every combo.
    for tab in [0u64, 1, 42] {
        for id in ["", "ws-a", "zen-workspace-9"] {
            let port = move_tab_to_workspace(tab, id, |tabs, i| (tabs.to_vec(), i.to_string()));
            let reference = ref_move(tab, id, |tabs, i| (tabs.to_vec(), i.to_string()));
            assert_eq!(port, reference);
        }
    }
}

#[test]
fn unit_family_q2720_callee_shape() {
    // Family pin: the callee Q2720 `moveTabsToWorkspace` returns
    // `true` (:1911 — the only return; the `continue` legs skip);
    // the delegation witness with a true-answering seam.
    let out = move_tab_to_workspace(5, "ws", |_tabs, _id| true);
    assert!(out);
    // and the Q2717 adoptTabIntoSpace consumer (:1837 calls this):
    // the wrap shape it receives is the single-tab slice.
    let seen = std::cell::RefCell::new(usize::MAX);
    let _ = move_tab_to_workspace(9, "ws", |tabs, _id| {
        seen.replace(tabs.len());
    });
    assert_eq!(*seen.borrow(), 1);
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the wrap and the answer are exact
    // every round (the port holds no state).
    let calls = Cell::new(0);
    for i in 0..1000 {
        let out = move_tab_to_workspace(i, "id", |tabs, id| {
            calls.set(calls.get() + 1);
            (tabs.len(), id.len())
        });
        assert_eq!(out, (1, 2));
        assert_eq!(calls.get(), i as usize + 1);
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port forwards ONLY the wrapped tab + the id to
    // the injected seam — no ambient gBrowser/tab-container access
    // at this position (Q2720 is the host's). No DOM, no panic.
    let out = move_tab_to_workspace(1, "<script>alert(1)</script>", |tabs, id| {
        (tabs[0], id.to_string())
    });
    assert_eq!(out, (1, "<script>alert(1)</script>".to_string()));
}
