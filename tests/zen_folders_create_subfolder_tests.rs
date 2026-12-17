// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `createSubfolder()` —
// `src/zen/folders/ZenFolder.mjs:148` (Q1094 — size 13): the
// subfolder creation (the do-while parent expansion + the
// createFolder options with the «Subfolder» label and the
// testing inversion). Pins from probe b154_probe.js P3–P6,
// P25–P26 (Node v24 host-language reimplementation; NOT
// original-code runs). Citation: ZenFolder.mjs:148 — the queue
// row Q1094 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::create_subfolder;

/// The scenario — the parent chain + the testing flag.
#[derive(Debug)]
struct Scen {
    chain: Vec<u64>, // the .group walk: None ends it.
    testing_enabled: bool,
    last_child: u64,
}

impl Scen {
    fn group_of(&self, folder: u64) -> Option<u64> {
        self.chain.iter().position(|f| *f == folder).and_then(|i| {
            self.chain
                .get(i + 1)
                .copied()
                .filter(|next| *next != u64::MAX) // the chain end marker
        })
    }
}

fn run(s: &Scen, folder: u64, log: &Rc<RefCell<Vec<String>>>) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    create_subfolder(
        folder,
        move |f, v| {
            l1.borrow_mut().push(format!("collapse:{f}:{v}"));
        },
        move |f| {
            l2.borrow_mut().push(format!("group-read:{f}"));
            s.group_of(f)
        },
        move || {
            l3.borrow_mut()
                .push(format!("testing:{}", s.testing_enabled));
            s.testing_enabled
        },
        move |f| {
            l4.borrow_mut().push(format!("last-child:{f}"));
            s.last_child
        },
        move |items, rename_folder, label, insert_after| {
            log.borrow_mut().push(format!(
                "create:{}:{rename_folder}:{label}:{insert_after}",
                items.len()
            ));
        },
    );
}

/// Independent reference — a different shape (while-loop walk).
fn reference(s: &Scen, folder: u64) -> Vec<String> {
    let mut log = Vec::new();
    let mut current = Some(folder);
    while let Some(f) = current {
        log.push(format!("collapse:{f}:false"));
        log.push(format!("group-read:{f}"));
        current = s.group_of(f);
    }
    log.push(format!("testing:{}", s.testing_enabled));
    log.push(format!("last-child:{folder}"));
    log.push(format!(
        "create:0:{}:Subfolder:{}",
        !s.testing_enabled, s.last_child
    ));
    log
}

#[test]
fn unit_do_while_once_minimum() {
    // P3: the do-WHILE body runs ONCE MINIMUM — no parent: the
    // single collapse write, then the create.
    let s = Scen {
        chain: vec![5],
        testing_enabled: false,
        last_child: 99,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "collapse:5:false".to_string(),
            "group-read:5".to_string(),
            "testing:false".to_string(),
            "last-child:5".to_string(),
            "create:0:true:Subfolder:99".to_string(),
        ]
    );
}

#[test]
fn unit_parent_chain_walk() {
    // P4: the 2-deep chain (5 → 6 → 7): THREE collapse writes
    // in the walk order (5, 6, 7).
    let s = Scen {
        chain: vec![5, 6, 7],
        testing_enabled: false,
        last_child: 99,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    let rec = log.borrow().clone();
    let collapses: Vec<&String> = rec.iter().filter(|e| e.starts_with("collapse:")).collect();
    assert_eq!(
        collapses,
        vec![
            &"collapse:5:false".to_string(),
            &"collapse:6:false".to_string(),
            &"collapse:7:false".to_string(),
        ]
    );
}

#[test]
fn unit_testing_inversion() {
    // P5: the renameFolder = !testingEnabled INVERSION — the
    // seam receives the NEGATED flag.
    let s_yes = Scen {
        chain: vec![5],
        testing_enabled: true,
        last_child: 1,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s_yes, 5, &log);
    assert!(log
        .borrow()
        .contains(&"create:0:false:Subfolder:1".to_string()));

    let s_no = Scen {
        chain: vec![5],
        testing_enabled: false,
        last_child: 1,
    };
    let log2 = Rc::new(RefCell::new(Vec::new()));
    run(&s_no, 5, &log2);
    assert!(log2
        .borrow()
        .contains(&"create:0:true:Subfolder:1".to_string()));
}

#[test]
fn unit_label_subfolder_verbatim_empty_items() {
    // P6: the «Subfolder» label VERBATIM + the EMPTY items list
    // (createFolder([], ...)) + insertAfter = lastElementChild.
    let s = Scen {
        chain: vec![5],
        testing_enabled: false,
        last_child: 42,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    assert!(log
        .borrow()
        .contains(&"create:0:true:Subfolder:42".to_string()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (chain depth × testing) against the independent
    // reference.
    let chains: Vec<Vec<u64>> = vec![vec![5], vec![5, 6], vec![5, 6, 7], vec![5, 6, 7, 8]];
    for chain in chains {
        for testing in [false, true] {
            let s = Scen {
                chain: chain.clone(),
                testing_enabled: testing,
                last_child: 42,
            };
            let log = Rc::new(RefCell::new(Vec::new()));
            run(&s, 5, &log);
            assert_eq!(*log.borrow(), reference(&s, 5), "chain={chain:?}");
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical record each time.
    let s = Scen {
        chain: vec![5, 6],
        testing_enabled: false,
        last_child: 42,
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
    // The handles are OPAQUE — u64::MAX folder + last-child
    // travel verbatim (identities, never arithmetic).
    let s = Scen {
        chain: vec![u64::MAX],
        testing_enabled: false,
        last_child: u64::MAX - 1,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, u64::MAX, &log);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&format!("collapse:{}:false", u64::MAX)),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&format!("create:0:true:Subfolder:{}", u64::MAX - 1)),
        "rec={rec:?}"
    );
}
