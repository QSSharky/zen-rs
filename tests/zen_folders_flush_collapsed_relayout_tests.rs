// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#flushCollapsedRelayout()` —
// `src/zen/folders/ZenFolders.mjs:532` (Q1136 — size 40): the
// collapsed-relayout FLUSHER (animationCount guard → rAF retry;
// spread-copy-before-clear drain; per-group four-clause || guard;
// hidden-container unhide chain; margin sequence; re-hide). Pins
// from probe b148_probe.js P4–P9 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenFolders.mjs:532 — the queue row Q1136 (exact line, no
// ranges). The collapsedMarginOffset constant (Q1184/Q0955 = 4)
// is composed by the PORT (zen_folder.rs) — the margin pins bake
// in the +4.
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::folders_ops::flush_collapsed_relayout;

/// The scenario — every fact table the flush reads.
#[derive(Debug)]
struct Scen {
    animation_count: bool,
    queue: Vec<u64>,
    connected: Vec<u64>,
    zen: Vec<u64>,
    collapsed: Vec<u64>,
    has_active: Vec<u64>,
    container_of: Vec<(u64, u64)>,
    start_of: Vec<(u64, u64)>,
    group_of: Vec<(u64, Option<u64>)>,
    hidden_containers: Vec<u64>,
    rect_height: Vec<(u64, f64)>,
    separator_of: Vec<(u64, Option<u64>)>,
}

impl Scen {
    fn empty() -> Scen {
        Scen {
            animation_count: false,
            queue: vec![],
            connected: vec![],
            zen: vec![],
            collapsed: vec![],
            has_active: vec![],
            container_of: vec![],
            start_of: vec![],
            group_of: vec![],
            hidden_containers: vec![],
            rect_height: vec![],
            separator_of: vec![],
        }
    }
}

fn find(table: &[(u64, u64)], key: u64) -> u64 {
    table
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
        .unwrap_or(0)
}
fn find_opt(table: &[(u64, Option<u64>)], key: u64) -> Option<u64> {
    table.iter().find(|(k, _)| *k == key).and_then(|(_, v)| *v)
}
fn find_f64(table: &[(u64, f64)], key: u64) -> f64 {
    table
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
        .unwrap_or(0.0)
}

/// Wire all seventeen seams from the scenario + the shared log.
fn run(s: &Scen, log: &Rc<RefCell<Vec<String>>>) {
    let l = |log: &Rc<RefCell<Vec<String>>>| Rc::clone(log);
    flush_collapsed_relayout(
        s.animation_count,
        {
            let l = l(log);
            move |body| {
                l.borrow_mut().push("raf".to_string());
                body(); // the host schedules the retry body
            }
        },
        {
            let l = l(log);
            move || {
                l.borrow_mut().push("retry-body".to_string());
            }
        },
        {
            let l = l(log);
            move || {
                l.borrow_mut().push(format!("snapshot:{}", s.queue.len()));
                s.queue.clone()
            }
        },
        {
            let l = l(log);
            move || {
                l.borrow_mut().push("clear".to_string());
            }
        },
        {
            let l = l(log);
            move |g| {
                l.borrow_mut().push(format!("conn:{g}"));
                s.connected.contains(&g)
            }
        },
        {
            let l = l(log);
            move |g| {
                l.borrow_mut().push(format!("zen:{g}"));
                s.zen.contains(&g)
            }
        },
        {
            let l = l(log);
            move |g| {
                l.borrow_mut().push(format!("col:{g}"));
                s.collapsed.contains(&g)
            }
        },
        {
            let l = l(log);
            move |h, a| {
                l.borrow_mut().push(format!("attr:{h}:{a}"));
                if a == "has-active" {
                    s.has_active.contains(&h)
                } else {
                    s.hidden_containers.contains(&h)
                }
            }
        },
        {
            let l = l(log);
            move |g| {
                l.borrow_mut().push(format!("container:{g}"));
                find(&s.container_of, g)
            }
        },
        {
            let l = l(log);
            move |g| {
                l.borrow_mut().push(format!("start:{g}"));
                find(&s.start_of, g)
            }
        },
        {
            let l = l(log);
            move |g| {
                l.borrow_mut().push(format!("group:{g}"));
                find_opt(&s.group_of, g)
            }
        },
        {
            let l = l(log);
            move |h, a| {
                l.borrow_mut().push(format!("remove:{h}:{a}"));
            }
        },
        {
            let l = l(log);
            move |h, v| {
                l.borrow_mut().push(format!("margin:{h}:{v}"));
            }
        },
        {
            let l = l(log);
            move |h| {
                l.borrow_mut().push(format!("rect:{h}"));
                find_f64(&s.rect_height, h)
            }
        },
        {
            let l = l(log);
            move |h| {
                l.borrow_mut().push(format!("sep:{h}"));
                find_opt(&s.separator_of, h)
            }
        },
        {
            let l = l(log);
            move |h, a, v| {
                l.borrow_mut().push(format!("setattr:{h}:{a}:{v}"));
            }
        },
    );
}

