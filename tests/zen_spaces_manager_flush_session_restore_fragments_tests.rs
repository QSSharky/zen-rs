// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `flushSessionRestoreFragments()` —
// `src/zen/spaces/ZenSpaceManager.mjs:579` (Q2661 — the scan-pair
// half of B223; the sibling `visibleTabsFound()` (Q2760, :3032) is
// covered by zen_spaces_manager_visible_tabs_found_tests.rs).
// Citation: ZenSpaceManager.mjs:579 — the queue row Q2661 (own
// line, exact, no range). Pins from probe b223_probe.js P1
// (Node host-language reimplementation; NOT original-code runs).
// Complexity 18 ≤ 20 — the floor-7 test set (the GOAL §3 rule);
// F1-F10 pins fold into 8 tests.
use rewritten_rust::zen::spaces::flush_session_restore_fragments;
use std::cell::{Cell, RefCell};

type Holder = Option<Vec<(u64, u64)>>;

// F1: холдер None (поле null до begin) -> ранний выход; ВСЕ леги
// НОЛЬ (гейт :580-582).
#[test]
fn f1_null_holder_all_legs_zero() {
    let cnt = Cell::new(0u32);
    let mut holder: Holder = None;
    flush_session_restore_fragments(
        &mut holder,
        |_| {
            cnt.set(cnt.get() + 1);
            Some(0)
        },
        |_, _, _| cnt.set(cnt.get() + 1),
        |_, _| {
            cnt.set(cnt.get() + 1);
            Some(0)
        },
        |_| cnt.set(cnt.get() + 1),
        || cnt.set(cnt.get() + 1),
    );
    assert_eq!(cnt.get(), 0);
}

// F2: пустой список (empty Map TRUTHY) -> гейт ПРОШЁЛ: цикл 0 раз,
// invalidate ОДИН раз, check НОЛЬ, холдер сброшен (:583/:591/:595).
#[test]
fn f2_empty_holder_gate_passes() {
    let inv = Cell::new(0u32);
    let chk = Cell::new(0u32);
    let mut holder: Holder = Some(Vec::new());
    flush_session_restore_fragments(
        &mut holder,
        |_| Some(0),
        |_, _, _| {},
        |_, _| Some(0),
        |_| chk.set(chk.get() + 1),
        || inv.set(inv.get() + 1),
    );
    assert_eq!(inv.get(), 1);
    assert_eq!(chk.get(), 0);
    assert_eq!(holder, None);
}

// F3+F8: одна пара — полная последовательность anchor -> insert ->
// closest -> check -> invalidate; холдер сброшен в ноль.
#[test]
fn f3_one_pair_full_sequence_and_reset() {
    let seq = RefCell::new(Vec::<String>::new());
    let mut holder: Holder = Some(vec![(1, 11)]);
    flush_session_restore_fragments(
        &mut holder,
        |c| {
            seq.borrow_mut().push(format!("anchor{c}"));
            Some(21)
        },
        |c, f, a| {
            let a = a.map_or_else(|| "null".to_string(), |x| x.to_string());
            seq.borrow_mut().push(format!("insert{c}:{f}:{a}"));
        },
        |c, n| {
            seq.borrow_mut().push(format!("closest{c}:{n}"));
            Some(31)
        },
        |s| seq.borrow_mut().push(format!("check{s}")),
        || seq.borrow_mut().push("inv".to_string()),
    );
    assert_eq!(
        seq.borrow().join(","),
        "anchor1,insert1:11:21,closest1:zen-workspace,check31,inv"
    );
    assert_eq!(holder, None);
}

// F4: closest None -> накопления НЕТ; check НОЛЬ; invalidate ЕСТЬ
// (:586-589/:595).
#[test]
fn f4_closest_null_no_check() {
    let chk = Cell::new(0u32);
    let inv = Cell::new(0u32);
    let mut holder: Holder = Some(vec![(1, 11)]);
    flush_session_restore_fragments(
        &mut holder,
        |_| Some(0),
        |_, _, _| {},
        |_, _| None,
        |_| chk.set(chk.get() + 1),
        || inv.set(inv.get() + 1),
    );
    assert_eq!(chk.get(), 0);
    assert_eq!(inv.get(), 1);
}

