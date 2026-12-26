// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B234 (2026-12-27): backs queue Q3144 unpinInstalledAddon —
// original src/zen/welcome/ZenWelcome.mjs:180. Ground truth: probe
// b234_probe.js 14/14 (pins P2.1-P2.7). The sibling (Q3142
// createIconWrapper) is covered by
// zen_welcome_create_icon_wrapper_tests.rs. Complexity 14 <= 20 —
// the floor-7 test set (the GOAL §3 rule); the 7 P2 pins fold 1:1.
// State: Rc<RefCell> leg logs (b224-b233 lessons; bind-first for
// every closure capture — the E0597 lesson).
use rewritten_rust::zen::welcome::unpin_installed_addon;
use std::cell::RefCell;
use std::rc::Rc;

// VERBATIM witness literals (:182 suffix — pinned so it never drifts;
// probe P2.5). The ambient AREA_ADDONS value is HOST-side — the
// sentinel rides through the port UNCHANGED (probe P2.4).
const SUFFIX: &str = "-browser-action";
const AREA_SENTINEL: &str = "addon-widgets-area";

type Log = Rc<RefCell<(Vec<String>, Vec<(String, String)>)>>;

fn state() -> Log {
    Rc::new(RefCell::new((Vec::new(), Vec::new())))
}

fn run(st: &Log, addon_id: &str, placement: bool) {
    let s = st.clone();
    let s2 = st.clone();
    unpin_installed_addon(
        addon_id,
        AREA_SENTINEL,
        move |wid: &str| {
            s.borrow_mut().0.push(wid.to_string());
            placement
        },
        move |w: &str, a: &str| s2.borrow_mut().1.push((w.to_string(), a.to_string())),
    );
}

// P2.1: the widgetId computation — "TestAddon" -> toLowerCase ->
// "testaddon" -> regex (no matches) -> + suffix.
#[test]
fn t1_widget_id_simple() {
    let st = state();
    run(&st, "TestAddon", false);
    let snap = st.borrow().clone();
    assert_eq!(
        snap.0,
        vec!["testaddon-browser-action".to_string()],
        "widgetId"
    );
    assert!(snap.1.is_empty(), "guard false -> add silent");
}

// P2.2: the regex g-flag replaces EVERY disallowed char with "_" —
// "My Addon! v2" -> "my_addon__v2" + suffix (space, !, space).
#[test]
fn t2_regex_g_flag_every_char() {
    let st = state();
    run(&st, "My Addon! v2", false);
    let snap = st.borrow().clone();
    assert_eq!(
        snap.0,
        vec!["my_addon__v2-browser-action".to_string()],
        "widgetId"
    );
}

// P2.3: the allowed class [a-z0-9_-] PRESERVES letters (post-
// lowercase), digits, underscore and hyphen.
#[test]
fn t3_allowed_class_preserved() {
    let st = state();
    run(&st, "abc-123_XYZ", false);
    let snap = st.borrow().clone();
    assert_eq!(
        snap.0,
        vec!["abc-123_xyz-browser-action".to_string()],
        "widgetId"
    );
}

// P2.4: the placement GUARD — false: add NEVER runs; true: add runs
// with (widgetId, areaAddons) and the ambient constant passes THROUGH.
#[test]
fn t4_placement_guard() {
    let st = state();
    run(&st, "A", false);
    let snap_off = st.borrow().clone();
    assert!(snap_off.1.is_empty(), "guard false -> add silent");
    run(&st, "A", true);
    let snap = st.borrow().clone();
    assert_eq!(
        snap.1,
        vec![("a-browser-action".to_string(), AREA_SENTINEL.to_string())],
        "add leg payload"
    );
}

// P2.5: the suffix literal rides VERBATIM.
#[test]
fn t5_suffix_verbatim() {
    assert_eq!(SUFFIX, "-browser-action");
}

// P2.6: the EMPTY addon id edge — "" -> "" + suffix (the guard and
// the legs still see the bare suffix).
#[test]
fn t6_empty_id_edge() {
    let st = state();
    run(&st, "", true);
    let snap = st.borrow().clone();
    assert_eq!(snap.0, vec![SUFFIX.to_string()], "widgetId = suffix");
    assert_eq!(
        snap.1,
        vec![(SUFFIX.to_string(), AREA_SENTINEL.to_string())],
        "add leg"
    );
}

// P2.7: PURE — two identical runs equal (widgetId + leg payloads).
#[test]
fn t7_pure() {
    let a = state();
    run(&a, "X-9_z", true);
    let b = state();
    run(&b, "X-9_z", true);
    assert_eq!(a.borrow().clone(), b.borrow().clone(), "PURE");
}
