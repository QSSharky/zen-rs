// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `animateGroupMove(group, expand =
// false)` — `src/zen/folders/ZenFolders.mjs:2333` (Q1196 — size
// 19): the group-move animation (the isZenFolder guard + the
// sibling height measurement + the «clip» overflow + the
// SIBLING-composed marginTop offset and duration). Pins from
// probe b153_probe.js P14–P19, P27–P28 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenFolders.mjs:2333 — the queue row Q1196 (exact
// line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::animate_group_move;

/// The scenario — the group facts + the measurement values.
#[derive(Debug)]
struct Scen {
    group: Option<u64>,
    is_zen: bool,
    start: u64,
    container: u64,
    bounds_container: f64,
    bounds_separator: f64,
    separator: Option<u64>,
    dont_animate: bool,
    // (the recorded effects.)
    overflow: RefCell<Vec<String>>,
    created: RefCell<Vec<String>>,
}

fn run(s: &Scen, expand: bool, log: &Rc<RefCell<Vec<String>>>) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    let l6 = Rc::clone(log);
    let l7 = Rc::clone(log);
    let overflow = Rc::new(RefCell::new(Vec::new()));
    let created = Rc::new(RefCell::new(Vec::new()));
    let o1 = Rc::clone(&overflow);
    let c1 = Rc::clone(&created);
    animate_group_move(
        s.group,
        expand,
        move |g| {
            l1.borrow_mut().push(format!("is-zen:{g}"));
            s.is_zen
        },
        move |g| {
            l2.borrow_mut().push(format!("start-read:{g}"));
            s.start
        },
        move |g| {
            l3.borrow_mut().push(format!("container-read:{g}"));
            s.container
        },
        move |e| {
            l4.borrow_mut().push(format!("bounds:{e}"));
            if e == s.container {
                s.bounds_container
            } else {
                s.bounds_separator
            }
        },
        move |_| {
            l5.borrow_mut().push("sep-probe".to_string());
            s.separator
        },
        move |c, v| {
            l6.borrow_mut().push(format!("overflow:{c}:{v}"));
            o1.borrow_mut().push(format!("{c}:{v}"));
        },
        s.dont_animate,
        move |target, margin, duration, ease| {
            l7.borrow_mut()
                .push(format!("create:{target}:{margin}:{duration}:{ease}"));
            c1.borrow_mut()
                .push(format!("{target}:{margin}:{duration}:{ease}"));
        },
    );
    // (the local record copies for the order pins.)
    s.overflow
        .borrow_mut()
        .extend(overflow.borrow().iter().cloned());
    s.created
        .borrow_mut()
        .extend(created.borrow().iter().cloned());
}

/// Independent reference — a different shape (explicit ternary
/// algebra).
fn reference(s: &Scen, expand: bool) -> Vec<String> {
    let mut log = Vec::new();
    let group = match s.group {
        Some(g) => g,
        None => return log, // the optional chaining: ZERO effects.
    };
    log.push(format!("is-zen:{group}"));
    if !s.is_zen {
        return log;
    }
    log.push(format!("start-read:{group}"));
    log.push(format!("container-read:{group}"));
    let height = if expand {
        0.0 // the sibling SKIPPED entirely.
    } else {
        let mut h = s.bounds_container;
        log.push(format!("bounds:{}", s.container));
        if s.separator.is_some() {
            h -= s.bounds_separator;
            log.push("sep-probe".to_string());
            log.push(format!("bounds:{}", s.separator.expect("sep")));
        }
        h
    };
    log.push(format!("overflow:{}:clip", s.container));
    // (the SIBLING offset 4 + the SIBLING duration 0.18/0.)
    let margin = if expand { 0.0 } else { -(height + 4.0) };
    let duration = if s.dont_animate { 0.0 } else { 0.18 };
    log.push(format!("create:{}:{margin}:{duration}:easeInOut", s.start));
    log
}