// F5+F6: Set-зеркало — ДВЕ пары в ОДИН space -> check ОДИН раз
// (дедуп); spaces [s2, s1] -> порядок s2, s1 (insertion order).
#[test]
fn f5_f6_set_dedup_and_order() {
    // Dedup: оба контейнера -> space 7.
    let chk_a = RefCell::new(Vec::<u64>::new());
    let mut holder_a: Holder = Some(vec![(1, 11), (2, 22)]);
    flush_session_restore_fragments(
        &mut holder_a,
        |_| Some(0),
        |_, _, _| {},
        |_, _| Some(7),
        |s| chk_a.borrow_mut().push(s),
        || {},
    );
    assert_eq!(
        chk_a
            .borrow()
            .iter()
            .map(|x| x.to_string())
            .collect::<Vec<String>>()
            .join(","),
        "7"
    );
    // Insertion order: c1 -> 2, c2 -> 1.
    let chk_b = RefCell::new(Vec::<u64>::new());
    let mut holder_b: Holder = Some(vec![(1, 11), (2, 22)]);
    flush_session_restore_fragments(
        &mut holder_b,
        |_| Some(0),
        |_, _, _| {},
        |c, _| Some(if c == 1 { 2 } else { 1 }),
        |s| chk_b.borrow_mut().push(s),
        || {},
    );
    assert_eq!(
        chk_b
            .borrow()
            .iter()
            .map(|x| x.to_string())
            .collect::<Vec<String>>()
            .join(","),
        "2,1"
    );
}

// F7: anchor None -> insert_before получает None (append
// host-side — докуп Q2663 :613-621).
#[test]
fn f7_anchor_null_appends() {
    let anchor_none = Cell::new(false);
    let mut holder: Holder = Some(vec![(1, 11)]);
    flush_session_restore_fragments(
        &mut holder,
        |_| None,
        |_, _, a| anchor_none.set(a.is_none()),
        |_, _| None,
        |_| {},
        || {},
    );
    assert!(anchor_none.get());
}

// F10: VERBATIM «zen-workspace» в closest + порядок итерации =
// порядок пар (:586/:584).
#[test]
fn f10_closest_name_and_iteration_order() {
    let names = RefCell::new(Vec::<String>::new());
    let containers = RefCell::new(Vec::<u64>::new());
    let mut holder: Holder = Some(vec![(5, 55), (6, 66)]);
    flush_session_restore_fragments(
        &mut holder,
        |_| Some(0),
        |_, _, _| {},
        |c, n| {
            containers.borrow_mut().push(c);
            names.borrow_mut().push(n.to_string());
            None
        },
        |_| {},
        || {},
    );
    assert_eq!(names.borrow().join(","), "zen-workspace,zen-workspace");
    assert_eq!(
        containers
            .borrow()
            .iter()
            .map(|x| x.to_string())
            .collect::<Vec<String>>()
            .join(","),
        "5,6"
    );
}

// F9: PURE — два идентичных прогона дают идентичные логи
// (join-discipline, b208/b209).
#[test]
fn f8_pure() {
    let p1 = RefCell::new(Vec::<String>::new());
    let p2 = RefCell::new(Vec::<String>::new());
    let run = |sink: &RefCell<Vec<String>>| {
        let mut holder: Holder = Some(vec![(1, 11), (2, 22)]);
        flush_session_restore_fragments(
            &mut holder,
            |c| {
                sink.borrow_mut().push(format!("a{c}"));
                Some(0)
            },
            |c, f, a| sink.borrow_mut().push(format!("i{c}{f}{}", a.unwrap_or(0))),
            |c, n| {
                sink.borrow_mut().push(format!("c{c}{n}"));
                Some(0)
            },
            |s| sink.borrow_mut().push(format!("k{s}")),
            || sink.borrow_mut().push("v".to_string()),
        );
    };
    run(&p1);
    run(&p2);
    assert_eq!(p1.borrow().join(","), p2.borrow().join(","));
}
