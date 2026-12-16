// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `tearDown()` of ZapOverlay —
// `src/zen/boosts/ZenZapOverlayChild.sys.mjs:232` (Q0659): the fixed
// tear_down sequence (initialized reset, selector-component tear_down
// and drop, per-member dissolve-pool tear_down, window/document drop).
// The pool iteration is the dedicated callback port of the same family
// (`teardown_for_each`) — reused here, not re-modelled.
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::{tear_down, teardown_for_each};

/// Run the unit once with a recording seam set for one pool length;
/// returns the ordered event log.
fn run(pool_len: usize) -> Vec<String> {
    let log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    tear_down(
        |v| log.borrow_mut().push(format!("initialized={v}")),
        || log.borrow_mut().push("selector.tear_down".to_string()),
        || log.borrow_mut().push("selector=null".to_string()),
        pool_len,
        |i| log.borrow_mut().push(format!("pool[{i}].tear_down")),
        || log.borrow_mut().push("window=null".to_string()),
        || log.borrow_mut().push("document=null".to_string()),
    );
    let log_clone = log.borrow().clone();
    log_clone
}

#[test]
fn unit_full_sequence_in_source_order() {
    // Observed contract (`ZenZapOverlayChild.sys.mjs:232`): the fixed
    // sequence — initialized reset, selector tear_down, selector drop,
    // pool tear_downs, window drop, document drop. One pool member.
    assert_eq!(
        run(1),
        vec![
            "initialized=false",
            "selector.tear_down",
            "selector=null",
            "pool[0].tear_down",
            "window=null",
            "document=null",
        ]
    );
}

#[test]
fn unit_one_tear_down_per_pool_member() {
    // The pool forEach visits every member once (the pool is push-built,
    // hence dense — the callback port's observation); for each length
    // the pool events are exactly the member indices in order, the
    // other five effects unchanged.
    for pool_len in 0..=5usize {
        let log = run(pool_len);
        let pool_events: Vec<String> = log
            .iter()
            .filter(|event| event.starts_with("pool["))
            .cloned()
            .collect();
        assert_eq!(pool_events.len(), pool_len);
        for (index, event) in pool_events.iter().enumerate() {
            assert_eq!(event, &format!("pool[{index}].tear_down"));
        }
        assert_eq!(log.first().map(String::as_str), Some("initialized=false"));
        assert_eq!(log.last().map(String::as_str), Some("document=null"));
    }
}

#[test]
fn edge_zero_pool_runs_the_rest() {
    // An empty pool: no member tear_downs, but the full sequence still
    // runs — there is no early return on the empty pool.
    assert_eq!(
        run(0),
        vec![
            "initialized=false",
            "selector.tear_down",
            "selector=null",
            "window=null",
            "document=null",
        ]
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (distinct style): the expected log is built
    // as an explicit chain per pool length; the port matches for every
    // length in the sample.
    for pool_len in 0..=6usize {
        let mut reference: Vec<String> = Vec::new();
        reference.push("initialized=false".to_string());
        reference.push("selector.tear_down".to_string());
        reference.push("selector=null".to_string());
        for index in 0..pool_len {
            reference.push(format!("pool[{index}].tear_down"));
        }
        reference.push("window=null".to_string());
        reference.push("document=null".to_string());
        assert_eq!(run(pool_len), reference);
    }
}

#[test]
fn edge_large_pool_no_cap() {
    // The pool path carries NO pool-size cap — the admission-rule
    // `for_each` (handleZap family) caps at the pool size, this
    // tear_down does not (the divergent-sibling observation of the
    // callback port). 5000 members: all torn down, in order.
    let log = run(5000);
    assert_eq!(log.len(), 5 + 5000);
    assert_eq!(log[3], "pool[0].tear_down");
    assert_eq!(log[5002], "pool[4999].tear_down");
}

#[test]
fn family_pin_pool_path_matches_callback_port() {
    // Family pin (Q0659 <-> its pool-callback row): the pool path of
    // `tear_down` is exactly the dedicated callback port — same lengths,
    // same per-member calls, no second model of the loop.
    for pool_len in 0..=8usize {
        let mut direct: Vec<usize> = Vec::new();
        teardown_for_each(pool_len, |index| direct.push(index));
        let pool_events: Vec<usize> = run(pool_len)
            .iter()
            .filter_map(|event| {
                event
                    .strip_prefix("pool[")
                    .and_then(|rest| rest.strip_suffix("].tear_down"))
                    .and_then(|index| index.parse().ok())
            })
            .collect();
        assert_eq!(pool_events, direct);
    }
}

#[test]
fn security_no_dom_no_ffm_surface() {
    // Security: the surface is six closures plus a length — no DOM, no
    // window/document types, no FFM. Every length in the sample yields
    // exactly the five fixed effects plus one event per member; no
    // panic, no extra events.
    for pool_len in [0usize, 1, 2, 17, 100_000] {
        let log = run(pool_len);
        assert_eq!(log.len(), 5 + pool_len);
    }
}
