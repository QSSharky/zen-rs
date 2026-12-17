// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#setAllFoldersCollapsed(collapsed)` —
// `src/zen/folders/ZenFolders.mjs:2407` (Q1201 — size 17): the
// collapse/expand-everything worker (the in-place reverse + the
// guard + the anim→set→await order). Pins from probe
// b153_probe.js P20–P24, P27–P28 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenFolders.mjs:2407 — the queue row Q1201 (exact line, no
// ranges).
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::set_all_folders_collapsed;

/// The scenario — the per-folder facts + the handle counter.
#[derive(Debug)]
struct Scen {
    connected: Vec<u64>,
    collapsed_state: Vec<(u64, bool)>,
}

impl Scen {
    fn is_connected(&self, folder: u64) -> bool {
        self.connected.contains(&folder)
    }
    fn collapsed_of(&self, folder: u64) -> bool {
        self.collapsed_state
            .iter()
            .find(|(f, _)| *f == folder)
            .map(|(_, c)| *c)
            .unwrap_or(false)
    }
}

fn run(s: &Scen, collapsed: bool, folders: Vec<u64>, log: &Rc<RefCell<Vec<String>>>) -> Vec<u64> {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let counter = Rc::new(Cell::new(0u64));
    let c1 = Rc::clone(&counter);
    let mut folders = folders;
    set_all_folders_collapsed(
        collapsed,
        &mut folders,
        move |f| {
            l1.borrow_mut().push(format!("connected:{f}"));
            s.is_connected(f)
        },
        move |f| {
            l2.borrow_mut().push(format!("state:{f}"));
            s.collapsed_of(f)
        },
        {
            let l3 = Rc::clone(&l3);
            move |f, v| {
                l3.borrow_mut().push(format!("set:{f}:{v}"));
            }
        },
        move |f| {
            let handle = c1.get();
            c1.set(handle + 1);
            log.borrow_mut().push(format!("anim:{f}->h{handle}"));
            handle
        },
        move |handle| {
            log.borrow_mut().push(format!("await:h{handle}"));
        },
    );
    folders
}

/// Independent reference — a different shape (index-based walk).
fn reference(s: &Scen, collapsed: bool, folders: &[u64]) -> Vec<String> {
    let mut log = Vec::new();
    let mut order: Vec<u64> = folders.to_vec();
    if collapsed {
        order.reverse();
        log.push(format!(
            "reversed:{}",
            order
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(",")
        ));
    }
    let mut counter = 0u64;
    for &folder in &order {
        if !s.is_connected(folder) || s.collapsed_of(folder) == collapsed {
            log.push(format!("skip:{folder}"));
            continue;
        }
        log.push(format!("anim:{folder}->h{counter}"));
        counter += 1;
        log.push(format!("set:{folder}:{collapsed}"));
        log.push(format!("await:h{}", counter - 1));
    }
    log
}

