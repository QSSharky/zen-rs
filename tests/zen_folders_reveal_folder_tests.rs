// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async revealFolder(folder)` —
// `src/zen/folders/ZenFolders.mjs:2359` (Q1197 — size 18): the
// folder reveal (the workspace guard with the && short-circuit +
// the WHILE-LOOP RE-READ QUIRK + the scrollIntoView literals +
// the shake duration sibling). Pins from probe b155_probe.js
// P1–P11, P23–P24 (Node v24 host-language reimplementation; NOT
// original-code runs). Citation: ZenFolders.mjs:2359 — the
// queue row Q1197 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::reveal_folder;

/// The scenario — the attribute + the workspace + the root-read
/// sequence (the quirk model) + the label chain + the duration.
#[derive(Debug)]
struct Scen {
    attr: Option<String>,
    active_workspace: Option<String>,
    root_seq: Vec<Option<u64>>,
    label_element: u64,
    parent: u64,
    reveal_duration: f64,
}

fn run(s: &Scen, folder: u64, log: &Rc<RefCell<Vec<String>>>) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let reads = std::cell::Cell::new(0usize);
    let l5 = Rc::clone(log);
    let l6 = Rc::clone(log);
    let l7 = Rc::clone(log);
    let l8 = Rc::clone(log);
    let l9 = Rc::clone(log);
    let l10 = Rc::clone(log);
    reveal_folder(
        folder,
        move |f, attr| {
            l1.borrow_mut().push(format!("attr:{f}:{attr}"));
            s.attr.clone()
        },
        move || {
            l2.borrow_mut().push("active-read".to_string());
            s.active_workspace.clone()
        },
        move |ws| {
            l3.borrow_mut().push(format!("change:{ws}"));
        },
        move |_f| {
            let i = reads.get();
            reads.set(i + 1);
            l5.borrow_mut().push(format!("root-read:{i}"));
            s.root_seq.get(i).copied().flatten()
        },
        move |root, v| {
            l6.borrow_mut().push(format!("collapse-write:{root}:{v}"));
        },
        move |f| {
            l7.borrow_mut().push(format!("label-element:{f}"));
            s.label_element
        },
        move |le| {
            l8.borrow_mut().push(format!("parent:{le}:{}", s.parent));
            s.parent
        },
        move |label, block, behavior| {
            l9.borrow_mut()
                .push(format!("scroll:{label}:{block}:{behavior}"));
        },
        move |label, dur| {
            l10.borrow_mut().push(format!("shake:{label}:{dur}"));
        },
        false,
    );
}

/// The effect-order reference — a different shape (index walk).
fn reference(s: &Scen, folder: u64) -> Vec<String> {
    let mut log = Vec::new();
    log.push(format!("attr:{folder}:zen-workspace-id"));
    let truthy = s.attr.as_ref().map(|ws| !ws.is_empty()).unwrap_or(false);
    if truthy {
        log.push("active-read".to_string());
        let differs = match (&s.active_workspace, &s.attr) {
            (None, Some(_)) => true,
            (Some(active), Some(ws)) => active != ws,
            _ => false,
        };
        if differs {
            if let Some(ws) = &s.attr {
                log.push(format!("change:{ws}"));
            }
        }
    }
    let mut i = 0usize;
    loop {
        let root = s.root_seq.get(i).copied().flatten();
        log.push(format!("root-read:{i}"));
        i += 1;
        match root {
            None => break,
            Some(root) => log.push(format!("collapse-write:{root}:false")),
        }
    }
    log.push(format!("label-element:{folder}"));
    log.push(format!("parent:{}:{}", s.label_element, s.parent));
    log.push(format!("scroll:{}:nearest:smooth", s.parent));
    let was_collapsed = s.root_seq.first().copied().flatten().is_some();
    let duration = if was_collapsed {
        s.reveal_duration * 1000.0
    } else {
        0.0
    };
    log.push(format!("shake:{}:{}", s.parent, duration));
    log
}

#[test]
fn unit_workspace_absent_zero_effects() {
    // P1: the attribute ABSENT → the && short-circuit: the
    // activeWorkspace read NEVER happens; no change call.
    let s = Scen {
        attr: None,
        active_workspace: Some("w1".to_string()),
        root_seq: vec![None],
        label_element: 40,
        parent: 41,
        reveal_duration: 0.2,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    let rec = log.borrow().clone();
    assert!(!rec.contains(&"active-read".to_string()), "rec={rec:?}");
    assert!(!rec.iter().any(|e| e.starts_with("change:")), "rec={rec:?}");
}

#[test]
fn unit_workspace_equal_no_change() {
    // P2: present but == activeWorkspace → no change call.
    let s = Scen {
        attr: Some("w1".to_string()),
        active_workspace: Some("w1".to_string()),
        root_seq: vec![None],
        label_element: 40,
        parent: 41,
        reveal_duration: 0.2,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"active-read".to_string()), "rec={rec:?}");
    assert!(!rec.iter().any(|e| e.starts_with("change:")), "rec={rec:?}");
}

