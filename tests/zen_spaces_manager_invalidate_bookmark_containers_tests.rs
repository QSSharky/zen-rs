// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `_invalidateBookmarkContainers()` —
// `src/zen/spaces/ZenSpaceManager.mjs:2828` (Q2752 — the
// invalidation half of the B218 pair; the sibling
// `#propagateWorkspaceData` (Q2706, :1556) is covered by
// zen_spaces_manager_propagate_workspace_data_tests.rs). The name
// is UNIQUE on the original side — the name-match confirms the row.
// Citations: ZenSpaceManager.mjs:2828 — the queue row Q2752 (own
// line, exact, no range). Pins from probe b218_probe.js P1 (Node
// host-language reimplementation; NOT original-code runs).
// Canonical name: invalidate_bookmark_containers — the precheck
// tokenizer strips the leading underscore. Complexity 10 ≤ 20 — the
// floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::spaces::invalidate_bookmark_containers;

// I1: КАЖДОЕ меню -> getElementById с id-строкой (:2829-2830 —
// порядок списка).
#[test]
fn i1_every_menu_looked_up() {
    let ids = std::cell::RefCell::new(Vec::<String>::new());
    invalidate_bookmark_containers(
        &["m1".to_string(), "m2".to_string()],
        |id| {
            ids.borrow_mut().push(id.to_string());
            None
        },
        |_e| true,
        |_e| 0,
        |_pv| 0,
        |_pv, _rn| {},
        || {},
    );
    assert_eq!(*ids.borrow(), ["m1", "m2"]);
}

// I2: element NULL -> skip; цикл ПРОДОЛЖАЕТСЯ (:2831 guard).
#[test]
fn i2_null_element_skipped_loop_continues() {
    let seen = std::cell::RefCell::new(Vec::<u64>::new());
    invalidate_bookmark_containers(
        &["a".to_string(), "b".to_string(), "c".to_string()],
        |id| if id == "b" { None } else { Some(1) },
        |_e| true,
        |el| {
            seen.borrow_mut().push(el);
            7
        },
        |_pv| 0,
        |_pv, _rn| {},
        || {},
    );
    assert_eq!(*seen.borrow(), [1u64, 1]);
}

// I3: _placesView falsy (guard false) -> skip invalidate; цикл
// продолжается (:2831).
#[test]
fn i3_null_places_view_skipped() {
    let inv = std::cell::RefCell::new(Vec::<u64>::new());
    invalidate_bookmark_containers(
        &["a".to_string(), "b".to_string()],
        |_id| Some(1),
        |_e| false,
        |_e| 7,
        |_pv| 0,
        |pv, _rn| inv.borrow_mut().push(pv),
        || {},
    );
    assert!(inv.borrow().is_empty());
}

// I4: invalidate(placesView, _resultNode) — сквозная передача
// (:2832-2833).
#[test]
fn i4_invalidate_passthrough() {
    let pairs = std::cell::RefCell::new(Vec::<String>::new());
    invalidate_bookmark_containers(
        &["a".to_string()],
        |_id| Some(5),
        |_e| true,
        |_e| 77,
        |_pv| 99,
        |pv, rn| pairs.borrow_mut().push(format!("{pv}:{rn}")),
        || {},
    );
    assert_eq!(*pairs.borrow(), ["77:99"]);
}

// I5: ПУСТОЙ список меню -> ноль getElementById (:2829).
#[test]
fn i5_empty_menus_zero_lookups() {
    let lookups = std::cell::Cell::new(0u32);
    invalidate_bookmark_containers(
        &[],
        |_id| {
            lookups.set(lookups.get() + 1);
            Some(1)
        },
        |_e| true,
        |_e| 7,
        |_pv| 0,
        |_pv, _rn| {},
        || {},
    );
    assert_eq!(lookups.get(), 0);
}

// I6: хвост BookmarkingUI — ВСЕГДА и РОВНО ОДИН раз (:2836 —
// без guard: и на пустом списке, и при пропусках).
#[test]
fn i6_tail_unconditional_once() {
    let tail = std::cell::Cell::new(0u32);
    invalidate_bookmark_containers(
        &[],
        |_id| Some(1),
        |_e| true,
        |_e| 7,
        |_pv| 0,
        |_pv, _rn| {},
        || {
            tail.set(tail.get() + 1);
        },
    );
    assert_eq!(tail.get(), 1);
    invalidate_bookmark_containers(
        &["a".to_string()],
        |_id| None,
        |_e| true,
        |_e| 7,
        |_pv| 0,
        |_pv, _rn| {},
        || {
            tail.set(tail.get() + 1);
        },
    );
    assert_eq!(tail.get(), 2);
}

// I7: порядок итерации сохранён (:2829 — индексный for с кэшем len).
#[test]
fn i7_order_preserved() {
    let per_menu = std::cell::RefCell::new(Vec::<String>::new());
    invalidate_bookmark_containers(
        &["x".to_string(), "y".to_string(), "z".to_string()],
        |id| {
            per_menu.borrow_mut().push(id.to_string());
            Some(1)
        },
        |_e| true,
        |_e| 7,
        |_pv| 0,
        |_pv, _rn| {},
        || {},
    );
    assert_eq!(*per_menu.borrow(), ["x", "y", "z"]);
}

// I8: PURE — два прогона идентичны (полная последовательность ног).
#[test]
fn i8_pure_two_runs() {
    let p1 = std::cell::RefCell::new(Vec::<String>::new());
    let p2 = std::cell::RefCell::new(Vec::<String>::new());
    let run = |sink: &std::cell::RefCell<Vec<String>>| {
        invalidate_bookmark_containers(
            &["a".to_string(), "b".to_string()],
            |id| {
                sink.borrow_mut().push(format!("g:{id}"));
                Some(1)
            },
            |_e| true,
            |_e| 7,
            |_pv| 9,
            |pv, rn| sink.borrow_mut().push(format!("i:{pv}:{rn}")),
            || sink.borrow_mut().push("t".to_string()),
        );
    };
    run(&p1);
    run(&p2);
    assert_eq!(*p1.borrow(), *p2.borrow());
}
