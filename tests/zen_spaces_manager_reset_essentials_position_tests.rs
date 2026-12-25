// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `resetEssentialsPosition()` —
// `src/zen/spaces/ZenSpaceManager.mjs:2295` (Q2738 — the
// essentials-reset half of the B216 constant-contract pair). The
// name is UNIQUE on the original side — the name-match confirms
// the row. The sibling `#fireSpaceUIUpdate` (Q2750, :2813) is
// covered by zen_spaces_manager_fire_space_uiupdate_tests.rs.
// Citations: ZenSpaceManager.mjs:2295 — the queue row Q2738
// (own line, exact, no range). Pins from probe b216_probe.js P2
// (Node host-language reimplementation; NOT original-code runs).
// Complexity 7 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::spaces::reset_essentials_position;

// E1: селектор «#zen-essentials .zen-essentials-container» VERBATIM (:2297).
#[test]
fn e1_selector_verbatim() {
    let sels = std::cell::RefCell::new(Vec::<String>::new());
    reset_essentials_position(
        |s| {
            sels.borrow_mut().push(s.to_string());
            Vec::new()
        },
        |_, _| {},
    );
    assert_eq!(
        *sels.borrow(),
        ["#zen-essentials .zen-essentials-container"]
    );
}

// E2: на каждый контейнер — вызов с «transform» (:2299).
#[test]
fn e2_per_container_transform() {
    let pairs = std::cell::RefCell::new(Vec::<String>::new());
    reset_essentials_position(
        |_sel| vec![10u64, 20, 30],
        |h, p| pairs.borrow_mut().push(format!("{}:{}", h, p)),
    );
    assert_eq!(
        *pairs.borrow(),
        ["10:transform", "20:transform", "30:transform"]
    );
}

// E3: порядок итерации сохранён (for..of :2296).
#[test]
fn e3_iteration_order() {
    let order = std::cell::RefCell::new(Vec::<u64>::new());
    reset_essentials_position(|_sel| vec![7u64, 3, 9], |h, _| order.borrow_mut().push(h));
    assert_eq!(*order.borrow(), [7, 3, 9]);
}

// E4: ПУСТОЙ набор -> ноль вызовов remove.
#[test]
fn e4_empty_zero_removes() {
    let removed = std::cell::Cell::new(0u32);
    reset_essentials_position(|_sel| Vec::new(), |_, _| removed.set(removed.get() + 1));
    assert_eq!(removed.get(), 0);
}

// E5: РОВНО ОДИН вызов на контейнер (нет дублей).
#[test]
fn e5_one_call_per_item() {
    let counts = std::cell::RefCell::new(vec![0u32; 2]);
    reset_essentials_position(
        |_sel| vec![0u64, 0, 1],
        |h, _| {
            let idx = usize::try_from(h).expect("handle fits usize");
            counts.borrow_mut()[idx] += 1;
        },
    );
    assert_eq!(*counts.borrow(), [2, 1]);
}

// E6: PURE — два прогона -> идентичные последовательности.
#[test]
fn e6_pure_two_runs() {
    let p1 = std::cell::RefCell::new(Vec::<u64>::new());
    let p2 = std::cell::RefCell::new(Vec::<u64>::new());
    reset_essentials_position(|_sel| vec![5u64, 6], |h, _| p1.borrow_mut().push(h));
    reset_essentials_position(|_sel| vec![5u64, 6], |h, _| p2.borrow_mut().push(h));
    assert_eq!(*p1.borrow(), *p2.borrow());
}

// E7: «transform» VERBATIM в КАЖДОМ вызове (не только первый).
#[test]
fn e7_transform_every_call() {
    let props = std::cell::RefCell::new(Vec::<String>::new());
    reset_essentials_position(
        |_sel| vec![1u64, 2, 3],
        |_, p| props.borrow_mut().push(p.to_string()),
    );
    assert_eq!(*props.borrow(), ["transform", "transform", "transform"]);
}
