// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

// Clean-room port of `update` (Q0410). Original
// `src/zen/about/zen-about.js:205-207`: `get update() { return this.#updater?.update; }`
// — optional-chain property read; None models a null `#updater` (:27, :202)
// and JS undefined. Consumers: :210 (#updateVersion), :306 (selectedPatch?.size
// ?? -1), :357 (detailsURL). Seam: the property read itself.
use rewritten_rust::zen::about::update;

fn reference_update<B>(updater: Option<B>, get_update: impl Fn(&B) -> B) -> Option<B> {
    // Independent reference for the getter: property value when an updater
    // exists, None otherwise; counts seam calls.
    match updater {
        Some(value) => Some(get_update(&value)),
        None => None,
    }
}

#[test]
fn unit_some_returns_property_token() {
    let calls = Rc::new(Cell::new(0usize));
    let counter = calls.clone();
    let result = update(Some("updater-token".to_string()), move |u: &String| {
        counter.set(counter.get() + 1);
        format!("update-of:{u}")
    });
    assert_eq!(result, Some("update-of:updater-token".to_string()));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_none_returns_none_without_reading() {
    let calls = Rc::new(Cell::new(0usize));
    let counter = calls.clone();
    // `?.` short-circuit (:206): null updater never reaches the property read.
    let result = update(None::<String>, move |u: &String| {
        counter.set(counter.get() + 1);
        u.clone()
    });
    assert_eq!(result, None);
    assert_eq!(calls.get(), 0);
}

#[test]
fn contract_pinned_getter_shape() {
    // Pinned: exactly one property read per getter call; the read receives
    // the updater token; the getter body has no assignments (:205-207).
    let reads = Rc::new(Cell::new(0usize));
    let seen = Rc::new(RefCell::new(Vec::<String>::new()));
    let counter = reads.clone();
    let log = seen.clone();
    let get_update = move |u: &String| {
        counter.set(counter.get() + 1);
        log.borrow_mut().push(u.clone());
        "pinned-property".to_string()
    };
    let first = update(Some("alpha".to_string()), get_update);
    assert_eq!(first, Some("pinned-property".to_string()));
    assert_eq!(reads.get(), 1);
    assert_eq!(*seen.borrow(), vec!["alpha".to_string()]);
}

#[test]
fn edge_case_domain_vs_reference() {
    let updaters: Vec<Option<String>> = vec![
        None,
        Some(String::new()),
        Some("u".to_string()),
        Some("упdater-ünïcödé".to_string()),
        Some("a".repeat(4096)),
    ];
    let props = ["", "none", "xxxxxxxx", "кавычка-\"-и-перенос\n"];
    for updater in &updaters {
        for prop in &props {
            let reads_mine = Rc::new(Cell::new(0usize));
            let reads_ref = Rc::new(Cell::new(0usize));
            let counter_mine = reads_mine.clone();
            let counter_ref = reads_ref.clone();
            let prop_token_mine = prop.to_string();
            let prop_token_ref = prop.to_string();
            let mine = update(updater.clone(), move |u: &String| {
                counter_mine.set(counter_mine.get() + 1);
                format!("{u}|{prop_token_mine}")
            });
            let reference = reference_update(updater.clone(), move |u: &String| {
                counter_ref.set(counter_ref.get() + 1);
                format!("{u}|{prop_token_ref}")
            });
            assert_eq!(mine, reference);
            let expected_reads = usize::from(updater.is_some());
            assert_eq!(reads_mine.get(), expected_reads);
            assert_eq!(reads_ref.get(), expected_reads);
        }
    }
}

#[test]
fn no_state_deterministic() {
    // The getter keeps no state: repeated independent reads of the same input
    // give the same output; the seam fires exactly once per read.
    let reads = Rc::new(Cell::new(0usize));
    let make_getter = |counter: Rc<Cell<usize>>| {
        move |u: &String| {
            counter.set(counter.get() + 1);
            u.to_uppercase()
        }
    };
    let mut results = Vec::new();
    for _ in 0..50 {
        results.push(update(
            Some("det-token".to_string()),
            make_getter(reads.clone()),
        ));
    }
    assert!(results.iter().all(|r| r.as_deref() == Some("DET-TOKEN")));
    assert_eq!(reads.get(), 50);
}

#[test]
fn behavioral_consumers_witness() {
    // Consumers (unported, modeled as witnesses): #updateVersion (:209-219)
    // reads `const update = this.update;` then `if (!update) return "";`
    // (:211-213) — None short-circuits to the empty string; :306 and :357
    // chain `?.` off the same getter. Witness: token flow + read counts.
    let flow = Rc::new(RefCell::new(Vec::<String>::new()));
    let run = |updater: Option<String>| {
        let log = flow.clone();
        let counter = Rc::new(Cell::new(0usize));
        let counter_run = counter.clone();
        let token = update(updater, move |u: &String| {
            counter_run.set(counter_run.get() + 1);
            u.clone()
        });
        log.borrow_mut()
            .push(format!("read:{token:?}/calls:{}", counter.get()));
        match token {
            Some(_) => log.borrow_mut().push("update-version-ok".to_string()),
            None => log.borrow_mut().push("update-version-empty".to_string()),
        }
    };
    run(Some("zen-1.25t".to_string()));
    run(None);
    assert_eq!(
        *flow.borrow(),
        vec![
            "read:Some(\"zen-1.25t\")/calls:1".to_string(),
            "update-version-ok".to_string(),
            "read:None/calls:0".to_string(),
            "update-version-empty".to_string(),
        ]
    );
}

#[test]
fn adversarial_payloads_verbatim_no_panic() {
    // Injection-style and unicode payloads pass through verbatim (the port
    // adds no escaping — host responsibility); no panics, no truncation.
    let payloads: Vec<String> = vec![
        String::new(),
        "\u{1F600}-emoji".to_string(),
        "quote'\"`\\".to_string(),
        "newline\n\ttab".to_string(),
        "x".repeat(10_000),
        "<script>alert(1)</script>".to_string(),
        "0;--;DROP".to_string(),
        "Enter\u{0}".to_string(),
    ];
    for payload in &payloads {
        let result = update(Some(format!("updater-{payload}")), move |u: &String| {
            u.clone()
        });
        assert_eq!(result, Some(format!("updater-{payload}")));
    }
}
