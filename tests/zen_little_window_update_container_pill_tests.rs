// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B240 (2026-12-27): backs queue Q1822 updateContainerPill --
// original src/zen/little-window/ZenLittleWindowChrome.mjs:816 (the
// private method `#updateContainerPill()`). Ground truth: probe
// b240_probe.js 37/37 (pins P3.1-P3.9). Complexity 28 > 20 -- the
// PER-BRANCH WITNESS class: floor-7 PLUS the branch witnesses (gate
// legs 0 and NaN, service-null, if-order, else-order) = 9 tests.
// State: Rc<RefCell> leg logs via the run_pill harness (bind-first
// for EVERY closure capture -- the E0597 lesson, b235-b239).
#![forbid(unsafe_code)]
use rewritten_rust::zen::little_window::{update_container_pill, ContainerIdentity};
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn identity(icon: &str, color: &str) -> ContainerIdentity {
    ContainerIdentity {
        icon: icon.to_string(),
        color: color.to_string(),
    }
}

// The 12-seam harness -- every leg logs into the shared Vec.
fn run_pill(ucid: f64, id: Option<ContainerIdentity>, log: &Log) {
    let id_get = log.clone();
    let lbl_get = log.clone();
    let icon_get = log.clone();
    let color_get = log.clone();
    let def_get = log.clone();
    let lbl_set = log.clone();
    let icon_attr = log.clone();
    let icon_rem = log.clone();
    let hidden = log.clone();
    let style_set = log.clone();
    let style_rem = log.clone();
    update_container_pill(
        ucid,
        move |u: f64| {
            id_get.borrow_mut().push(format!("identity:{u}"));
            id.clone()
        },
        move |u: f64| {
            lbl_get.borrow_mut().push(format!("label-get:{u}"));
            "UC-LBL".to_string()
        },
        move |icon: &str| {
            icon_get.borrow_mut().push(format!("icon-url:{icon}"));
            "ICON-URL".to_string()
        },
        move |color: &str| {
            color_get.borrow_mut().push(format!("color-code:{color}"));
            "COLOR".to_string()
        },
        move |i: &'static str| {
            def_get.borrow_mut().push(format!("default-get:{i}"));
            "DEF-LBL".to_string()
        },
        move |v: String| {
            lbl_set.borrow_mut().push(format!("set-label:{v}"));
        },
        move |a: &str, v: &str| {
            icon_attr
                .borrow_mut()
                .push(format!("set-icon-attr:{a}:{v}"));
        },
        move |a: &str| {
            icon_rem.borrow_mut().push(format!("remove-icon-attr:{a}"));
        },
        move |h: bool| {
            hidden.borrow_mut().push(format!("set-hidden:{h}"));
        },
        move |p: &'static str, v: String| {
            style_set.borrow_mut().push(format!("set-style:{p}:{v}"));
        },
        move |p: &'static str| {
            style_rem.borrow_mut().push(format!("remove-style:{p}"));
        },
    );
}

fn count(log: &Log, prefix: &str) -> usize {
    log.borrow()
        .iter()
        .filter(|c| c.starts_with(prefix))
        .count()
}

// P3.1 (witness: gate falsy-0): ucid 0 -> the else branch; the
// identity service NEVER runs.
#[test]
fn t1_ucid_zero_else_branch() {
    let log = state();
    run_pill(0.0, Some(identity("ic.png", "#f87c5c")), &log);
    assert_eq!(count(&log, "identity:"), 0, "t1 service NEVER called");
    let l = log.borrow();
    assert_eq!(
        l[0], "default-get:zen-workspace-default-profile",
        "t1 else first"
    );
}

// P3.2 (witness: gate falsy-NaN): ucid NaN -> the else branch; the
// service NEVER runs.
#[test]
fn t2_ucid_nan_else_branch() {
    let log = state();
    run_pill(f64::NAN, None, &log);
    assert_eq!(count(&log, "identity:"), 0, "t2 service NEVER called");
    assert_eq!(count(&log, "set-label:"), 1, "t2 one label write");
    assert_eq!(count(&log, "remove-style:"), 1, "t2 else legs ran");
}

// P3.3 (witness: service answer): truthy ucid + the service null
// -> the else branch anyway.
#[test]
fn t3_truthy_service_null_else_branch() {
    let log = state();
    run_pill(5.0, None, &log);
    assert_eq!(count(&log, "identity:"), 1, "t3 service ran (truthy)");
    assert!(log.borrow().iter().any(|c| c == "identity:5"), "t3 arg pin");
    assert_eq!(count(&log, "remove-icon-attr:"), 1, "t3 else branch");
    assert_eq!(count(&log, "set-icon-attr:"), 0, "t3 no if-branch leg");
}

