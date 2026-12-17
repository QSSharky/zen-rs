// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `highlightGroupOnDragOver(folder,
// movingTabs = null)` — `src/zen/folders/ZenFolders.mjs:1450`
// (Q1167 — size 27): the drag-over folder highlight gate (TWO
// guards + the THREE-clause condition + the highlight body).
// Pins from probe b160_probe.js H1–H14, P20–P21 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenFolders.mjs:1450 — the queue row Q1167 (exact
// line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::highlight_group_on_drag_over;

/// The scenario — all host-side state.
#[derive(Debug, Clone)]
struct Scen {
    last_highlighted: Option<u64>,
    collapsed: Vec<u64>,
    zen: Vec<u64>,
    split_view: Vec<u64>,
    selected: Vec<u64>,
    levels: Vec<(u64, u64)>,
    max_subfolders: u64,
    tab_group_labels: Vec<u64>,
}

impl Scen {
    fn level(&self, g: u64) -> u64 {
        self.levels
            .iter()
            .find(|(k, _)| *k == g)
            .map(|(_, v)| *v)
            .unwrap_or(0)
    }
}

fn scen() -> Scen {
    Scen {
        last_highlighted: None,
        collapsed: vec![],
        zen: vec![],
        split_view: vec![],
        selected: vec![],
        levels: vec![],
        max_subfolders: 5,
        tab_group_labels: vec![],
    }
}

fn log() -> Rc<RefCell<Vec<String>>> {
    Rc::new(RefCell::new(Vec::new()))
}

/// The harness — the eleven flat seams, each logging its probe
/// in the port's call order.
fn run(
    folder: Option<u64>,
    moving_tabs: Option<&[u64]>,
    s: &Scen,
    log: &Rc<RefCell<Vec<String>>>,
) -> bool {
    let l_get = Rc::clone(log);
    let l_set = Rc::clone(log);
    let l_collapsed = Rc::clone(log);
    let l_icon = Rc::clone(log);
    let l_zen = Rc::clone(log);
    let l_attr = Rc::clone(log);
    let l_level = Rc::clone(log);
    let l_max = Rc::clone(log);
    let l_label = Rc::clone(log);
    highlight_group_on_drag_over(
        folder,
        moving_tabs,
        move || {
            l_get.borrow_mut().push("last-read".to_string());
            s.last_highlighted
        },
        move |opt| match opt {
            None => l_set.borrow_mut().push("last-null".to_string()),
            Some(g) => l_set.borrow_mut().push(format!("last-set:{g}")),
        },
        move |g| {
            l_collapsed.borrow_mut().push(format!("collapsed:{g}"));
            s.collapsed.contains(&g)
        },
        move |g, name| {
            l_icon.borrow_mut().push(format!("icon:{g}:{name}"));
        },
        move |g| {
            l_zen.borrow_mut().push(format!("is-zen:{g}"));
            s.zen.contains(&g)
        },
        move |g, name| {
            let has = match name {
                "split-view-group" => s.split_view.contains(&g),
                "selected" => s.selected.contains(&g),
                _ => unreachable!(),
            };
            l_attr.borrow_mut().push(format!("attr:{g}:{name}:{has}"));
            has
        },
        move |g| {
            l_level.borrow_mut().push(format!("level:{g}"));
            s.level(g)
        },
        move || {
            l_max.borrow_mut().push("max-read".to_string());
            s.max_subfolders
        },
        move |t| {
            let is_label = s.tab_group_labels.contains(&t);
            l_label.borrow_mut().push(format!("label:{t}:{is_label}"));
            is_label
        },
    )
}

