// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_ZenTabIconChanged(aEvent)` —
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1487` (Q2144 — size
// 8): the `?._zenContentsVisible` guard + the
// #maybeEditAllTabsEntryImage leg + the delegate with SYNC_FLAG_ICON.
// Citation: ZenWindowSync.sys.mjs:1487 — the queue row Q2144 (own
// line, exact, no range). Pins from probe b196_probe.js P6 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::sessionstore::on_zen_tab_icon_changed;
use std::cell::Cell;

/// The IN-TEST reference — an independent guard+edit+delegate model.
/// Returns true when the delegate leg fired.
fn ref_on_icon(visible: bool, order: &mut Vec<&'static str>) -> bool {
    // JS: if (!aEvent.target?._zenContentsVisible) { return; }
    if !visible {
        return false;
    }
    // JS: this.#maybeEditAllTabsEntryImage(aEvent.target);
    order.push("edit");
    // JS: return this.#delegateGenericSyncEvent(aEvent, SYNC_FLAG_ICON);
    order.push("del");
    true
}

/// Runs the port with distinct event/target handles; returns the
/// order log, the edit-target seen, the delegate event+flags seen.
fn port_run(
    event: u64,
    target: u64,
    visible: bool,
) -> (Vec<String>, Option<u64>, Option<(u64, u32)>) {
    let order = std::cell::RefCell::new(Vec::new());
    let edit_seen = Cell::new(None::<u64>);
    let del_seen = Cell::new(None::<(u64, u32)>);
    on_zen_tab_icon_changed(
        event,
        target,
        |_| visible,
        |t| {
            edit_seen.set(Some(t));
            order.borrow_mut().push("edit".to_string());
        },
        |e, f| {
            del_seen.set(Some((e, f)));
            order.borrow_mut().push("del".to_string());
        },
    );
    let log = order.borrow().to_vec();
    (log, edit_seen.get(), del_seen.get())
}

#[test]
fn unit_absent_target_early_edit_and_delegate_never_run() {
    // P6: the optional chain — an absent target (the host models
    // `aEvent.target?._zenContentsVisible` as falsy) NEVER reaches
    // the edit or the delegate leg.
    let (order, edit, del) = port_run(1, 2, false);
    assert!(order.is_empty());
    assert_eq!(edit, None);
    assert_eq!(del, None);
}

#[test]
fn unit_truthy_order_edit_then_delegate_flag_icon() {
    // P6: truthy guard — the edit leg runs BEFORE the delegate; the
    // delegate sees the VERBATIM ICON flag (2 —
    // ZenWindowSync.sys.mjs:82 `1 << 1`).
    let (order, edit, del) = port_run(11, 22, true);
    assert_eq!(order, vec!["edit", "del"]);
    assert_eq!(edit, Some(22));
    assert_eq!(del, Some((11, 2)));
    assert_eq!(
        rewritten_rust::zen::sessionstore::zen_window_sync_handlers::SYNC_FLAG_ICON,
        2
    );
}

#[test]
fn unit_edit_receives_target_not_event() {
    // The edit seam receives the TARGET handle (JS passes
    // `aEvent.target`), the delegate seam receives the EVENT —
    // distinct handles witness the routing.
    let (_, edit, del) = port_run(100, 200, true);
    assert_eq!(edit, Some(200));
    assert_eq!(del, Some((100, 2)));
}

#[test]
fn unit_seams_called_at_most_once() {
    // Each leg fires at most once per call — no duplication.
    let edit = Cell::new(0);
    let del = Cell::new(0);
    on_zen_tab_icon_changed(
        5,
        6,
        |_| true,
        |_| edit.set(edit.get() + 1),
        |_, _| {
            del.set(del.get() + 1);
        },
    );
    assert_eq!(edit.get(), 1);
    assert_eq!(del.get(), 1);
    // falsy — zero times:
    on_zen_tab_icon_changed(
        5,
        6,
        |_| false,
        |_| edit.set(edit.get() + 1),
        |_, _| {
            del.set(del.get() + 1);
        },
    );
    assert_eq!(edit.get(), 1);
    assert_eq!(del.get(), 1);
}

#[test]
fn unit_security_edge_handles_no_panic() {
    // Security pin: extreme handles never panic (opaque inputs).
    for pair in [(0u64, 0u64), (u64::MAX, u64::MAX)] {
        let del = Cell::new(None::<(u64, u32)>);
        on_zen_tab_icon_changed(
            pair.0,
            pair.1,
            |_| true,
            |_| (),
            |e, f| del.set(Some((e, f))),
        );
        assert_eq!(del.get(), Some((pair.0, 2)));
    }
}

#[test]
fn family_asymmetry_icon_has_edit_leg_label_does_not() {
    // Family pin: the ICON sibling owns the edit leg (Q2142 seam);
    // the LABEL sibling (Q2145) shares the guard but has NO edit
    // seam — the asymmetry is the JS's (witnessed here by the edit
    // leg firing; the label bin pins the absence).
    let edit_fired = Cell::new(false);
    on_zen_tab_icon_changed(1, 2, |_| true, |_| edit_fired.set(true), |_, _| ());
    assert!(edit_fired.get());
    // the label sibling's signature carries no edit seam at all —
    // its own bin (zen_sessionstore_on_zen_tab_label_changed_tests)
    // pins the four-seam shape.
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: stable answers, no drift.
    for i in 0..1000 {
        let visible = i % 2 == 0;
        let mut expect_order = Vec::new();
        let expect_fired = ref_on_icon(visible, &mut expect_order);
        let (order, _, del) = port_run(i, i + 1, visible);
        let expect_order_str: Vec<String> = expect_order.into_iter().map(String::from).collect();
        assert_eq!(order, expect_order_str, "case {i}");
        assert_eq!(del.is_some(), expect_fired, "case {i}");
        if let Some((_, f)) = del {
            assert_eq!(f, 2, "case {i}");
        }
    }
}