// P3.4 (witness: if-branch order): identity present -> the FOUR
// legs in source order label -> src -> hidden(false) -> color.
#[test]
fn t4_identity_present_if_branch_order() {
    let log = state();
    run_pill(5.0, Some(identity("ic.png", "#f87c5c")), &log);
    let l = log.borrow();
    let order: Vec<&String> = l
        .iter()
        .filter(|c| {
            c.starts_with("set-label:")
                || c.starts_with("set-icon-attr:")
                || c.starts_with("set-hidden:")
                || c.starts_with("set-style:")
        })
        .collect();
    assert_eq!(order.len(), 4, "t4 four legs");
    assert_eq!(order[0], "set-label:UC-LBL", "t4 label first");
    assert_eq!(order[1], "set-icon-attr:src:ICON-URL", "t4 src second");
    assert_eq!(order[2], "set-hidden:false", "t4 hidden third");
    assert_eq!(
        order[3], "set-style:--zen-little-window-container-color:COLOR",
        "t4 color fourth"
    );
}

// P3.5 (witness: else-branch order): falsy ucid -> the FOUR legs in
// source order label -> removeSrc -> hidden(true) -> removeColor.
#[test]
fn t5_falsy_else_branch_order() {
    let log = state();
    run_pill(0.0, None, &log);
    let l = log.borrow();
    let order: Vec<&String> = l
        .iter()
        .filter(|c| {
            c.starts_with("set-label:")
                || c.starts_with("remove-icon-attr:")
                || c.starts_with("set-hidden:")
                || c.starts_with("remove-style:")
        })
        .collect();
    assert_eq!(order.len(), 4, "t5 four legs");
    assert_eq!(order[0], "set-label:DEF-LBL", "t5 label first");
    assert_eq!(order[1], "remove-icon-attr:src", "t5 removeSrc second");
    assert_eq!(order[2], "set-hidden:true", "t5 hidden third");
    assert_eq!(
        order[3], "remove-style:--zen-little-window-container-color",
        "t5 removeColor fourth"
    );
}

// P3.6: the literals VERBATIM in BOTH branches -- "src" + the
// color property id + the shared l10n id.
#[test]
fn t6_literals_verbatim_both_branches() {
    let log = state();
    run_pill(5.0, Some(identity("ic.png", "#f87c5c")), &log);
    let l = log.borrow();
    assert!(
        l.iter().any(|c| c == "set-icon-attr:src:ICON-URL"),
        "t6 if-branch src"
    );
    assert!(
        l.iter()
            .any(|c| c == "set-style:--zen-little-window-container-color:COLOR"),
        "t6 if-branch color"
    );
    drop(l);
    let log2 = state();
    run_pill(0.0, None, &log2);
    let l2 = log2.borrow();
    assert!(
        l2.iter().any(|c| c == "remove-icon-attr:src"),
        "t6 else-branch src"
    );
    assert!(
        l2.iter()
            .any(|c| c == "remove-style:--zen-little-window-container-color"),
        "t6 else-branch color"
    );
    assert!(
        l2.iter()
            .any(|c| c == "default-get:zen-workspace-default-profile"),
        "t6 else-branch l10n id"
    );
}

// P3.7: the leg arguments -- the pinned ucid + the carrier fields
// flow into the service seams.
#[test]
fn t7_leg_arguments_flow() {
    let log = state();
    run_pill(9.0, Some(identity("ic9.png", "c9")), &log);
    let l = log.borrow();
    assert!(l.iter().any(|c| c == "identity:9"), "t7 identity arg");
    assert!(l.iter().any(|c| c == "label-get:9"), "t7 label arg");
    assert!(l.iter().any(|c| c == "icon-url:ic9.png"), "t7 icon leg");
    assert!(l.iter().any(|c| c == "color-code:c9"), "t7 color leg");
}

// P3.8: the laziness witness -- the identity arg is seen ONLY for
// the truthy run (the falsy run never calls the service).
#[test]
fn t8_laziness_identity_only_truthy() {
    let log = state();
    run_pill(0.0, None, &log);
    run_pill(6.0, Some(identity("i", "c")), &log);
    assert_eq!(count(&log, "identity:"), 1, "t8 one identity call");
    let l = log.borrow();
    assert!(l.iter().any(|c| c == "identity:6"), "t8 the truthy arg");
}

// P3.9: purity -- two runs -> two of every leg.
#[test]
fn t9_purity_two_runs() {
    let log = state();
    run_pill(5.0, Some(identity("i", "c")), &log);
    run_pill(5.0, Some(identity("i", "c")), &log);
    assert_eq!(count(&log, "set-label:"), 2, "t9 two labels");
    assert_eq!(count(&log, "set-hidden:"), 2, "t9 two hiddens");
    assert_eq!(count(&log, "set-style:"), 2, "t9 two styles");
    assert_eq!(count(&log, "identity:"), 2, "t9 two identities");
}
