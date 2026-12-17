// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_ZenTabLabelChanged(aEvent)` —
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1496` (Q2145 — size
// 7): the SAME `?._zenContentsVisible` guard as Q2144 + the
// delegate with SYNC_FLAG_LABEL — NO edit leg. Citation:
// ZenWindowSync.sys.mjs:1496 — the queue row Q2145 (own line, exact,
// no range). Pins from probe b196_probe.js P7 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::sessionstore::on_zen_tab_label_changed;
use std::cell::Cell;

/// The IN-TEST reference — an independent guard+delegate model (no
/// edit leg). Returns the flags the delegate saw (None = skipped).
fn ref_on_label(visible: bool) -> Option<u32> {
    // JS: if (!aEvent.target?._zenContentsVisible) { return; }
    if !visible {
        return None;
    }
    // JS: return this.#delegateGenericSyncEvent(aEvent, SYNC_FLAG_LABEL);
    Some(1)
}

/// Runs the port; returns (delegate seen (event, flags), delegate
/// call count).
fn port_run(event: u64, target: u64, visible: bool) -> (Option<(u64, u32)>, usize) {
    let del_seen = Cell::new(None::<(u64, u32)>);
    let calls = Cell::new(0);
    on_zen_tab_label_changed(
        event,
        target,
        |_| visible,
        |e, f| {
            del_seen.set(Some((e, f)));
            calls.set(calls.get() + 1);
        },
    );
    (del_seen.get(), calls.get())
}

#[test]
fn unit_falsy_early_delegate_never_runs() {
    // P7: falsy guard (false OR absent target — the host models the
    // optional chain as falsy) — the delegate NEVER runs.
    let (del, calls) = port_run(1, 2, false);
    assert_eq!(del, None);
    assert_eq!(calls, 0);
}

#[test]
fn unit_truthy_delegate_label_flag_verbatim() {
    // P7: truthy guard — the delegate sees the VERBATIM LABEL flag
    // (1 — ZenWindowSync.sys.mjs:81 `1 << 0`).
    let (del, calls) = port_run(11, 22, true);
    assert_eq!(del, Some((11, 1)));
    assert_eq!(calls, 1);
    assert_eq!(
        rewritten_rust::zen::sessionstore::zen_window_sync_handlers::SYNC_FLAG_LABEL,
        1
    );
}

#[test]
fn unit_delegate_receives_event_handle() {
    // The delegate receives the EVENT handle (the target flows only
    // through the guard — JS passes `aEvent`, not the target).
    let (del, _) = port_run(100, 200, true);
    assert_eq!(del, Some((100, 1)));
}

#[test]
fn unit_four_seam_signature_no_edit_leg() {
    // Family pin: the signature carries FOUR seams — event, target,
    // contents_visible, delegate — and NO edit seam (the ICON
    // sibling Q2144 has five). The asymmetry is the JS's: label
    // changes need no all-tabs entry edit.
    let del = Cell::new(0);
    on_zen_tab_label_changed(3, 4, |_| true, |_, _| del.set(del.get() + 1));
    assert_eq!(del.get(), 1);
    // contrast witness: the icon sibling's five-seam shape lives in
    // its own bin (zen_sessionstore_on_zen_tab_icon_changed_tests).
}

#[test]
fn unit_security_edge_handles_no_panic() {
    // Security pin: extreme handles never panic (opaque inputs).
    for pair in [(0u64, 0u64), (u64::MAX, u64::MAX)] {
        let del = Cell::new(None::<(u64, u32)>);
        on_zen_tab_label_changed(pair.0, pair.1, |_| true, |e, f| del.set(Some((e, f))));
        assert_eq!(del.get(), Some((pair.0, 1)));
    }
}

#[test]
fn family_pair_icon_sends_two_label_sends_one() {
    // Family pin: the two guard-siblings send DISTINCT flags —
    // ICON=2 (Q2144) vs LABEL=1 (Q2145): the literals never
    // collapse; both share the guard truth table.
    let icon_flags = Cell::new(u32::MAX);
    rewritten_rust::zen::sessionstore::on_zen_tab_icon_changed(
        1,
        2,
        |_| true,
        |_| (),
        |_, f| icon_flags.set(f),
    );
    let (label_del, _) = port_run(1, 2, true);
    assert_eq!(icon_flags.get(), 2);
    assert_eq!(label_del, Some((1, 1)));
    assert_ne!(icon_flags.get(), 1);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: stable answers, no drift.
    for i in 0..1000 {
        let visible = i % 3 != 0;
        let expect = ref_on_label(visible);
        let (del, calls) = port_run(i, i + 1, visible);
        let expect_del = expect.map(|f| (i, f));
        assert_eq!(del, expect_del, "case {i}");
        assert_eq!(calls, usize::from(expect.is_some()), "case {i}");
    }
}
