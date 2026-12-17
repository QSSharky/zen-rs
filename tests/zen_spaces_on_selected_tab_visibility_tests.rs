// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#onSelectedTabVisibility(entry)` —
// `src/zen/spaces/ZenSpace.mjs:511` (Q2551): the visibility
// callback (entry?.isIntersecting mark FIRST — mark-then-hide
// quirk; the SIX-leg short-circuit guard → host-chained hide;
// direction bottom <= top INCLUSIVE; the VERBATIM icon selector;
// getIcon ?? "" nullish fallback; the VERBATIM direction
// attribute; host-chained show). Pins from probe b131_probe.js
// P2/P3/P4/P5 (Node v24 host-language reimplementation; NOT
// original-code runs).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::spaces::{on_selected_tab_visibility, VisibilityEntry};

/// Run the port; the record lands in `log`. `entry` is the
/// (is_intersecting, bounding_bottom, root_top) triple.
fn run(
    entry: Option<(bool, f64, f64)>,
    glance_closing: bool,
    overflows: bool,
    can_offer: bool,
    was_visible: bool,
    icon: Option<String>,
    log: &Rc<RefCell<Vec<String>>>,
) {
    let log_mark = Rc::clone(log);
    let log_hide = Rc::clone(log);
    let log_query = Rc::clone(log);
    let log_get = Rc::clone(log);
    let log_src = Rc::clone(log);
    let log_attr = Rc::clone(log);
    let log_show = Rc::clone(log);
    on_selected_tab_visibility(
        entry.map(|(i, b, t)| VisibilityEntry {
            is_intersecting: i,
            bounding_bottom: b,
            root_top: t,
        }),
        glance_closing,
        overflows,
        can_offer,
        was_visible,
        9, // watched_tab handle
        5, // button handle
        move || log_mark.borrow_mut().push("mark".to_string()),
        move || log_hide.borrow_mut().push("hide".to_string()),
        move |button, selector| {
            log_query
                .borrow_mut()
                .push(format!("querySelector:{button}:{selector}"));
            77 // icon element handle (host-resolved)
        },
        move |watched| {
            log_get.borrow_mut().push(format!("getIcon:{watched}"));
            icon.clone()
        },
        move |icon_handle, src| {
            log_src
                .borrow_mut()
                .push(format!("src:{icon_handle}={src}"));
        },
        move |button, name, value| {
            log_attr
                .borrow_mut()
                .push(format!("attr:{button}:{name}:{value}"));
        },
        move |direction| log_show.borrow_mut().push(format!("show:{direction}")),
    );
}

fn log_of(log: &Rc<RefCell<Vec<String>>>) -> Vec<String> {
    log.borrow().clone()
}

/// Independent reference (ZenSpace.mjs:512-533): the mark, the
/// guard legs in short-circuit order, the direction compare,
/// the icon fallback and the literal payloads.
fn reference(
    entry: Option<(bool, f64, f64)>,
    glance: bool,
    overflows: bool,
    can_offer: bool,
    was_visible: bool,
    icon: Option<String>,
) -> Vec<String> {
    let e = match entry {
        Some(e) => e,
        // leg 1: !entry — the mark NEVER fires (?. chains).
        None => return vec!["hide".to_string()],
    };
    if e.0 {
        // mark THEN the leg-2 hide (P2b).
        return vec!["mark".to_string(), "hide".to_string()];
    }
    if glance || !overflows || !can_offer || !was_visible {
        return vec!["hide".to_string()];
    }
    let direction = if e.1 <= e.2 { "up" } else { "down" };
    vec![
        "querySelector:5:.zen-workspace-scroll-to-tab-icon".to_string(),
        "getIcon:9".to_string(),
        format!("src:77={}", icon.unwrap_or_default()),
        format!("attr:5:direction:{direction}"),
        format!("show:{direction}"),
    ]
}

#[test]
fn unit_entry_null_hide_without_mark() {
    // P2a QUIRK: entry?.isIntersecting SHORT-CIRCUITS (no mark);
    // guard leg 1 (!entry) → hide.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(None, false, true, true, true, None, &log);
    assert_eq!(log_of(&log), vec!["hide"]);
}

#[test]
fn unit_intersecting_mark_then_hide() {
    // P2b QUIRK: the mark FIRES first, then the guard's
    // isIntersecting leg hides — mark-then-hide.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(Some((true, 1.0, 2.0)), false, true, true, true, None, &log);
    assert_eq!(log_of(&log), vec!["mark", "hide"]);
}

#[test]
fn unit_glance_closing_leg_hides() {
    // P2c: guard leg 3 — the glance-closing attribute.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(Some((false, 5.0, 10.0)), true, true, true, true, None, &log);
    assert_eq!(log_of(&log), vec!["hide"]);
}

#[test]
fn unit_no_overflow_leg_hides() {
    // P2d: guard leg 4 — !overflows (the B124 Q2537 field read,
    // host-chained).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(
        Some((false, 5.0, 10.0)),
        false,
        false,
        true,
        true,
        None,
        &log,
    );
    assert_eq!(log_of(&log), vec!["hide"]);
}

