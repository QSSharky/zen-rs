// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `find_best_exact_selector` —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:676` (Q0607 — size 56,
// SYNC, dom-flag YES): the best-exact-selector builder — THREE
// candidate paths (exact / type / parent-exact), each counted via
// querySelectorAll, the FEWEST-match path wins. Pins from probe
// b294_probe.js H1-H8 (16/16; Node v24 host-language reimplementation
// with deterministic mocks + the REAL JS Map semantics). Citation:
// ZenSelectorComponent.sys.mjs:676 — the queue row Q0607.
//
// The CHAIN-WITNESS is the FULL leg chain (H6): NO real callee port
// exists to wire (traverse Q0605 / getIdentification Q0604 /
// isValidNode Q0602 are SKIP §8; build Q0606 is the name-match-DONE —
// no real fn; the internal forEach Q0608 is the lambda-tail SKIP) —
// the harness implements the JS semantics DIRECTLY (build = the
// reversed-join; the mocks log the probe-identical legs). The witness
// value: the complete 16-leg chain (4 parent reads + 2 valid reads +
// the 3 build/query rounds) + the guard/tie/falsy behaviour.
//
// The element handles: element=1, doc=7 (the probe values); the
// parent chain 1→2. The log is a plain RefCell (all the seams are
// NON-'static Fn/FnOnce — the B290 pattern).

use std::cell::RefCell;