/// The effect-order reference — a DIFFERENT shape (match-guards
/// instead of if-lets; the some() with an explicit break loop).
fn reference(folder: Option<u64>, moving_tabs: Option<&[u64]>, s: &Scen) -> (bool, Vec<String>) {
    let mut log: Vec<String> = Vec::new();
    log.push("last-read".to_string());
    // (guard 1.)
    if folder == s.last_highlighted {
        return (true, log);
    }
    // (guard 2 — the match-guard shape.)
    match s.last_highlighted {
        Some(last_group) if Some(last_group) != folder => {
            log.push(format!("collapsed:{last_group}"));
            if s.collapsed.contains(&last_group) {
                log.push(format!("icon:{last_group}:close"));
            }
            log.push("last-null".to_string());
        }
        _ => {}
    }
    // (folder NULL → the optional chain → falsy → FALSE.)
    let f = match folder {
        Some(f) => f,
        None => return (false, log),
    };
    log.push(format!("is-zen:{f}"));
    if !s.zen.contains(&f) {
        return (false, log);
    }
    // (the || short-circuit.)
    log.push(format!(
        "attr:{f}:split-view-group:{}",
        s.split_view.contains(&f)
    ));
    let second = if !s.split_view.contains(&f) {
        true
    } else {
        log.push(format!("attr:{f}:selected:{}", s.selected.contains(&f)));
        !s.selected.contains(&f)
    };
    if !second {
        return (false, log);
    }
    // (the third clause — the level read BEFORE the pref read.)
    let level = s.level(f);
    log.push(format!("level:{f}"));
    log.push("max-read".to_string());
    let third = if level < s.max_subfolders {
        true
    } else {
        match moving_tabs {
            None => true,
            Some(tabs) => {
                let mut some = false;
                for &t in tabs {
                    let is_label = s.tab_group_labels.contains(&t);
                    log.push(format!("label:{t}:{is_label}"));
                    if is_label {
                        // (the some() short-circuit.)
                        some = true;
                        break;
                    }
                }
                !some
            }
        }
    };
    if !third {
        return (false, log);
    }
    log.push(format!("collapsed:{f}"));
    if s.collapsed.contains(&f) {
        log.push(format!("icon:{f}:open"));
    }
    log.push(format!("last-set:{f}"));
    (true, log)
}

#[test]
fn unit_guard_same_folder() {
    // H1: folder === last → TRUE early (no other effects).
    let mut s = scen();
    s.last_highlighted = Some(7);
    let l = log();
    let r = run(Some(7), None, &s, &l);
    assert!(r, "r={r}");
    assert_eq!(*l.borrow(), vec!["last-read".to_string()]);
}

#[test]
fn unit_guard_null_vs_null_quirk() {
    // H2 QUIRK: folder NULL + last NULL → null === null → TRUE.
    let s = scen();
    let l = log();
    let r = run(None, None, &s, &l);
    assert!(r, "r={r}");
    assert_eq!(*l.borrow(), vec!["last-read".to_string()]);
}

#[test]
fn unit_stale_last_close_and_null_write() {
    // H3: stale last (collapsed) → close icon (VERBATIM) + the
    // null write; then the non-zen folder → FALSE.
    let mut s = scen();
    s.last_highlighted = Some(7);
    s.collapsed = vec![7];
    let l = log();
    let r = run(Some(8), None, &s, &l);
    assert!(!r, "r={r}");
    assert_eq!(
        *l.borrow(),
        vec![
            "last-read".to_string(),
            "collapsed:7".to_string(),
            "icon:7:close".to_string(),
            "last-null".to_string(),
            "is-zen:8".to_string(),
        ]
    );
}

#[test]
fn unit_stale_last_not_collapsed_still_writes_null() {
    // H3b: stale last NOT collapsed → NO close icon, but the
    // null write STILL happens.
    let mut s = scen();
    s.last_highlighted = Some(7);
    let l = log();
    let r = run(Some(8), None, &s, &l);
    assert!(!r, "r={r}");
    let rec = l.borrow().clone();
    assert!(!rec.iter().any(|e| e.ends_with(":close")), "rec={rec:?}");
    assert!(rec.contains(&"last-null".to_string()), "rec={rec:?}");
}

#[test]
fn unit_last_null_no_clear() {
    // H4: last NULL → no guard-2 effects (no collapsed probe, no
    // null write).
    let s = scen();
    let l = log();
    let r = run(Some(8), None, &s, &l);
    assert!(!r, "r={r}");
    let rec = l.borrow().clone();
    assert!(!rec.contains(&"last-null".to_string()), "rec={rec:?}");
    assert!(
        !rec.iter().any(|e| e.starts_with("collapsed:")),
        "rec={rec:?}"
    );
}

#[test]
fn unit_null_folder_guard2_then_false() {
    // H5: folder NULL + stale last → guard 2 runs; the
    // isZenFolder probe NEVER runs (the optional chain) → FALSE.
    let mut s = scen();
    s.last_highlighted = Some(7);
    let l = log();
    let r = run(None, None, &s, &l);
    assert!(!r, "r={r}");
    assert_eq!(
        *l.borrow(),
        vec![
            "last-read".to_string(),
            "collapsed:7".to_string(),
            "last-null".to_string(),
        ]
    );
}