#[test]
fn unit_animation_count_guard_retries_no_drain() {
    // P4: a truthy animationCount → rAF retry + RETURN. The drain
    // (snapshot/clear) and ALL per-group seams NEVER fire.
    let mut s = Scen::empty();
    s.animation_count = true;
    s.queue = vec![1, 2];
    s.connected = vec![1];
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    assert_eq!(
        *log.borrow(),
        vec!["raf".to_string(), "retry-body".to_string()]
    );
    // No snapshot/clear/conn/zen reads.
    assert!(!log.borrow().iter().any(|e| e.starts_with("snapshot")));
    assert!(!log.borrow().iter().any(|e| e.starts_with("conn")));
}

#[test]
fn unit_drain_order_snapshot_before_clear() {
    // P5: the spread copy happens BEFORE the clear (the order is
    // the pin — a clear first would drain nothing).
    let mut s = Scen::empty();
    s.queue = vec![5, 6];
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let rec = log.borrow().clone();
    let snap = rec
        .iter()
        .position(|e| e.starts_with("snapshot"))
        .expect("snapshot");
    let clr = rec.iter().position(|e| e == "clear").expect("clear");
    assert!(snap < clr, "rec={rec:?}");
    assert_eq!(rec[snap], "snapshot:2");
}

#[test]
fn unit_guard_read_order_shortcircuit() {
    // P6: the four-clause || guard SHORT-CIRCUITS in order: a
    // disconnected group reads ONLY conn (no zen/col/attr); a
    // connected non-zen group reads conn+zen (no col/attr).
    let mut s = Scen::empty();
    s.queue = vec![1];
    // group 1: disconnected → only conn read.
    s.connected = vec![];
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let rec: Vec<String> = log
        .borrow()
        .iter()
        .filter(|e| !e.starts_with("snapshot") && !e.starts_with("clear"))
        .cloned()
        .collect();
    assert_eq!(rec, vec!["conn:1".to_string()]);
}

#[test]
fn unit_guard_all_pass_processes() {
    // P6: a fully-passing group (connected+zen+collapsed, no
    // has-active) reaches the margin sequence.
    let mut s = Scen::empty();
    s.queue = vec![1];
    s.connected = vec![1];
    s.zen = vec![1];
    s.collapsed = vec![1];
    s.container_of = vec![(1, 100)];
    s.start_of = vec![(1, 900)];
    s.rect_height = vec![(100, 30.0)];
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"margin:900:0px".to_string()));
    // -(30 + 4) = -34
    assert!(rec.contains(&"margin:900:-34px".to_string()), "rec={rec:?}");
}

#[test]
fn unit_has_active_skips_group() {
    // P6: has-active true → continue (the group is skipped AFTER
    // the conn/zen/col reads — the attr read is the 4th).
    let mut s = Scen::empty();
    s.queue = vec![1];
    s.connected = vec![1];
    s.zen = vec![1];
    s.collapsed = vec![1];
    s.has_active = vec![1];
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let rec = log.borrow().clone();
    // The guard reads all four, then continue (no margin).
    assert!(rec.contains(&"attr:1:has-active".to_string()));
    assert!(!rec.iter().any(|e| e.starts_with("margin")));
}

#[test]
fn unit_hidden_chain_push_then_remove() {
    // P7: the hidden-container chain — a hidden container is
    // pushed THEN removed (the order); the chain re-reads the
    // group's OWN zen (first iteration) and reads each container.
    let mut s = Scen::empty();
    s.queue = vec![1];
    s.connected = vec![1];
    s.zen = vec![1, 10];
    s.collapsed = vec![1];
    s.container_of = vec![(1, 100), (10, 101)];
    s.start_of = vec![(1, 900)];
    s.group_of = vec![(1, Some(10)), (10, None)];
    s.hidden_containers = vec![101]; // the ANCESTOR's container hidden
    s.rect_height = vec![(100, 10.0)];
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let rec = log.borrow().clone();
    // Chain: group 1 (container 100, NOT hidden) → group 10
    // (container 101, hidden → push+remove) → None (end).
    let push = rec
        .iter()
        .position(|e| e == "remove:101:hidden")
        .expect("remove");
    // The container 101 attr read precedes the remove.
    let attr101 = rec
        .iter()
        .position(|e| e == "attr:101:hidden")
        .expect("attr101");
    assert!(attr101 < push, "rec={rec:?}");
    // The re-hide fires AFTER the margin (setattr after margin).
    // (No hidden container of the GROUP itself here, so the
    // re-hide loop is empty — the ancestor's removal stands.)
}