use rewritten_rust::zen::boosts::selector_ops::find_best_exact_selector;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The scenario — the host-side state (the probe cfg mirror).
struct FindBestScen {
    valid: Vec<u64>,
    parent_of: Vec<(u64, u64)>,
    traverse_scripts: Vec<(u64, usize, Vec<String>)>,
    ids: Vec<(u64, usize, String)>,
    queries: Vec<(&'static str, usize)>,
}

/// The run — the logging harness (the probe-identical leg formats;
/// the build mock = the REAL reversed-join semantics).
fn run_find_best(log: &RefCell<Vec<String>>, sc: &FindBestScen) -> Option<String> {
    find_best_exact_selector(
        1,
        7,
        |el, spec, arr| {
            let items = sc
                .traverse_scripts
                .iter()
                .find(|(e, s, _)| *e == el && *s == spec)
                .map(|(_, _, items)| items.clone())
                .unwrap_or_default();
            log.borrow_mut()
                .push(format!("traverse:{}:{}->[{}]", el, spec, items.join("|")));
            arr.extend(items);
        },
        |el, spec| {
            let s = sc
                .ids
                .iter()
                .find(|(e, s2, _)| *e == el && *s2 == spec)
                .map(|(_, _, v)| v.clone())
                .unwrap_or_default();
            log.borrow_mut()
                .push(format!("get-id:{}:{}->{}", el, spec, s));
            s
        },
        |el| {
            let v = sc.valid.contains(&el);
            log.borrow_mut().push(format!("valid:{}->{}", el, v));
            v
        },
        |el| {
            let p = sc
                .parent_of
                .iter()
                .find(|(e, _)| *e == el)
                .map(|(_, p)| *p)
                .unwrap_or(0);
            log.borrow_mut().push(format!("parent:{}->{}", el, p));
            p
        },
        |arr| {
            let built: String = arr.iter().rev().cloned().collect::<Vec<_>>().join("");
            log.borrow_mut()
                .push(format!("build:[{}]->{}", arr.join("|"), built));
            built
        },
        |doc, sel| {
            let n = sc
                .queries
                .iter()
                .find(|(s, _)| *s == sel)
                .map(|(_, n)| *n)
                .unwrap_or(0);
            log.borrow_mut()
                .push(format!("query:{}:{}->{}", doc, sel, n));
            n
        },
    )
}

// H1 — the SMALLEST match count wins (the three candidates: exact 1,
// type 10, parent 50 → the exact path returns).
fn h1_scen() -> FindBestScen {
    FindBestScen {
        valid: vec![1, 2],
        parent_of: vec![(1, 2)],
        traverse_scripts: vec![
            (
                1,
                0,
                vec!["el1".to_string(), " > ".to_string(), "body".to_string()],
            ),
            (2, 0, vec!["p2".to_string()]),
        ],
        ids: vec![(1, 2, "div".to_string())],
        queries: vec![("body > el1", 1), ("p2 > div", 10), ("p2", 50)],
    }
}

// H1 — the return + the leg count.
#[test]
fn unit_smallest_wins() {
    let log = new_leg_log();
    let sc = h1_scen();
    let ret = run_find_best(&log, &sc);
    assert_eq!(ret.as_deref(), Some("body > el1"));
    assert_eq!(log.borrow().len(), 16);
}

// H2 — the EMPTY exact build (falsy): length 0 WITHOUT querying; ""
// WINS the map (0 < 10 < 50) → the return is the EMPTY STRING (not
// None — the null initial is never observable).
#[test]
fn behavioral_falsy_empty_exact() {
    let log = new_leg_log();
    let sc = FindBestScen {
        valid: vec![1, 2],
        parent_of: vec![(1, 2)],
        traverse_scripts: vec![(1, 0, vec![]), (2, 0, vec!["p2".to_string()])],
        ids: vec![(1, 2, "div".to_string())],
        queries: vec![("p2 > div", 10), ("p2", 50)],
    };
    let ret = run_find_best(&log, &sc);
    assert_eq!(ret.as_deref(), Some(""));
    assert!(
        !log.borrow().iter().any(|l| l.starts_with("query:7:->")),
        "the falsy branch queried"
    );
    assert_eq!(log.borrow().len(), 15);
}

// H3 — the INVALID parent: the type path skips the " > "+traverse;
// the parent-exact array stays EMPTY → "" → 0; NO traverse:2 leg.
#[test]
fn behavioral_invalid_parent() {
    let log = new_leg_log();
    let sc = FindBestScen {
        valid: vec![1],
        parent_of: vec![(1, 2)],
        traverse_scripts: vec![(1, 0, vec!["el1".to_string()])],
        ids: vec![(1, 2, "div".to_string())],
        queries: vec![("el1", 100), ("div", 5)],
    };
    let ret = run_find_best(&log, &sc);
    assert_eq!(ret.as_deref(), Some(""));
    assert!(
        !log.borrow().iter().any(|l| l.starts_with("traverse:2:")),
        "a traverse:2 leg appeared"
    );
    assert_eq!(log.borrow().len(), 11);
}

// H4 — the KEY COLLISION guard: exact count == type count (4) → the
// `!has` guard SKIPS the type set → the FIRST-inserted (exact) path
// wins. WITHOUT the guard the overwrite would return "p2 > div" —
// the return value pins the guard.
#[test]
fn edge_key_collision_first_wins() {
    let log = new_leg_log();
    let sc = FindBestScen {
        valid: vec![1, 2],
        parent_of: vec![(1, 2)],
        traverse_scripts: vec![
            (
                1,
                0,
                vec!["el1".to_string(), " > ".to_string(), "body".to_string()],
            ),
            (2, 0, vec!["p2".to_string()]),
        ],
        ids: vec![(1, 2, "div".to_string())],
        queries: vec![("body > el1", 4), ("p2 > div", 4), ("p2", 40)],
    };
    let ret = run_find_best(&log, &sc);
    assert_eq!(ret.as_deref(), Some("body > el1"));
}

// H5 — the VALID parent with an EMPTY traverse: the type build carries
// the " > " PREFIX quirk ([div, " > "] reversed-joins to " > div");
// the parent build "" → 0 wins.
#[test]
fn behavioral_prefix_quirk() {
    let log = new_leg_log();
    let sc = FindBestScen {
        valid: vec![1, 2],
        parent_of: vec![(1, 2)],
        traverse_scripts: vec![
            (
                1,
                0,
                vec!["el1".to_string(), " > ".to_string(), "body".to_string()],
            ),
            (2, 0, vec![]),
        ],
        ids: vec![(1, 2, "div".to_string())],
        queries: vec![("body > el1", 7), (" > div", 3)],
    };
    let ret = run_find_best(&log, &sc);
    assert!(
        log.borrow().iter().any(|l| l == "build:[div| > ]-> > div"),
        "the type build leg differs"
    );
    assert_eq!(ret.as_deref(), Some(""));
}

// H6 — the CHAIN-WITNESS: the FULL 16-leg sequence (the 4 parent
// reads + the 2 valid reads + the 3 build/query rounds — the exact
// order; the probe ground truth).
#[test]
fn unit_leg_order_full_chain() {
    let log = new_leg_log();
    let sc = h1_scen();
    run_find_best(&log, &sc);
    assert_legs(
        &log,
        &[
            "traverse:1:0->[el1| > |body]",
            "build:[el1| > |body]->body > el1",
            "query:7:body > el1->1",
            "get-id:1:2->div",
            "parent:1->2",
            "valid:2->true",
            "parent:1->2",
            "traverse:2:0->[p2]",
            "build:[div| > |p2]->p2 > div",
            "query:7:p2 > div->10",
            "parent:1->2",
            "valid:2->true",
            "parent:1->2",
            "traverse:2:0->[p2]",
            "build:[p2]->p2",
            "query:7:p2->50",
        ],
    );
}

// H7 — the PURITY: the FULL sequence ×1000 — identical return + legs.
#[test]
fn purity_1000_full_sequence() {
    let sc = h1_scen();
    let (ret, legs) = purity_x1000(|| {
        let log = new_leg_log();
        let ret = run_find_best(&log, &sc);
        (ret, log.into_inner())
    });
    assert_eq!(ret.as_deref(), Some("body > el1"));
    assert_eq!(legs.len(), 16);
}

// H8 — the RETURN SHAPE: null NEVER observable (the map always holds
// >= 1 entry); the "" VALUE is a STRING (Some("")), not None.
#[test]
fn behavioral_return_shape() {
    // cfg1: exact 1 / type 2 / parent 3 → "a" wins.
    let sc1 = FindBestScen {
        valid: vec![1, 2],
        parent_of: vec![(1, 2)],
        traverse_scripts: vec![(1, 0, vec!["a".to_string()]), (2, 0, vec!["b".to_string()])],
        ids: vec![(1, 2, "c".to_string())],
        queries: vec![("a", 1), ("b > c", 2), ("b", 3)],
    };
    let log1 = new_leg_log();
    assert_eq!(run_find_best(&log1, &sc1).as_deref(), Some("a"));
    // cfg2: the exact build "" → 0 wins (the type build "b > c" is
    // NOT in the queries → 0 → the guard skips it).
    let sc2 = FindBestScen {
        valid: vec![1, 2],
        parent_of: vec![(1, 2)],
        traverse_scripts: vec![(1, 0, vec![]), (2, 0, vec!["b".to_string()])],
        ids: vec![(1, 2, "c".to_string())],
        queries: vec![("c > b", 2), ("b", 3)],
    };
    let log2 = new_leg_log();
    assert_eq!(run_find_best(&log2, &sc2).as_deref(), Some(""));
    // cfg3: the invalid parent → the parent build "" → 0 wins.
    let sc3 = FindBestScen {
        valid: vec![1],
        parent_of: vec![(1, 2)],
        traverse_scripts: vec![(1, 0, vec!["a".to_string()])],
        ids: vec![(1, 2, "c".to_string())],
        queries: vec![("a", 9), ("c", 5)],
    };
    let log3 = new_leg_log();
    assert_eq!(run_find_best(&log3, &sc3).as_deref(), Some(""));
}