#[test]
fn unit_missing_group_zero_effects() {
    // P14: the MISSING group → the optional chaining → the
    // guard → ZERO effects (not even the isZenFolder read).
    let s = Scen {
        group: None,
        is_zen: true,
        start: 40,
        container: 10,
        bounds_container: 100.0,
        bounds_separator: 0.0,
        separator: None,
        dont_animate: false,
        overflow: RefCell::new(Vec::new()),
        created: RefCell::new(Vec::new()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, false, &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_non_zen_folder_guard() {
    // P15: the group PRESENT but NOT a zen folder → the guard
    // → ZERO further effects.
    let s = Scen {
        group: Some(5),
        is_zen: false,
        start: 40,
        container: 10,
        bounds_container: 100.0,
        bounds_separator: 0.0,
        separator: None,
        dont_animate: false,
        overflow: RefCell::new(Vec::new()),
        created: RefCell::new(Vec::new()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, false, &log);
    assert_eq!(*log.borrow(), vec!["is-zen:5".to_string()]);
    assert!(s.overflow.borrow().is_empty());
}

#[test]
fn unit_expand_true_skips_sibling() {
    // P16: expand=TRUE → the heightContainer is 0 — the
    // SIBLING is SKIPPED entirely (no bounds/sep reads);
    // marginTop 0; the «clip» overflow; the duration 0.18.
    let s = Scen {
        group: Some(5),
        is_zen: true,
        start: 40,
        container: 10,
        bounds_container: 100.0,
        bounds_separator: 20.0,
        separator: Some(30),
        dont_animate: false,
        overflow: RefCell::new(Vec::new()),
        created: RefCell::new(Vec::new()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, true, &log);
    let rec = log.borrow().clone();
    assert!(
        !rec.iter()
            .any(|e| e.starts_with("bounds:") || e == "sep-probe"),
        "rec={rec:?}"
    );
    assert_eq!(
        rec,
        vec![
            "is-zen:5".to_string(),
            "start-read:5".to_string(),
            "container-read:5".to_string(),
            "overflow:10:clip".to_string(),
            "create:40:0:0.18:easeInOut".to_string(),
        ]
    );
}

#[test]
fn unit_expand_false_sibling_measure_offset_composed() {
    // P17: expand=FALSE → the sibling measures (the bounds
    // reads) AND the marginTop = −(h+4) — THE OFFSET SIBLING
    // (collapsed_margin_offset() = 4) composed into the
    // expression.
    let s = Scen {
        group: Some(5),
        is_zen: true,
        start: 40,
        container: 10,
        bounds_container: 100.0,
        bounds_separator: 20.0,
        separator: Some(30),
        dont_animate: false,
        overflow: RefCell::new(Vec::new()),
        created: RefCell::new(Vec::new()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, false, &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"bounds:10".to_string()), "rec={rec:?}");
    assert!(rec.contains(&"bounds:30".to_string()), "rec={rec:?}");
    // −(80+4) = −84 — the offset 4 VISIBLE in the expression.
    assert!(
        rec.contains(&"create:40:-84:0.18:easeInOut".to_string()),
        "rec={rec:?}"
    );
}

#[test]
fn unit_overflow_clip_before_create() {
    // P18: the ORDER — the «clip» overflow write PRECEDES the
    // createAnimation call (the JS statement order).
    let s = Scen {
        group: Some(5),
        is_zen: true,
        start: 40,
        container: 10,
        bounds_container: 100.0,
        bounds_separator: 0.0,
        separator: None,
        dont_animate: false,
        overflow: RefCell::new(Vec::new()),
        created: RefCell::new(Vec::new()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, true, &log);
    let rec = log.borrow().clone();
    let overflow_pos = rec
        .iter()
        .position(|e| e == "overflow:10:clip")
        .expect("overflow");
    let create_pos = rec
        .iter()
        .position(|e| e.starts_with("create:"))
        .expect("create");
    assert!(overflow_pos < create_pos, "rec={rec:?}");
    // The VERBATIM literals.
    assert!(rec.contains(&"overflow:10:clip".to_string()));
    assert!(rec.iter().any(|e| e.ends_with(":easeInOut")));
}

#[test]
fn unit_duration_sibling_dont_animate() {
    // P19: the DURATION SIBLING — dont_animate=true → 0;
    // false → 0.18 (the folderAnimationDuration pair).
    let mut base = Scen {
        group: Some(5),
        is_zen: true,
        start: 40,
        container: 10,
        bounds_container: 0.0,
        bounds_separator: 0.0,
        separator: None,
        dont_animate: false,
        overflow: RefCell::new(Vec::new()),
        created: RefCell::new(Vec::new()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&base, true, &log);
    assert!(log
        .borrow()
        .contains(&"create:40:0:0.18:easeInOut".to_string()));
    base.dont_animate = true;
    let log2 = Rc::new(RefCell::new(Vec::new()));
    run(&base, true, &log2);
    assert!(log2
        .borrow()
        .contains(&"create:40:0:0:easeInOut".to_string()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (group presence × isZen × expand × dontAnimate)
    // against the independent reference.
    for group in [None, Some(5)] {
        for is_zen in [false, true] {
            for expand in [false, true] {
                for dont_animate in [false, true] {
                    let s = Scen {
                        group,
                        is_zen,
                        start: 40,
                        container: 10,
                        bounds_container: 100.0,
                        bounds_separator: 20.0,
                        separator: Some(30),
                        dont_animate,
                        overflow: RefCell::new(Vec::new()),
                        created: RefCell::new(Vec::new()),
                    };
                    let log = Rc::new(RefCell::new(Vec::new()));
                    run(&s, expand, &log);
                    let want = reference(&s, expand);
                    assert_eq!(
                        *log.borrow(),
                        want,
                        "group={group:?} zen={is_zen} expand={expand}"
                    );
                }
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical record each time.
    let s = Scen {
        group: Some(5),
        is_zen: true,
        start: 40,
        container: 10,
        bounds_container: 100.0,
        bounds_separator: 20.0,
        separator: Some(30),
        dont_animate: false,
        overflow: RefCell::new(Vec::new()),
        created: RefCell::new(Vec::new()),
    };
    let want = reference(&s, false);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, false, &log);
        assert_eq!(*log.borrow(), want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX group/start/container/
    // separator travel verbatim (identities, never arithmetic).
    let s = Scen {
        group: Some(u64::MAX),
        is_zen: true,
        start: u64::MAX - 1,
        container: u64::MAX - 2,
        bounds_container: 100.0,
        bounds_separator: 0.0,
        separator: Some(u64::MAX - 3),
        dont_animate: false,
        overflow: RefCell::new(Vec::new()),
        created: RefCell::new(Vec::new()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, false, &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&format!("is-zen:{}", u64::MAX)), "rec={rec:?}");
    assert!(
        rec.contains(&format!("overflow:{}:clip", u64::MAX - 2)),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&format!("create:{}:-104:0.18:easeInOut", u64::MAX - 1)),
        "rec={rec:?}"
    );
}
