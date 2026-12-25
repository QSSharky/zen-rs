// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#fireSpaceUIUpdate()` —
// `src/zen/spaces/ZenSpaceManager.mjs:2813` (Q2750 — the
// event-dispatch half of the B216 constant-contract pair; the name
// is UNIQUE on the original side — the name-match confirms the
// row). The sibling `resetEssentialsPosition` (Q2738, :2295) is
// covered by zen_spaces_manager_reset_essentials_position_tests.rs.
// Citations: ZenSpaceManager.mjs:2813 — the queue row Q2750
// (own line, exact, no range). Pins from probe b216_probe.js P1
// (Node host-language reimplementation; NOT original-code runs).
// Canonical name: fire_space_uiupdate — the precheck tokenizer
// collapses UI+Update into ONE token. Complexity 8 ≤ 20 — the
// floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::spaces::fire_space_uiupdate;

// U1: имя события «ZenWorkspacesUIUpdate» VERBATIM (:2815).
#[test]
fn u1_event_name_verbatim() {
    let seen = std::cell::RefCell::new(Vec::<String>::new());
    fire_space_uiupdate(0, |name, _, _| seen.borrow_mut().push(name.to_string()));
    assert_eq!(*seen.borrow(), ["ZenWorkspacesUIUpdate"]);
}

// U2: bubbles === true VERBATIM (:2816).
#[test]
fn u2_bubbles_true_verbatim() {
    let bubbles = std::cell::RefCell::new(Vec::<bool>::new());
    fire_space_uiupdate(0, |_, b, _| bubbles.borrow_mut().push(b));
    assert_eq!(*bubbles.borrow(), [true]);
}

// U3: detail.activeIndex === activeWorkspace (сквозной поток, :2817).
#[test]
fn u3_active_index_passthrough() {
    let idx = std::cell::RefCell::new(Vec::<i64>::new());
    fire_space_uiupdate(42, |_, _, i| idx.borrow_mut().push(i));
    assert_eq!(*idx.borrow(), [42]);
}

// U4: РОВНО ОДИН dispatch на вызов (:2814-2819 — один event).
#[test]
fn u4_one_dispatch_per_call() {
    let calls = std::cell::Cell::new(0u32);
    fire_space_uiupdate(1, |_, _, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

// U5: PURE — два вызова -> идентичные кортежи.
#[test]
fn u5_pure_two_calls() {
    let r1 = std::cell::RefCell::new(Vec::<(String, bool, i64)>::new());
    let r2 = std::cell::RefCell::new(Vec::<(String, bool, i64)>::new());
    fire_space_uiupdate(7, |n, b, i| r1.borrow_mut().push((n.to_string(), b, i)));
    fire_space_uiupdate(7, |n, b, i| r2.borrow_mut().push((n.to_string(), b, i)));
    assert_eq!(*r1.borrow(), *r2.borrow());
}

// U6: произвольные activeIndex проходят (0 / -1 / большое).
#[test]
fn u6_arbitrary_values() {
    let vals = std::cell::RefCell::new(Vec::<i64>::new());
    for v in [0i64, -1, 999_999] {
        fire_space_uiupdate(v, |_, _, i| vals.borrow_mut().push(i));
    }
    assert_eq!(*vals.borrow(), [0, -1, 999_999]);
}

// U7: фиксированный порядок аргументов legs (name, bubbles, index) —
// полный упорядоченный кортеж.
#[test]
fn u7_three_arg_shape() {
    let shapes = std::cell::RefCell::new(Vec::<(String, bool, i64)>::new());
    fire_space_uiupdate(5, |n, b, i| shapes.borrow_mut().push((n.to_string(), b, i)));
    assert_eq!(
        *shapes.borrow(),
        [("ZenWorkspacesUIUpdate".to_string(), true, 5)]
    );
}