#[test]
fn unit_collapse_reverses_first() {
    // P20: collapsed=TRUE → the IN-PLACE reverse BEFORE the
    // walk (the comment rationale :2410-2412 — innermost
    // first): the iteration runs 3,2,1 on the input [1,2,3].
    let s = Scen {
        connected: vec![1, 2, 3],
        collapsed_state: vec![(1, true), (2, false), (3, false)],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let after = run(&s, true, vec![1, 2, 3], &log);
    assert_eq!(after, vec![3, 2, 1]);
    // The FULL record: 3 processed (false≠true), 2 processed,
    // 1 SKIPPED (true===true — its trace: the reads only, no
    // effects — the guard `continue`s silently).
    assert_eq!(
        *log.borrow(),
        vec![
            "connected:3".to_string(),
            "state:3".to_string(),
            "anim:3->h0".to_string(),
            "set:3:true".to_string(),
            "await:h0".to_string(),
            "connected:2".to_string(),
            "state:2".to_string(),
            "anim:2->h1".to_string(),
            "set:2:true".to_string(),
            "await:h1".to_string(),
            "connected:1".to_string(),
            "state:1".to_string(),
        ]
    );
}

#[test]
fn unit_expand_no_reverse() {
    // P21: collapsed=FALSE → NO reverse — the DOM order
    // preserved (the expanding-goes-the-other-way note).
    let s = Scen {
        connected: vec![1, 2],
        collapsed_state: vec![(1, true), (2, true)],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let after = run(&s, false, vec![1, 2], &log);
    assert_eq!(after, vec![1, 2]);
    let rec = log.borrow().clone();
    let pos1 = rec.iter().position(|e| e == "anim:1->h0").expect("1");
    let pos2 = rec.iter().position(|e| e == "anim:2->h1").expect("2");
    assert!(pos1 < pos2, "rec={rec:?}");
}

#[test]
fn unit_in_place_mutation_visible() {
    // P24: the reverse mutates the CALLER'S list IN PLACE — the
    // returned list is the reversed one.
    let s = Scen {
        connected: vec![7],
        collapsed_state: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let after = run(&s, true, vec![7, 8, 9], &log);
    assert_eq!(after, vec![9, 8, 7]);
}

#[test]
fn unit_guards_skip_disconnected_and_equal() {
    // P22: the guard — the DISCONNECTED folder skips; the
    // ALREADY-EQUAL state (the STRICT === on the booleans)
    // skips; both leave ZERO anim/set/await effects.
    let s = Scen {
        connected: vec![2],
        collapsed_state: vec![(2, false)],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, false, vec![1, 2], &log);
    // The FULL record: folder 1 DISCONNECTED → the || SHORT-
    // CIRCUITS (the state NEVER read); folder 2 connected but
    // false===false → the guard `continue`s (the reads only,
    // ZERO effects — the port has no skip seam: the guard is
    // a silent continue).
    assert_eq!(
        *log.borrow(),
        vec![
            "connected:1".to_string(),
            "connected:2".to_string(),
            "state:2".to_string()
        ]
    );
}

#[test]
fn unit_strict_equality_boolean() {
    // The === pin: the state TRUE with collapsed=FALSE →
    // PROCESSED (true ≠ false); the state FALSE with
    // collapsed=FALSE → SKIPPED (false === false).
    let s = Scen {
        connected: vec![1, 2],
        collapsed_state: vec![(1, true), (2, false)],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, false, vec![1, 2], &log);
    // Folder 1 (true≠false) PROCESSED; folder 2 (false===false)
    // guard-skipped — the reads only, ZERO effects.
    assert_eq!(
        *log.borrow(),
        vec![
            "connected:1".to_string(),
            "state:1".to_string(),
            "anim:1->h0".to_string(),
            "set:1:false".to_string(),
            "await:h0".to_string(),
            "connected:2".to_string(),
            "state:2".to_string(),
        ]
    );
}

#[test]
fn unit_per_folder_order_anim_set_await() {
    // P23: the per-folder ORDER — the animation registration
    // (the seam — the host composes the B150 sibling
    // animation_finished) BEFORE the collapsed write; the
    // await AFTER it.
    let s = Scen {
        connected: vec![9],
        collapsed_state: vec![(9, true)],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, false, vec![9], &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "connected:9".to_string(),
            "state:9".to_string(),
            "anim:9->h0".to_string(),
            "set:9:false".to_string(),
            "await:h0".to_string(),
        ]
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (collapsed × connectivity × state) against the
    // independent reference (the record WITHOUT the read logs —
    // the reference models the effect order only).
    for collapsed in [false, true] {
        for connected in [vec![1, 2, 3], vec![1], vec![]] {
            for states in [vec![], vec![(1, true), (2, false), (3, true)]] {
                let s = Scen {
                    connected: connected.clone(),
                    collapsed_state: states.clone(),
                };
                let log = Rc::new(RefCell::new(Vec::new()));
                let after = run(&s, collapsed, vec![1, 2, 3], &log);
                let want_order: Vec<u64> = if collapsed {
                    vec![3, 2, 1]
                } else {
                    vec![1, 2, 3]
                };
                assert_eq!(after, want_order, "collapsed={collapsed}");
                // The effect sequence vs the reference.
                let rec = log.borrow().clone();
                let effects: Vec<String> = rec
                    .into_iter()
                    .filter(|e| {
                        e.starts_with("anim:") || e.starts_with("set:") || e.starts_with("await:")
                    })
                    .collect();
                let want_effects: Vec<String> = reference(&s, collapsed, &[1, 2, 3])
                    .into_iter()
                    .filter(|e| {
                        e.starts_with("anim:") || e.starts_with("set:") || e.starts_with("await:")
                    })
                    .collect();
                assert_eq!(
                    effects, want_effects,
                    "collapsed={collapsed} connected={connected:?} states={states:?}"
                );
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 runs — the identical result + record each time.
    let s = Scen {
        connected: vec![1, 2],
        collapsed_state: vec![(1, true), (2, true)],
    };
    let want = reference(&s, false, &[1, 2]);
    let want_effects: Vec<String> = want
        .into_iter()
        .filter(|e| e.starts_with("anim:") || e.starts_with("set:") || e.starts_with("await:"))
        .collect();
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        let after = run(&s, false, vec![1, 2], &log);
        assert_eq!(after, vec![1, 2], "i={i}");
        let effects: Vec<String> = log
            .borrow()
            .iter()
            .filter(|e| e.starts_with("anim:") || e.starts_with("set:") || e.starts_with("await:"))
            .cloned()
            .collect();
        assert_eq!(effects, want_effects, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P28: the handles are OPAQUE — u64::MAX folder travels
    // verbatim (identities, never arithmetic).
    let s = Scen {
        connected: vec![u64::MAX],
        collapsed_state: vec![(u64::MAX, true)],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let after = run(&s, false, vec![u64::MAX], &log);
    assert_eq!(after, vec![u64::MAX]);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&format!("anim:{}->h0", u64::MAX)),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&format!("set:{}:false", u64::MAX)),
        "rec={rec:?}"
    );
}
