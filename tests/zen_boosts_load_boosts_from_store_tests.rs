// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `loadBoostsFromStore(domain)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:262` (Q0538): the
// error-only falsy guard, the injected private domain-entry lookup,
// the per-pair record build and the null/empty-array return contract.
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::{
    load_boosts_from_store, BoostEntry, DomainBoost, DomainBoostsEntry,
};

/// Run the unit once: the console-error messages and the raw domains
/// received by the lookup seam are recorded; the boost list the seam
/// answers with is `entry_boosts` (None = a missing entry).
fn run(
    domain: Option<&str>,
    entry_boosts: Option<Vec<(String, BoostEntry)>>,
) -> (Option<Vec<DomainBoost>>, Vec<String>, Vec<Option<String>>) {
    let errors: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let seen: Rc<RefCell<Vec<Option<String>>>> = Rc::new(RefCell::new(Vec::new()));
    let result = load_boosts_from_store(
        domain,
        |msg| errors.borrow_mut().push(msg.to_string()),
        |received| {
            seen.borrow_mut().push(received.map(str::to_string));
            entry_boosts.as_ref().map(|boosts| DomainBoostsEntry {
                boost_entries: boosts.clone(),
            })
        },
    );
    let errors_clone = errors.borrow().clone();
    let seen_clone = seen.borrow().clone();
    (result, errors_clone, seen_clone)
}

#[test]
fn unit_returns_all_domain_boosts_in_map_order() {
    // Observed contract (`ZenBoostsManager.sys.mjs:262`): a present
    // entry yields one record per Map pair in INSERTION order —
    // { id: key, domain: the raw argument, boostEntry: the value } —
    // and no console error for a truthy domain.
    let (result, errors, seen) = run(
        Some("example.com"),
        Some(vec![
            ("b-first".to_string(), BoostEntry),
            ("b-second".to_string(), BoostEntry),
            ("b-third".to_string(), BoostEntry),
        ]),
    );
    assert_eq!(
        result,
        Some(vec![
            DomainBoost {
                id: "b-first".to_string(),
                domain: Some("example.com".to_string()),
                boost_entry: BoostEntry,
            },
            DomainBoost {
                id: "b-second".to_string(),
                domain: Some("example.com".to_string()),
                boost_entry: BoostEntry,
            },
            DomainBoost {
                id: "b-third".to_string(),
                domain: Some("example.com".to_string()),
                boost_entry: BoostEntry,
            },
        ])
    );
    assert!(errors.is_empty());
    assert_eq!(seen, vec![Some("example.com".to_string())]);
}

#[test]
fn unit_missing_entry_returns_null() {
    // The JSDoc return contract: a domain with no entry is `null` —
    // NOT an empty array. A truthy domain produces no error.
    let (result, errors, _) = run(Some("example.com"), None);
    assert_eq!(result, None);
    assert!(errors.is_empty());
}

#[test]
fn edge_empty_map_returns_empty_vec() {
    // A present entry with zero boosts: the forEach visits nothing —
    // the return is an EMPTY ARRAY (the entry existed), not null.
    let (result, errors, _) = run(Some("example.com"), Some(vec![]));
    assert_eq!(result, Some(vec![]));
    assert!(errors.is_empty());
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (distinct style): the expected records are
    // built directly from the registry sample; the port matches for
    // every case.
    let domains: [Option<&str>; 3] = [Some("a.com"), Some(""), None];
    let registries: [Option<Vec<(String, BoostEntry)>>; 3] = [
        Some(vec![
            ("k1".to_string(), BoostEntry),
            ("k2".to_string(), BoostEntry),
        ]),
        Some(vec![]),
        None,
    ];
    for (domain, registry) in domains.iter().zip(registries.iter()) {
        let (result, _, _) = run(*domain, registry.clone());
        let expected: Option<Vec<DomainBoost>> = registry.as_ref().map(|pairs| {
            pairs
                .iter()
                .map(|(key, value)| DomainBoost {
                    id: key.clone(),
                    domain: domain.map(|d| d.to_string()),
                    boost_entry: *value,
                })
                .collect()
        });
        assert_eq!(result, expected);
    }
}

#[test]
fn edge_falsy_domain_guard_fires_and_continues() {
    // The `!domain` guard: null AND the empty string are falsy — the
    // verbatim error message fires for both, and execution CONTINUES
    // (the lookup seam still runs; the guard has no return — the
    // sibling createNewBoost diverges with one).
    for falsy in [None, Some("")] {
        let (result, errors, seen) = run(falsy, None);
        assert_eq!(
            errors,
            vec!["[ZenBoostsManager] Domain expected but got null.".to_string()]
        );
        assert_eq!(seen, vec![falsy.map(str::to_string)]);
        assert_eq!(result, None, "the seam answered no entry");
    }
}

#[test]
fn family_pin_guard_diverges_from_sibling() {
    // Family pin: the sibling createNewBoost guard RETURNS null after
    // the same message; THIS method continues — witness: with a falsy
    // domain the lookup still answers an entry, and records are still
    // built, carrying the raw argument verbatim (null stays None, the
    // empty string stays Some("")).
    let (result, errors, _) = run(None, Some(vec![("k".to_string(), BoostEntry)]));
    assert_eq!(errors.len(), 1);
    assert_eq!(
        result,
        Some(vec![DomainBoost {
            id: "k".to_string(),
            domain: None,
            boost_entry: BoostEntry,
        }])
    );
    let (result_empty, _, _) = run(Some(""), Some(vec![("k".to_string(), BoostEntry)]));
    assert_eq!(
        result_empty,
        Some(vec![DomainBoost {
            id: "k".to_string(),
            domain: Some(String::new()),
            boost_entry: BoostEntry,
        }])
    );
}

#[test]
fn security_no_host_surface() {
    // Security: the surface is Option<&str> plus two closures — no DOM,
    // no storage, no actor. Adversarial domains (NUL, traversal,
    // control characters, 10k length) reach the lookup seam byte for
    // byte and ride into the records unchanged; ids likewise.
    let long = "x".repeat(10_000);
    let cases: [&str; 5] = ["a\0b", "../etc", "\n\r", "профиль\0", long.as_str()];
    for case in cases {
        let (result, errors, seen) = run(Some(case), Some(vec![(case.to_string(), BoostEntry)]));
        assert!(errors.is_empty());
        assert_eq!(seen, vec![Some(case.to_string())]);
        assert_eq!(
            result,
            Some(vec![DomainBoost {
                id: case.to_string(),
                domain: Some(case.to_string()),
                boost_entry: BoostEntry,
            }])
        );
    }
}