#[test]
fn unit_or_shortcircuit_skips_selected() {
    // H7: no split-view → the selected probe NEVER runs (the ||
    // short-circuit) → the body proceeds.
    let mut s = scen();
    s.zen = vec![8];
    s.selected = vec![8]; // (present — but the probe must NOT run.)
    s.levels = vec![(8, 3)];
    s.collapsed = vec![8];
    let l = log();
    let r = run(Some(8), None, &s, &l);
    assert!(r, "r={r}");
    let rec = l.borrow().clone();
    assert!(!rec.iter().any(|e| e.contains(":selected:")), "rec={rec:?}");
    assert!(rec.contains(&"icon:8:open".to_string()), "rec={rec:?}");
    assert!(rec.contains(&"last-set:8".to_string()), "rec={rec:?}");
}

#[test]
fn unit_split_view_selected_blocks() {
    // H8: split-view + selected → the second clause FALSE →
    // FALSE (the third NEVER evaluated).
    let mut s = scen();
    s.zen = vec![8];
    s.split_view = vec![8];
    s.selected = vec![8];
    let l = log();
    let r = run(Some(8), None, &s, &l);
    assert!(!r, "r={r}");
    let rec = l.borrow().clone();
    assert!(
        rec.contains(&"attr:8:selected:true".to_string()),
        "rec={rec:?}"
    );
    assert!(!rec.iter().any(|e| e.starts_with("level:")), "rec={rec:?}");
}

#[test]
fn unit_level_under_max_skips_some() {
    // H9: level < MAX → the some NEVER runs (the &&
    // short-circuit) → TRUE.
    let mut s = scen();
    s.zen = vec![8];
    s.levels = vec![(8, 3)];
    s.tab_group_labels = vec![99];
    let l = log();
    let r = run(Some(8), Some(&[99]), &s, &l);
    assert!(r, "r={r}");
    let rec = l.borrow().clone();
    assert!(!rec.iter().any(|e| e.starts_with("label:")), "rec={rec:?}");
    assert!(rec.contains(&"last-set:8".to_string()), "rec={rec:?}");
}

#[test]
fn unit_null_moving_tabs_quirk_third_true() {
    // H10 QUIRK: level >= MAX + movingTabs NULL → the ?. yields
    // undefined → !(true && undefined) → TRUE (the some NEVER
    // runs).
    let mut s = scen();
    s.zen = vec![8];
    s.levels = vec![(8, 5)];
    let l = log();
    let r = run(Some(8), None, &s, &l);
    assert!(r, "r={r}");
    let rec = l.borrow().clone();
    assert!(!rec.iter().any(|e| e.starts_with("label:")), "rec={rec:?}");
}

#[test]
fn unit_label_present_blocks() {
    // H11: level >= MAX + an array WITH a label → some TRUE →
    // the third FALSE → FALSE (the some short-circuits on it).
    let mut s = scen();
    s.zen = vec![8];
    s.levels = vec![(8, 7)];
    s.tab_group_labels = vec![99];
    let l = log();
    let r = run(Some(8), Some(&[50, 99, 77]), &s, &l);
    assert!(!r, "r={r}");
    let rec = l.borrow().clone();
    assert!(rec.contains(&"label:50:false".to_string()), "rec={rec:?}");
    assert!(rec.contains(&"label:99:true".to_string()), "rec={rec:?}");
    // (the some short-circuit — 77 NEVER probed.)
    assert!(
        !rec.iter().any(|e| e.starts_with("label:77")),
        "rec={rec:?}"
    );
}

#[test]
fn unit_no_labels_proceeds() {
    // H12: level >= MAX + an array WITHOUT labels → some FALSE
    // → the third TRUE → the body.
    let mut s = scen();
    s.zen = vec![8];
    s.levels = vec![(8, 7)];
    let l = log();
    let r = run(Some(8), Some(&[50, 51]), &s, &l);
    assert!(r, "r={r}");
    let rec = l.borrow().clone();
    assert!(rec.contains(&"label:50:false".to_string()), "rec={rec:?}");
    assert!(rec.contains(&"label:51:false".to_string()), "rec={rec:?}");
    assert!(rec.contains(&"last-set:8".to_string()), "rec={rec:?}");
}

