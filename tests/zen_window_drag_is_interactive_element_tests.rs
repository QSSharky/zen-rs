// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B235 (2026-12-27): backs queue Q3211 isInteractiveElement —
// original src/zen/window-drag/actors/ZenWindowDragChild.sys.mjs:272.
// Ground truth: probe b235_probe.js 24/24 (pins P3.1-P3.10). The
// gesture siblings (Q3207/Q3208) are covered by
// zen_window_drag_add_gesture_listeners_tests.rs /
// zen_window_drag_remove_gesture_listeners_tests.rs. Complexity 17
// <= 20 — the floor-7 test set (the GOAL section 3 rule); the 10 P3
// pins fold 1:1 into 7 tests (P3.9 leg-order splits across t1/t3 —
// the leg-runs-once pin + the leg-false data-leg path). State:
// Rc<Cell> leg counter (bind-first for every closure capture — the
// E0597 lesson).
#![forbid(unsafe_code)]
use rewritten_rust::zen::window_drag::actors::child::{is_interactive_element, ElementView};
use std::cell::Cell;
use std::rc::Rc;

// VERBATIM witness sets (:25 / :27-49 — pinned so they never
// drift; probe P3.8).
const ROLES: [&str; 21] = [
    "button",
    "checkbox",
    "combobox",
    "grid",
    "link",
    "listbox",
    "menu",
    "menubar",
    "menuitem",
    "option",
    "radio",
    "scrollbar",
    "searchbox",
    "slider",
    "spinbutton",
    "switch",
    "tab",
    "textbox",
    "toolbar",
    "tree",
    "treegrid",
];

fn el<'a>(local_name: &'a str, tab_index: i64, role: Option<&'a str>) -> ElementView<'a> {
    ElementView {
        local_name,
        tab_index,
        is_body: false,
        is_document_element: false,
        role,
    }
}

// P3.1+P3.9: the FFI leg TRUE -> short-circuit true; the leg runs
// EXACTLY ONCE (the data legs never consulted — :273-275).
#[test]
fn t1_leg_true_shortcircuit() {
    let calls = Rc::new(Cell::new(0usize));
    let c2 = calls.clone();
    let r = is_interactive_element(&el("zzz", -9, None), move |_| {
        c2.set(c2.get() + 1);
        true
    });
    assert!(r, "result");
    assert_eq!(calls.get(), 1, "leg count");
}

// P3.2: localName in kAppContentTags (:25) -> true; the match is
// CASE-EXACT ("Audio" misses).
#[test]
fn t2_app_content_tags() {
    for tag in ["audio", "canvas", "video"] {
        assert!(
            is_interactive_element(&el(tag, -1, None), |_| false),
            "tag {tag}"
        );
    }
    assert!(
        !is_interactive_element(&el("Audio", -1, None), |_| false),
        "case-exact"
    );
}

// P3.3+P3.5: tabIndex >= 0 (and NOT body/documentElement) -> true;
// tabIndex < 0 falls through to the role leg (no role -> false).
#[test]
fn t3_tabindex_paths() {
    assert!(
        is_interactive_element(&el("div", 0, None), |_| false),
        "zero"
    );
    assert!(
        is_interactive_element(&el("div", 5, None), |_| false),
        "positive"
    );
    assert!(
        !is_interactive_element(&el("div", -1, None), |_| false),
        "negative falls through"
    );
}

// P3.4: tabIndex >= 0 BUT the identity leg (body / documentElement)
// -> falls through (:279-285; the flags are host-resolved).
#[test]
fn t4_identity_fallthrough() {
    let body = ElementView {
        local_name: "div",
        tab_index: 3,
        is_body: true,
        is_document_element: false,
        role: None,
    };
    assert!(
        !is_interactive_element(&body, |_| false),
        "body falls through"
    );
    let doc_el = ElementView {
        local_name: "div",
        tab_index: 3,
        is_body: false,
        is_document_element: true,
        role: None,
    };
    assert!(
        !is_interactive_element(&doc_el, |_| false),
        "documentElement falls through"
    );
}

// P3.6: role truthiness — None (missing/null/no getAttribute) and
// the EMPTY string are BOTH falsy (!!role — :287); a non-empty
// role consults the set.
#[test]
fn t5_role_truthiness() {
    assert!(
        !is_interactive_element(&el("div", -1, None), |_| false),
        "None falsy"
    );
    assert!(
        !is_interactive_element(&el("div", -1, Some("")), |_| false),
        "empty falsy"
    );
    assert!(
        is_interactive_element(&el("div", -1, Some("button")), |_| false),
        "nonempty"
    );
}

// P3.7: the role.toLowerCase() leg — "BUTTON" -> "button" in the
// set; "Tab" mixed case; an unknown role misses.
#[test]
fn t6_role_lowercase_leg() {
    assert!(
        is_interactive_element(&el("div", -1, Some("BUTTON")), |_| false),
        "upper"
    );
    assert!(
        is_interactive_element(&el("div", -1, Some("Tab")), |_| false),
        "mixed"
    );
    assert!(
        !is_interactive_element(&el("div", -1, Some("unknownrole")), |_| false),
        "not in set"
    );
}

// P3.8+P3.10: the 21-role set rides VERBATIM — every role hits;
// near-misses do not; the count is 21; PURE determinism.
#[test]
fn t7_roles_verbatim_pure() {
    for role in ROLES {
        assert!(
            is_interactive_element(&el("div", -1, Some(role)), |_| false),
            "role {role}"
        );
    }
    assert_eq!(ROLES.len(), 21, "count");
    for near in ["buttons", "linkk", "menu-item", "dropdown"] {
        assert!(
            !is_interactive_element(&el("div", -1, Some(near)), |_| false),
            "near {near}"
        );
    }
    let run = || is_interactive_element(&el("div", 1, Some("Tab")), |_| false);
    assert_eq!(run(), run(), "PURE");
}