#[test]
fn unit_separator_subtraction_and_final_margin() {
    // P8: the margin sequence — "0px" reset FIRST, then the
    // separator subtraction, then the final -(height+offset)px.
    let mut s = Scen::empty();
    s.queue = vec![1];
    s.connected = vec![1];
    s.zen = vec![1];
    s.collapsed = vec![1];
    s.container_of = vec![(1, 100)];
    s.start_of = vec![(1, 900)];
    s.rect_height = vec![(100, 30.0), (200, 5.0)];
    s.separator_of = vec![(100, Some(200))];
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let rec: Vec<String> = log
        .borrow()
        .iter()
        .filter(|e| e.starts_with("margin"))
        .cloned()
        .collect();
    // 30 - 5 = 25; -(25 + 4) = -29.
    assert_eq!(
        rec,
        vec!["margin:900:0px".to_string(), "margin:900:-29px".to_string()]
    );
}

#[test]
fn unit_no_separator_full_height() {
    // P8: no separatorElement → the full container height; final
    // -(height + 4)px.
    let mut s = Scen::empty();
    s.queue = vec![1];
    s.connected = vec![1];
    s.zen = vec![1];
    s.collapsed = vec![1];
    s.container_of = vec![(1, 100)];
    s.start_of = vec![(1, 900)];
    s.rect_height = vec![(100, 12.5)];
    // no separator_of entry → None
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let rec: Vec<String> = log
        .borrow()
        .iter()
        .filter(|e| e.starts_with("margin"))
        .cloned()
        .collect();
    // -(12.5 + 4) = -16.5
    assert_eq!(
        rec,
        vec![
            "margin:900:0px".to_string(),
            "margin:900:-16.5px".to_string()
        ]
    );
}

#[test]
fn unit_rehide_after_margin_with_true_value() {
    // P9: the re-hide fires AFTER the margin write, and the
    // setAttribute value is the literal "true" (the JS stringifies
    // the boolean — the QUIRK).
    let mut s = Scen::empty();
    s.queue = vec![1];
    s.connected = vec![1];
    s.zen = vec![1];
    s.collapsed = vec![1];
    s.container_of = vec![(1, 100)];
    s.start_of = vec![(1, 900)];
    s.hidden_containers = vec![100]; // the GROUP's OWN container hidden
    s.rect_height = vec![(100, 20.0)];
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let rec = log.borrow().clone();
    let last_margin = rec
        .iter()
        .rposition(|e| e.starts_with("margin"))
        .expect("margin");
    let setattr = rec
        .iter()
        .position(|e| e == "setattr:100:hidden:true")
        .expect("setattr");
    assert!(
        last_margin < setattr,
        "re-hide must follow the margin: rec={rec:?}"
    );
}

#[test]
fn behavioral_equivalence_guard_matrix() {
    // The guard matrix: each clause failing in turn skips the
    // group (no margin); the full-pass processes it.
    for fail in ["none", "conn", "zen", "col", "active"] {
        let mut s = Scen::empty();
        s.queue = vec![1];
        s.connected = vec![1];
        s.zen = vec![1];
        s.collapsed = vec![1];
        s.container_of = vec![(1, 100)];
        s.start_of = vec![(1, 900)];
        s.rect_height = vec![(100, 10.0)];
        match fail {
            "conn" => s.connected = vec![],
            "zen" => s.zen = vec![],
            "col" => s.collapsed = vec![],
            "active" => s.has_active = vec![1],
            _ => {}
        }
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, &log);
        let has_margin = log.borrow().iter().any(|e| e.starts_with("margin"));
        if fail == "none" {
            assert!(has_margin, "fail={fail} should process");
        } else {
            assert!(!has_margin, "fail={fail} should skip");
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 runs — the identical record each time.
    let mut s = Scen::empty();
    s.queue = vec![1];
    s.connected = vec![1];
    s.zen = vec![1];
    s.collapsed = vec![1];
    s.container_of = vec![(1, 100)];
    s.start_of = vec![(1, 900)];
    s.rect_height = vec![(100, 30.0)];
    let mut want = Vec::new();
    {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, &log);
        want = log.borrow().clone();
    }
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, &log);
        assert_eq!(*log.borrow(), want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX group/container/start
    // travel verbatim through the seams and the margin log.
    let mut s = Scen::empty();
    s.queue = vec![u64::MAX];
    s.connected = vec![u64::MAX];
    s.zen = vec![u64::MAX];
    s.collapsed = vec![u64::MAX];
    s.container_of = vec![(u64::MAX, u64::MAX - 1)];
    s.start_of = vec![(u64::MAX, u64::MAX - 2)];
    s.rect_height = vec![(u64::MAX - 1, 8.0)];
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&format!("conn:{}", u64::MAX)));
    assert!(
        rec.contains(&format!("margin:{}:-12px", u64::MAX - 2)),
        "rec={rec:?}"
    );
}