#[test]
fn unit_workspace_differs_change_verbatim() {
    // P3: present and != → change(workspaceId) — the id travels
    // VERBATIM.
    let s = Scen {
        attr: Some("w7".to_string()),
        active_workspace: Some("w1".to_string()),
        root_seq: vec![None],
        label_element: 40,
        parent: 41,
        reveal_duration: 0.2,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    assert!(
        log.borrow().contains(&"change:w7".to_string()),
        "log={:?}",
        log.borrow()
    );
}

#[test]
fn unit_workspace_empty_falsy() {
    // P4: the EMPTY string → falsy → skip; the activeWorkspace
    // read NEVER happens (the && short-circuit on "").
    let s = Scen {
        attr: Some(String::new()),
        active_workspace: Some("w1".to_string()),
        root_seq: vec![None],
        label_element: 40,
        parent: 41,
        reveal_duration: 0.2,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    assert!(
        !log.borrow().contains(&"active-read".to_string()),
        "log={:?}",
        log.borrow()
    );
}

#[test]
fn unit_no_root_zero_writes() {
    // P5: NO collapsed root → wasCollapsed=false; the loop body
    // ZERO; the shake duration 0.
    let s = Scen {
        attr: None,
        active_workspace: None,
        root_seq: vec![None],
        label_element: 40,
        parent: 41,
        reveal_duration: 0.2,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    let rec = log.borrow().clone();
    assert!(
        !rec.iter().any(|e| e.starts_with("collapse-write:")),
        "rec={rec:?}"
    );
    assert!(rec.contains(&"shake:41:0".to_string()), "rec={rec:?}");
}

#[test]
fn unit_reread_quirk_sequence() {
    // P6: THE RE-READ QUIRK — the sequence [7, 8, none] → TWO
    // writes (7, 8): the loop re-reads FROM THE FOLDER each
    // iteration; three root-reads total.
    let s = Scen {
        attr: None,
        active_workspace: None,
        root_seq: vec![Some(7), Some(8), None],
        label_element: 40,
        parent: 41,
        reveal_duration: 0.2,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    let rec = log.borrow().clone();
    let writes: Vec<&String> = rec
        .iter()
        .filter(|e| e.starts_with("collapse-write:"))
        .collect();
    assert_eq!(
        writes,
        vec![
            &"collapse-write:7:false".to_string(),
            &"collapse-write:8:false".to_string(),
        ]
    );
    let reads: Vec<&String> = rec.iter().filter(|e| e.starts_with("root-read:")).collect();
    assert_eq!(reads.len(), 3, "rec={rec:?}");
}

#[test]
fn unit_label_two_reads_and_literals() {
    // P7+P8+P11: label = labelElement.parentElement — TWO reads;
    // the scrollIntoView literals «nearest»/«smooth» VERBATIM;
    // the shake receives the PARENT element.
    let s = Scen {
        attr: None,
        active_workspace: None,
        root_seq: vec![None],
        label_element: 40,
        parent: 41,
        reveal_duration: 0.2,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"label-element:5".to_string()), "rec={rec:?}");
    assert!(rec.contains(&"parent:40:41".to_string()), "rec={rec:?}");
    assert!(
        rec.contains(&"scroll:41:nearest:smooth".to_string()),
        "rec={rec:?}"
    );
    assert!(rec.contains(&"shake:41:0".to_string()), "rec={rec:?}");
}

#[test]
fn unit_shake_duration_sibling() {
    // P9+P10: wasCollapsed → the sibling duration ×1000
    // (0.2 * 1000 = 200); !wasCollapsed → 0 (the FALSE branch —
    // the sibling result never surfaces).
    let s_yes = Scen {
        attr: None,
        active_workspace: None,
        root_seq: vec![Some(7), None],
        label_element: 40,
        parent: 41,
        reveal_duration: 0.2,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s_yes, 5, &log);
    assert!(
        log.borrow().contains(&"shake:41:200".to_string()),
        "log={:?}",
        log.borrow()
    );

    let s_no = Scen {
        attr: None,
        active_workspace: None,
        root_seq: vec![None],
        label_element: 40,
        parent: 41,
        reveal_duration: 0.2,
    };
    let log2 = Rc::new(RefCell::new(Vec::new()));
    run(&s_no, 5, &log2);
    assert!(
        log2.borrow().contains(&"shake:41:0".to_string()),
        "log={:?}",
        log2.borrow()
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (attr × active × root-seq) against the
    // independent reference.
    let attrs = [
        None,
        Some(String::new()),
        Some("w1".to_string()),
        Some("w7".to_string()),
    ];
    let actives = [None, Some("w1".to_string()), Some("w7".to_string())];
    let seqs = vec![
        vec![None],
        vec![Some(7), None],
        vec![Some(7), Some(8), None],
    ];
    for attr in attrs.iter() {
        for active in actives.iter() {
            for root_seq in seqs.clone() {
                let s = Scen {
                    attr: attr.clone(),
                    active_workspace: active.clone(),
                    root_seq,
                    label_element: 40,
                    parent: 41,
                    reveal_duration: 0.2,
                };
                let log = Rc::new(RefCell::new(Vec::new()));
                run(&s, 5, &log);
                assert_eq!(
                    *log.borrow(),
                    reference(&s, 5),
                    "attr={attr:?} active={active:?}"
                );
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical record each time.
    let s = Scen {
        attr: Some("w7".to_string()),
        active_workspace: Some("w1".to_string()),
        root_seq: vec![Some(7), None],
        label_element: 40,
        parent: 41,
        reveal_duration: 0.2,
    };
    let want = reference(&s, 5);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, 5, &log);
        assert_eq!(*log.borrow(), want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P24: the handles are OPAQUE — u64::MAX folder/roots/label
    // travel verbatim (identities, never arithmetic).
    let s = Scen {
        attr: Some(format!("w{}", u64::MAX)),
        active_workspace: Some("w1".to_string()),
        root_seq: vec![Some(u64::MAX - 1), None],
        label_element: u64::MAX - 2,
        parent: u64::MAX - 3,
        reveal_duration: 0.2,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, u64::MAX, &log);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&format!("change:w{}", u64::MAX)),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&format!("collapse-write:{}:false", u64::MAX - 1)),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&format!("shake:{}:200", u64::MAX - 3)),
        "rec={rec:?}"
    );
}
