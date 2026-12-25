// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getTabsToExclude()` —
// `src/zen/spaces/ZenSpaceManager.mjs:3427` (Q2776 — the exclude-
// filter half of B217; the sibling `#pushTabAndGlance` (Q2781,
// :3538) is covered by zen_spaces_manager_push_tab_and_glance_tests.rs).
// The name is UNIQUE on the original side — the name-match confirms
// the row. Citations: ZenSpaceManager.mjs:3427 — the queue row Q2776
// (own line, exact, no range). Pins from probe b217_probe.js P2
// (Node host-language reimplementation; NOT original-code runs).
// Complexity 13 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::spaces::get_tabs_to_exclude;

// X1: «zen-workspace-id» + «usercontextid» VERBATIM (:3428/:3429)
// + порядок чтения (workspace-id ПЕРЕД contextid).
#[test]
fn x1_attributes_verbatim_in_order() {
    let attrs = std::cell::RefCell::new(Vec::<String>::new());
    let kept = get_tabs_to_exclude(
        1,
        |t, a| {
            attrs.borrow_mut().push(a.to_string());
            None
        },
        &[1u64],
        |_tab, _wsid, _cid| false,
        |_tab| false,
    );
    assert_eq!(*attrs.borrow(), ["zen-workspace-id", "usercontextid"]);
    assert_eq!(kept, [1u64]);
}

// X2: «usercontextid» NULL -> fallback «0» VERBATIM (:3429 — ??).
#[test]
fn x2_container_fallback_zero() {
    let container_ids = std::cell::RefCell::new(Vec::<String>::new());
    let _kept = get_tabs_to_exclude(
        1,
        |_t, a| {
            if a == "usercontextid" {
                None
            } else {
                Some("ws".to_string())
            }
        },
        &[1u64],
        |_tab, _wsid, cid| {
            container_ids.borrow_mut().push(cid.to_string());
            true
        },
        |_tab| false,
    );
    assert_eq!(*container_ids.borrow(), ["0"]);
}

// X3: АСИММЕТРИЯ fallback'ов — «zen-workspace-id» NULL ПРОХОДИТ
// как null (NO fallback — :3428).
#[test]
fn x3_workspace_id_null_passthrough() {
    let wsids = std::cell::RefCell::new(Vec::<String>::new());
    let _kept = get_tabs_to_exclude(
        1,
        |_t, a| {
            if a == "zen-workspace-id" {
                None
            } else {
                Some("5".to_string())
            }
        },
        &[1u64],
        |_tab, wsid, _cid| {
            wsids
                .borrow_mut()
                .push(wsid.map_or_else(|| "<null>".to_string(), |s| s.to_string()));
            true
        },
        |_tab| false,
    );
    assert_eq!(*wsids.borrow(), ["<null>"]);
}

// X4: filter-конъюнкция — оба предиката false -> tab ОСТАЁТСЯ
// (:3437 — !shouldShow && !empty).
#[test]
fn x4_both_false_keeps() {
    let kept = get_tabs_to_exclude(
        1,
        |_t, _a| Some("ws".to_string()),
        &[10u64, 20],
        |_tab, _wsid, _cid| false,
        |_tab| false,
    );
    assert_eq!(kept, [10u64, 20]);
}

// X5: shouldShow true -> tab ИСКЛЮЧЁН (:3432-3436).
#[test]
fn x5_should_show_excludes() {
    let kept = get_tabs_to_exclude(
        1,
        |_t, _a| Some("ws".to_string()),
        &[10u64, 20],
        |_tab, _wsid, _cid| true,
        |_tab| false,
    );
    assert!(kept.is_empty());
}

// X6: empty-tab true (shouldShow false) -> tab ИСКЛЮЧЁН (:3437).
#[test]
fn x6_empty_excludes() {
    let kept = get_tabs_to_exclude(
        1,
        |_t, _a| Some("ws".to_string()),
        &[10u64, 20],
        |_tab, _wsid, _cid| false,
        |_tab| true,
    );
    assert!(kept.is_empty());
}

// X7: порядок сохраняется + PURE (:3430 — filter keeps order).
#[test]
fn x7_order_preserved_and_pure() {
    let r1 = get_tabs_to_exclude(
        1,
        |_t, _a| Some("ws".to_string()),
        &[3u64, 1, 2],
        |_tab, _wsid, _cid| false,
        |_tab| false,
    );
    let r2 = get_tabs_to_exclude(
        1,
        |_t, _a| Some("ws".to_string()),
        &[3u64, 1, 2],
        |_tab, _wsid, _cid| false,
        |_tab| false,
    );
    assert_eq!(r1, [3u64, 1, 2]);
    assert_eq!(r1, r2);
}