#[test]
fn unit_body_no_icon_when_not_collapsed() {
    // H13/H14: the body — collapsed → open icon; NOT collapsed
    // → NO icon; the last-write ALWAYS.
    let mut s = scen();
    s.zen = vec![8];
    s.levels = vec![(8, 1)];
    // (not collapsed.)
    let l = log();
    let r = run(Some(8), None, &s, &l);
    assert!(r, "r={r}");
    let rec = l.borrow().clone();
    assert!(!rec.iter().any(|e| e.ends_with(":open")), "rec={rec:?}");
    assert!(rec.contains(&"last-set:8".to_string()), "rec={rec:?}");
    // (collapsed.)
    s.collapsed = vec![8];
    let l2 = log();
    let r2 = run(Some(8), None, &s, &l2);
    assert!(r2, "r2={r2}");
    assert!(
        l2.borrow().contains(&"icon:8:open".to_string()),
        "rec={:?}",
        l2.borrow()
    );
}

#[test]
fn behavioral_equivalence_matrix() {
    // The matrix (last × folder × zen × split × selected ×
    // level × moving × labels × collapsed) against the
    // independent reference.
    let lasts: Vec<Option<u64>> = vec![None, Some(7)];
    let folders: Vec<Option<u64>> = vec![None, Some(7), Some(8)];
    let zens: Vec<Vec<u64>> = vec![vec![], vec![8]];
    let splits: Vec<Vec<u64>> = vec![vec![], vec![8]];
    let selecteds: Vec<Vec<u64>> = vec![vec![], vec![8]];
    let levels: Vec<u64> = vec![3, 5, 7];
    let movings: Vec<Option<Vec<u64>>> = vec![None, Some(vec![50]), Some(vec![50, 99])];
    let label_sets: Vec<Vec<u64>> = vec![vec![], vec![99]];
    let collapse_sets: Vec<Vec<u64>> = vec![vec![], vec![8], vec![7]];
    for last in &lasts {
        for folder in &folders {
            for zen in &zens {
                for split in &splits {
                    for selected in &selecteds {
                        for &level in &levels {
                            for moving in &movings {
                                for labels in &label_sets {
                                    for collapsed in &collapse_sets {
                                        let mut s = scen();
                                        s.last_highlighted = *last;
                                        s.zen = zen.clone();
                                        s.split_view = split.clone();
                                        s.selected = selected.clone();
                                        s.levels = vec![(7, level), (8, level)];
                                        s.tab_group_labels = labels.clone();
                                        s.collapsed = collapsed.clone();
                                        let l = log();
                                        let moving_slice = moving.as_deref();
                                        let r = run(*folder, moving_slice, &s, &l);
                                        let (want_r, want_log) =
                                            reference(*folder, moving_slice, &s);
                                        assert_eq!(
                                            r, want_r,
                                            "folder={folder:?} zen={zen:?} moving={moving:?}"
                                        );
                                        assert_eq!(
                                            *l.borrow(),
                                            want_log,
                                            "folder={folder:?} last={last:?} zen={zen:?} split={split:?} sel={selected:?} level={level} moving={moving:?} labels={labels:?} collapsed={collapsed:?}"
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical result + record each time.
    let mut s = scen();
    s.last_highlighted = Some(7);
    s.zen = vec![8];
    s.levels = vec![(8, 5)];
    s.collapsed = vec![8];
    let (want_r, want_log) = reference(Some(8), Some(&[50]), &s);
    for i in 0..1000 {
        let l = log();
        let r = run(Some(8), Some(&[50]), &s, &l);
        assert_eq!(r, want_r, "i={i}");
        assert_eq!(*l.borrow(), want_log, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P21-style: the handles are OPAQUE — u64::MAX last/folder
    // travel verbatim (identities, never arithmetic).
    let mut s = scen();
    s.last_highlighted = Some(u64::MAX - 1);
    s.zen = vec![u64::MAX];
    s.collapsed = vec![u64::MAX - 1, u64::MAX];
    s.levels = vec![(u64::MAX, 1)];
    let l = log();
    let r = run(Some(u64::MAX), None, &s, &l);
    assert!(r, "r={r}");
    let rec = l.borrow().clone();
    assert!(
        rec.contains(&format!("icon:{}:close", u64::MAX - 1)),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&format!("icon:{}:open", u64::MAX)),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&format!("last-set:{}", u64::MAX)),
        "rec={rec:?}"
    );
}
