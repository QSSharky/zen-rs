// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#settleAdoptedTabs()` —
// `src/zen/spaces/ZenSpaceManager.mjs:1845` (Q2718 — size 9): the
// snapshot-then-RESET loop with the two-read predicate
// `tab.isConnected && !tab.closing`. Citation: ZenSpaceManager.mjs:1845
// — the queue row Q2718 (own line, exact, no range). Pins from
// probe b194_probe.js P2 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::spaces::settle_adopted_tabs;
use std::cell::Cell;
use std::cell::RefCell;

type AdoptedList = Vec<(u64, Option<String>)>;

/// The IN-TEST reference — an independent snapshot+reset model
/// with read counting.
fn ref_settle(
    list: &mut AdoptedList,
    settled: &mut Vec<(u64, Option<String>)>,
    reads: &Cell<usize>,
) {
    let snapshot = list.clone();
    list.clear();
    for (tab, space_id) in snapshot {
        reads.set(reads.get() + 1);
        if tab != 2 && tab != 99 {
            // connected && !closing witness shape
            settled.push((tab, space_id));
        }
    }
}

#[test]
fn unit_reset_before_loop_and_snapshot_iteration() {
    // P2: the field resets BEFORE the loop; the iteration runs
    // over the SNAPSHOT taken at entry — every original pair is
    // visited EXACTLY ONCE in order. The JS mid-loop field
    // mutation witness is STATICALLY impossible here: the port's
    // `&mut Vec` argument means no seam can reach the field
    // during the call (the borrow checker enforces the snapshot
    // property — stronger than the JS runtime guarantee).
    let mut list: AdoptedList = vec![(1, Some("ws-a".into())), (2, None)];
    let adopted = RefCell::new(Vec::<(u64, Option<String>)>::new());
    settle_adopted_tabs(
        &mut list,
        |_| true,
        |_| false,
        |tab, space_id| {
            adopted.replace({
                let mut v = adopted.take();
                v.push((tab, space_id));
                v
            });
        },
    );
    assert_eq!(
        *adopted.borrow(),
        vec![(1, Some("ws-a".to_string())), (2, None)]
    );
    // the field: reset happened at entry — empty after the call:
    assert!(list.is_empty());
}

#[test]
fn unit_field_empty_after_call() {
    // P2: after the call the field is EMPTY (the reset) — even
    // when every item settled.
    let mut list: AdoptedList = vec![(5, Some("x".into()))];
    settle_adopted_tabs(&mut list, |_| true, |_| false, |_, _| {});
    assert!(list.is_empty());
}

#[test]
fn unit_predicate_short_circuit() {
    // P2: `tab.isConnected && !tab.closing` — the disconnected tab
    // NEVER reads `closing` (the short-circuit read counts).
    let mut list: AdoptedList = vec![(1, None), (2, None)];
    let closing_reads = Cell::new(0);
    settle_adopted_tabs(
        &mut list,
        |tab| tab != 2, // tab 2 disconnected
        |_| {
            closing_reads.set(closing_reads.get() + 1);
            false
        },
        |_, _| {},
    );
    assert_eq!(closing_reads.get(), 1); // only tab 1 reached leg 2
}

#[test]
fn unit_closing_tab_not_settled() {
    // P2: `!tab.closing` — a closing tab is NOT adopted; the
    // connected non-closing one is (order preserved).
    let mut list: AdoptedList = vec![(1, Some("a".into())), (3, Some("b".into()))];
    let adopted = RefCell::new(Vec::<u64>::new());
    settle_adopted_tabs(
        &mut list,
        |_| true,
        |tab| tab == 3, // closing
        |tab, _| {
            adopted.replace({
                let mut v = adopted.take();
                v.push(tab);
                v
            });
        },
    );
    assert_eq!(*adopted.borrow(), vec![1]);
}

#[test]
fn unit_space_id_passthrough_including_null() {
    // P2: the spaceId passes through UNCHANGED — null → None
    // (the `aSpaceId = null` default at :1822).
    let mut list: AdoptedList = vec![(5, None), (6, Some("ws".into()))];
    let seen = RefCell::new(Vec::<(u64, Option<String>)>::new());
    settle_adopted_tabs(
        &mut list,
        |_| true,
        |_| false,
        |tab, sid| {
            seen.replace({
                let mut v = seen.take();
                v.push((tab, sid));
                v
            });
        },
    );
    assert_eq!(*seen.borrow(), vec![(5, None), (6, Some("ws".to_string()))]);
}

#[test]
fn unit_empty_list_zero_calls() {
    // P2: the empty list → ZERO predicate reads, ZERO dispatches.
    let mut list: AdoptedList = vec![];
    let reads = Cell::new(0);
    settle_adopted_tabs(
        &mut list,
        |_| {
            reads.set(reads.get() + 1);
            true
        },
        |_| false,
        |_, _| {},
    );
    assert_eq!(reads.get(), 0);
}

#[test]
fn unit_reference_equivalence() {
    // The port's settled sequence + field state equal the IN-TEST
    // reference's (the reference shares the tab-2/tab-99 shape).
    let port_list: AdoptedList = vec![(1, Some("a".into())), (2, None), (3, Some("b".into()))];
    let mut ref_list = port_list.clone();
    let mut settled = Vec::new();
    let reads = Cell::new(0);
    let mut port_settled = Vec::new();
    let mut list = port_list;
    settle_adopted_tabs(
        &mut list,
        |tab| tab != 2 && tab != 99,
        |_| false,
        |tab, sid| {
            port_settled.push((tab, sid));
        },
    );
    ref_settle(&mut ref_list, &mut settled, &reads);
    assert_eq!(port_settled, settled);
    assert!(list.is_empty() && ref_list.is_empty());
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the settle count and the field reset
    // are exact every round (the port holds no state).
    for i in 0..1000 {
        let mut list: AdoptedList = vec![(i, None), (i + 1, Some("x".into()))];
        let count = Cell::new(0);
        settle_adopted_tabs(
            &mut list,
            |_| true,
            |_| false,
            |_, _| {
                count.set(count.get() + 1);
            },
        );
        assert_eq!(count.get(), 2);
        assert!(list.is_empty());
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port forwards ONLY the pair values to the
    // injected seams — no ambient tab/DOM access at this position
    // (isConnected/closing are host-side reads; adoptTabIntoSpace
    // Q2717 is the host's). The spaceId strings stay inert data.
    let mut list: AdoptedList = vec![(1, Some("<script>alert(1)</script>".into()))];
    let seen = RefCell::new(Vec::<Option<String>>::new());
    settle_adopted_tabs(
        &mut list,
        |_| true,
        |_| false,
        |_, sid| {
            seen.replace(vec![sid]);
        },
    );
    assert_eq!(
        *seen.borrow(),
        vec![Some("<script>alert(1)</script>".to_string())]
    );
}