#[test]
fn unit_no_offer_leg_hides() {
    // P2e: guard leg 5 — !canOffer(watchedTab) (the B129 port,
    // host-chained).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(
        Some((false, 5.0, 10.0)),
        false,
        true,
        false,
        true,
        None,
        &log,
    );
    assert_eq!(log_of(&log), vec!["hide"]);
}

#[test]
fn unit_never_visible_leg_hides() {
    // P2f: guard leg 6 — !watchedTabWasVisible.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(
        Some((false, 5.0, 10.0)),
        false,
        true,
        true,
        false,
        None,
        &log,
    );
    assert_eq!(log_of(&log), vec!["hide"]);
}

#[test]
fn unit_show_path_up_with_verbatim_literals() {
    // P2g/P2h/P2l/P2m: the FULL show path — bottom 5 <= top 10
    // → "up"; the VERBATIM selector and attribute literals; the
    // icon src from getIcon.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(
        Some((false, 5.0, 10.0)),
        false,
        true,
        true,
        true,
        Some("icon.png".to_string()),
        &log,
    );
    assert_eq!(
        log_of(&log),
        vec![
            "querySelector:5:.zen-workspace-scroll-to-tab-icon",
            "getIcon:9",
            "src:77=icon.png",
            "attr:5:direction:up",
            "show:up",
        ]
    );
}

#[test]
fn unit_direction_compare_inclusive_and_down_leg() {
    // P2i QUIRK: the <= is INCLUSIVE — equality (10 <= 10) →
    // "up". P2j: bottom > top → "down".
    let log = Rc::new(RefCell::new(Vec::new()));
    run(
        Some((false, 10.0, 10.0)),
        false,
        true,
        true,
        true,
        None,
        &log,
    );
    assert!(log_of(&log).contains(&"show:up".to_string()));
    let log2 = Rc::new(RefCell::new(Vec::new()));
    run(
        Some((false, 20.0, 10.0)),
        false,
        true,
        true,
        true,
        None,
        &log2,
    );
    assert!(log2.borrow().contains(&"show:down".to_string()));
}

#[test]
fn unit_icon_nullish_falls_back_to_empty() {
    // P2k QUIRK: getIcon nullish → ?? "" — the EMPTY src string.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(
        Some((false, 5.0, 10.0)),
        false,
        true,
        true,
        true,
        None,
        &log,
    );
    assert!(log_of(&log).contains(&"src:77=".to_string()));
}

#[test]
fn unit_hostile_icon_travels_as_data() {
    // P5b: the icon URL is DATA — it lands in the src seam
    // verbatim (no interpretation in-port).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(
        Some((false, 5.0, 10.0)),
        false,
        true,
        true,
        true,
        Some("<script>alert(1)</script>".to_string()),
        &log,
    );
    assert!(log_of(&log).contains(&"src:77=<script>alert(1)</script>".to_string()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Full matrix: entry shapes × every guard leg × icon
    // nullish states.
    let entries = [
        None,
        Some((true, 1.0, 2.0)),
        Some((false, 5.0, 10.0)),
        Some((false, 10.0, 10.0)),
        Some((false, 20.0, 10.0)),
    ];
    for entry in entries {
        for glance in [true, false] {
            for overflows in [true, false] {
                for can_offer in [true, false] {
                    for was_visible in [true, false] {
                        for icon in [None, Some("icon.png".to_string())] {
                            let log = Rc::new(RefCell::new(Vec::new()));
                            run(
                                entry,
                                glance,
                                overflows,
                                can_offer,
                                was_visible,
                                icon.clone(),
                                &log,
                            );
                            assert_eq!(
                                log_of(&log),
                                reference(entry, glance, overflows, can_offer, was_visible, icon),
                                "entry={entry:?} glance={glance} ovf={overflows} offer={can_offer} vis={was_visible}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P4: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(
            Some((false, 5.0, 10.0)),
            false,
            true,
            true,
            true,
            Some("icon.png".to_string()),
            &log,
        );
        assert_eq!(
            log_of(&log),
            vec![
                "querySelector:5:.zen-workspace-scroll-to-tab-icon",
                "getIcon:9",
                "src:77=icon.png",
                "attr:5:direction:up",
                "show:up",
            ],
            "i={i}"
        );
    }
}

#[test]
fn family_link_q2537_q2550_q2552_q2554() {
    // P3a/P3b/P3c: the guard legs 4-5 are the B124 Q2537
    // overflows read and the B129 Q2550 canOffer result
    // (host-chained); the hide/show legs ARE the B130 Q2554/
    // Q2552 ports (threading deferred). The show leg receives
    // the SAME direction string as the attribute value.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(
        Some((false, 5.0, 10.0)),
        false,
        true,
        true,
        true,
        None,
        &log,
    );
    let rec = log_of(&log);
    let attr = rec
        .iter()
        .find(|e| e.starts_with("attr:"))
        .expect("attr leg");
    let show = rec
        .iter()
        .find(|e| e.starts_with("show:"))
        .expect("show leg");
    let attr_val = attr.rsplit(':').next().expect("attr value");
    let show_val = show.trim_start_matches("show:");
    assert_eq!(attr_val, show_val);
    // the hide leg NEVER coexists with the show path.
    assert!(!rec.iter().any(|e| e == "hide"));
}
