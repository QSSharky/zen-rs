// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B233 (2026-12-27): backs queue Q2136 setPinnedTabState —
// original src/zen/sessionstore/ZenWindowSync.sys.mjs:1301. Ground
// truth: probe b233_probe.js 14/14 (pins P1.1-P1.7). The pair
// sibling (Q2142 maybeEditAllTabsEntryImage) is covered by
// zen_window_sync_maybe_edit_all_tabs_entry_image_tests.rs.
// Complexity 20 <= 20 — the floor-7 test set (the GOAL §3 rule);
// the 7 P1 pins fold 1:1. State: Rc<RefCell> leg logs (b224-b232
// lessons; bind-first for every tail borrow — the E0597 lesson).
use rewritten_rust::zen::sessionstore::zen_window_sync::set_pinned_tab_state;
use std::cell::RefCell;
use std::rc::Rc;

// The ported log (Q2099) payload shape: prefix + args.
const PREFIX: &str = "ZenWindowSync:";

type Log = Rc<RefCell<(Vec<String>, Vec<(u64, Option<u64>, Option<u64>)>)>>;

fn state() -> Log {
    Rc::new(RefCell::new((Vec::new(), Vec::new())))
}

fn entries(n: u64) -> Vec<u64> {
    (10..10 + n).collect()
}

fn run(
    st: &Log,
    tab_id: u64,
    g_should_log: bool,
    ents: Vec<u64>,
    index: Option<i64>,
    image: Option<u64>,
) {
    let s = st.clone();
    let s2 = st.clone();
    set_pinned_tab_state(
        tab_id,
        g_should_log,
        move |payload| s.borrow_mut().0.extend(payload),
        move |_tab| (ents, index),
        image,
        move |t, e, i| s2.borrow_mut().1.push((t, e, i)),
    );
}

// P1.1: index=Some(2) + 5 entries -> 2 -> -- -> 1 -> min(1,4)=1 ->
// entries[1] = 11.
#[test]
fn t1_index_some_path() {
    let st = state();
    run(&st, 42, false, entries(5), Some(2), None);
    let legs = st.borrow().1.clone();
    assert_eq!(legs, vec![(42, Some(11), None)]);
}

// P1.2: index=None (non-number) + 5 entries -> length 5 -> -- -> 4:
// entries[4] = 14 (the LAST).
#[test]
fn t2_index_none_path() {
    let st = state();
    run(&st, 42, false, entries(5), None, None);
    let legs = st.borrow().1.clone();
    assert_eq!(legs, vec![(42, Some(14), None)]);
}

// P1.3: MIN clamp — index=100 + 3 entries -> 99 -> min(99, 2) = 2.
#[test]
fn t3_min_clamp() {
    let st = state();
    run(&st, 42, false, entries(3), Some(100), None);
    let legs = st.borrow().1.clone();
    assert_eq!(legs, vec![(42, Some(12), None)]);
}

// P1.4: MAX clamp — index=0 + 3 entries -> -1 -> min(-1,2)=-1 -> 0.
#[test]
fn t4_max_clamp() {
    let st = state();
    run(&st, 42, false, entries(3), Some(0), None);
    let legs = st.borrow().1.clone();
    assert_eq!(legs, vec![(42, Some(10), None)]);
}

// P1.5: EMPTY entries — the ?? null fallback (both index paths):
// entries[0] undefined -> None.
#[test]
fn t5_empty_entries_null() {
    let st = state();
    run(&st, 42, false, entries(0), Some(0), None);
    run(&st, 42, false, entries(0), None, None);
    let legs = st.borrow().1.clone();
    assert_eq!(legs, vec![(42, None, None), (42, None, None)]);
}

// P1.6: the LOG message witness (:1303 template VERBATIM + the
// family prefix) and the gate (false -> SILENCE).
#[test]
fn t6_log_message_verbatim() {
    let st = state();
    run(&st, 7, true, entries(2), Some(1), None);
    let payload = st.borrow().0.clone();
    assert_eq!(
        payload,
        vec![
            PREFIX.to_string(),
            "Setting pinned initial state for tab 7".to_string()
        ]
    );
    let st2 = state();
    run(&st2, 7, false, entries(2), Some(1), None);
    assert!(st2.borrow().0.is_empty(), "gate=false -> silence");
}

// P1.7: PURE — two identical runs equal (payload + legs); the image
// passthrough rides unchanged.
#[test]
fn t7_pure() {
    let a = state();
    run(&a, 9, true, entries(4), Some(3), Some(77));
    let b = state();
    run(&b, 9, true, entries(4), Some(3), Some(77));
    assert_eq!(a.borrow().clone(), b.borrow().clone(), "PURE");
    let legs = a.borrow().1.clone();
    assert_eq!(legs, vec![(9, Some(12), Some(77))], "index 3 -> -- -> 2");
}
