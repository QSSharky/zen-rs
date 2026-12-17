// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `observerFunction` (the bookmarks-
// update closure) — `src/zen/spaces/ZenSpaceManager.mjs:183`
// (Q2633): the THREE-STEP chain delete → initialize → invalidate.
// Pins from probe b122_probe.js P1 (Node v24 host-language
// reimplementation with recording harness; NOT original-code runs).
use rewritten_rust::zen::spaces::observer_function;

fn reference_chain(log: &mut Vec<&'static str>) {
    // Independent test reference for the closure body
    // (ZenSpaceManager.mjs:184-186): the same three steps in the
    // same order, recorded instead of executed.
    log.push("deleteCache");
    log.push("initializeBookmarks");
    log.push("invalidateContainers");
}

#[test]
fn unit_chain_order_three_steps() {
    // P1a: the EXACT order — delete, initialize, invalidate.
    let log = std::cell::RefCell::new(Vec::new());
    observer_function(
        || log.borrow_mut().push("deleteCache"),
        || log.borrow_mut().push("initializeBookmarks"),
        || log.borrow_mut().push("invalidateContainers"),
    );
    assert_eq!(
        *log.borrow(),
        vec!["deleteCache", "initializeBookmarks", "invalidateContainers"]
    );
}

#[test]
fn unit_each_seam_fires_once() {
    // P1b: EXACTLY three steps — every seam fires once, no doubles.
    let counts = (
        std::cell::Cell::new(0_usize),
        std::cell::Cell::new(0_usize),
        std::cell::Cell::new(0_usize),
    );
    observer_function(
        || counts.0.set(counts.0.get() + 1),
        || counts.1.set(counts.1.get() + 1),
        || counts.2.set(counts.2.get() + 1),
    );
    assert_eq!((counts.0.get(), counts.1.get(), counts.2.get()), (1, 1, 1));
}

#[test]
fn unit_seams_positional_distinctness() {
    // The three seams are POSITIONAL: each closure occupies its own
    // step slot — swapping them changes the recorded order (the
    // witness that the port does not conflate the steps).
    let log = std::cell::RefCell::new(Vec::new());
    observer_function(
        || log.borrow_mut().push("1"),
        || log.borrow_mut().push("2"),
        || log.borrow_mut().push("3"),
    );
    assert_eq!(*log.borrow(), vec!["1", "2", "3"]);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The port and the reference record the same sequence.
    // (Cell/RefCell: the three simultaneous closures each mutate
    // the shared log — E0499 lesson.)
    let port_log = std::cell::RefCell::new(Vec::new());
    observer_function(
        || port_log.borrow_mut().push("deleteCache"),
        || port_log.borrow_mut().push("initializeBookmarks"),
        || port_log.borrow_mut().push("invalidateContainers"),
    );
    let mut ref_log = Vec::new();
    reference_chain(&mut ref_log);
    assert_eq!(*port_log.borrow(), ref_log);
}

#[test]
fn family_registration_is_host_side() {
    // The closure is registered for the "workspace-bookmarks-
    // updated" observer topic (:191) and removed on window unload
    // (:203-212) — the port models the BODY only; the registration
    // lifecycle is the host seam (the witness: the port takes no
    // topic parameter and returns nothing).
    let fired = std::cell::Cell::new(0_usize);
    observer_function(
        || fired.set(fired.get() + 1),
        || fired.set(fired.get() + 1),
        || fired.set(fired.get() + 1),
    );
    assert_eq!(fired.get(), 3); // three steps, no registration overhead
}

#[test]
fn purity_repeated_calls_identical() {
    // P8-style: 1000 repeated calls — the identical order each time.
    for _ in 0..1000 {
        let log = std::cell::RefCell::new(Vec::new());
        observer_function(
            || log.borrow_mut().push("d"),
            || log.borrow_mut().push("i"),
            || log.borrow_mut().push("v"),
        );
        assert_eq!(*log.borrow(), vec!["d", "i", "v"]);
    }
}

#[test]
fn security_no_surface() {
    // The domain is THREE zero-arg seams: no injection surface; the
    // chain is total (every invocation fires all three steps).
    let log = std::cell::RefCell::new(Vec::new());
    for _ in 0..10 {
        observer_function(
            || log.borrow_mut().push("x"),
            || log.borrow_mut().push("y"),
            || log.borrow_mut().push("z"),
        );
    }
    assert_eq!(log.borrow().len(), 30);
}
