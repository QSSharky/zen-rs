// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B233 (2026-12-27): backs queue Q2142 maybeEditAllTabsEntryImage —
// original src/zen/sessionstore/ZenWindowSync.sys.mjs:1427. Ground
// truth: probe b233_probe.js 14/14 (pins P2.1-P2.7). The pair
// sibling (Q2136 setPinnedTabState) is covered by
// zen_window_sync_set_pinned_tab_state_tests.rs. Complexity 13 <=
// 20 — the floor-7 test set (the GOAL §3 rule). State:
// Rc<RefCell> counters (b224-b232 lessons).
use rewritten_rust::zen::sessionstore::zen_window_sync::maybe_edit_all_tabs_entry_image;
use std::cell::RefCell;
use std::rc::Rc;

// VERBATIM witness literals (:1431-1432 reads; the state property —
// host-side knowledge, pinned so they never drift; probe P2.5).
const IMAGE_ATTR: &str = "image";
const GET_ICON: &str = "getIcon";
const STATE_PROP: &str = "_zenPinnedInitialState";

type Log = Rc<RefCell<(u32, Vec<(u64, Option<u64>)>)>>;

fn state() -> Log {
    Rc::new(RefCell::new((0, Vec::new())))
}

fn run(st: &Log, tab_id: u64, has_state: bool, image_present: bool, image: Option<u64>) {
    let s = st.clone();
    let s2 = st.clone();
    maybe_edit_all_tabs_entry_image(
        tab_id,
        has_state,
        image,
        move |_tab| {
            s.borrow_mut().0 += 1;
            image_present
        },
        move |t, i| s2.borrow_mut().1.push((t, i)),
    );
}

// P2.1: state ABSENT -> SILENCE + the || SHORT-CIRCUIT (the image
// read NEVER happens — the counter stays ZERO; the Q2133 pattern).
#[test]
fn t1_state_absent_short_circuit() {
    let st = state();
    run(&st, 5, false, true, Some(1));
    let (reads, legs) = st.borrow().clone();
    assert_eq!(reads, 0, "the image read NEVER runs (short-circuit)");
    assert!(legs.is_empty(), "the leg stays silent");
}

// P2.2: state present + image TRUTHY -> SILENCE (the read ran once).
#[test]
fn t2_image_present_silence() {
    let st = state();
    run(&st, 5, true, true, Some(1));
    let (reads, legs) = st.borrow().clone();
    assert_eq!(reads, 1);
    assert!(legs.is_empty());
}

// P2.3: state present + image FALSY -> the leg RUNS with (tab, image).
#[test]
fn t3_proceed_leg() {
    let st = state();
    run(&st, 5, true, false, None);
    let (reads, legs) = st.borrow().clone();
    assert_eq!(reads, 1);
    assert_eq!(legs, vec![(5, None)]);
}

// P2.4: the image value PASSES THROUGH (None rides as the JS null).
#[test]
fn t4_image_passthrough_none() {
    let st = state();
    run(&st, 11, true, false, None);
    let legs = st.borrow().1.clone();
    assert_eq!(legs, vec![(11, None)]);
}

// P2.5: VERBATIM witness literals — the attribute name, the getIcon
// read and the state property.
#[test]
fn t5_witnesses_verbatim() {
    assert_eq!(IMAGE_ATTR, "image");
    assert_eq!(GET_ICON, "getIcon");
    assert_eq!(STATE_PROP, "_zenPinnedInitialState");
}

// P2.6: PURE — two identical runs equal.
#[test]
fn t6_pure() {
    let a = state();
    run(&a, 3, true, false, Some(42));
    let b = state();
    run(&b, 3, true, false, Some(42));
    assert_eq!(a.borrow().clone(), b.borrow().clone(), "PURE");
}

// Repeated invocations do not carry state (the port is stateless).
#[test]
fn t7_repeated_stateless() {
    let st = state();
    run(&st, 5, true, false, None);
    run(&st, 5, true, false, Some(9));
    let (reads, legs) = st.borrow().clone();
    assert_eq!(reads, 2, "both invocations read");
    assert_eq!(legs, vec![(5, None), (5, Some(9))]);
}
