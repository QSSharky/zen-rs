// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getSessionRestoreFragment(aTabData)`
// — `src/zen/spaces/ZenSpaceManager.mjs:565` (Q2660): the
// fragment cache (Map get; falsy-miss → create + set; hit →
// cached). Pins from probe b125_probe.js P3/P6/P7 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::get_session_restore_fragment;

#[test]
fn unit_miss_creates_and_sets() {
    // P3a: the Map miss — createDocumentFragment + set, the new
    // fragment returns.
    let store: Vec<(u64, u64)> = Vec::new();
    let mut created = 0;
    let mut stored: Vec<(u64, u64)> = Vec::new();
    let got = get_session_restore_fragment(
        1,
        |c| store.iter().find(|(k, _)| *k == c).map(|(_, v)| *v),
        || {
            created += 1;
            100
        },
        |c, f| stored.push((c, f)),
    );
    assert_eq!(got, 100);
    assert_eq!(created, 1);
    assert_eq!(stored, vec![(1, 100)]);
}

#[test]
fn unit_hit_returns_cached() {
    // P3b: the Map hit — NO create, NO set.
    let mut created = 0;
    let mut stored = Vec::new();
    let got = get_session_restore_fragment(
        1,
        |c| if c == 1 { Some(55) } else { None },
        || {
            created += 1;
            100
        },
        |_, _| stored.push(1),
    );
    assert_eq!(got, 55);
    assert_eq!(created, 0);
    assert!(stored.is_empty());
}

#[test]
fn unit_one_fragment_per_container() {
    // P3c: the same container twice — the SAME fragment, create
    // fires once.
    let store = std::cell::RefCell::new(Vec::new());
    let created = std::cell::Cell::new(0);
    let first = get_session_restore_fragment(
        1,
        |c| {
            store
                .borrow()
                .iter()
                .find(|(k, _)| *k == c)
                .map(|(_, v)| *v)
        },
        || {
            created.set(created.get() + 1);
            200
        },
        |c, f| store.borrow_mut().push((c, f)),
    );
    let second = get_session_restore_fragment(
        1,
        |c| {
            store
                .borrow()
                .iter()
                .find(|(k, _)| *k == c)
                .map(|(_, v)| *v)
        },
        || {
            created.set(created.get() + 1);
            200
        },
        |c, f| store.borrow_mut().push((c, f)),
    );
    assert_eq!(first, second);
    assert_eq!(created.get(), 1);
}

#[test]
fn unit_different_containers_independent() {
    // Different containers — independent fragments.
    let store = std::cell::RefCell::new(Vec::new());
    let a = get_session_restore_fragment(
        1,
        |c| {
            store
                .borrow()
                .iter()
                .find(|(k, _)| *k == c)
                .map(|(_, v)| *v)
        },
        || 300,
        |c, f| store.borrow_mut().push((c, f)),
    );
    let b = get_session_restore_fragment(
        2,
        |c| {
            store
                .borrow()
                .iter()
                .find(|(k, _)| *k == c)
                .map(|(_, v)| *v)
        },
        || 400,
        |c, f| store.borrow_mut().push((c, f)),
    );
    assert_eq!(a, 300);
    assert_eq!(b, 400);
}

#[test]
fn unit_some_zero_handle_is_a_hit() {
    // The port's Option semantics: Some(0) is a HIT (the handle
    // value is never truthiness-tested — contrast the JS falsy
    // check on an always-truthy object, P3d).
    let mut created = 0;
    let got = get_session_restore_fragment(
        1,
        |_| Some(0),
        || {
            created += 1;
            999
        },
        |_, _| {},
    );
    assert_eq!(got, 0);
    assert_eq!(created, 0);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpaceManager.mjs:566-572): a
    // BTreeMap-based store; the reference returns (fragment,
    // created?) from the PRE-call state.
    let reference = |pre: &std::collections::BTreeMap<u64, u64>, container: u64| -> (u64, bool) {
        match pre.get(&container) {
            Some(fragment) => (*fragment, false),
            None => (500 + container, true),
        }
    };
    let mut real = std::collections::BTreeMap::new();
    real.insert(1, 600); // the seeded hit container
    for container in [0_u64, 1, 42] {
        let pre = real.clone();
        let created = std::cell::Cell::new(false);
        let got = get_session_restore_fragment(
            container,
            |c| pre.get(&c).copied(),
            || {
                created.set(true);
                500 + container
            },
            |c, f| {
                real.insert(c, f);
            },
        );
        let (expected_fragment, expected_created) = reference(&pre, container);
        assert_eq!(got, expected_fragment, "container={container}");
        assert_eq!(created.get(), expected_created, "container={container}");
        // The store holds the returned fragment.
        assert_eq!(real.get(&container), Some(&got));
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P7: 1000 calls — the identical outcome per store state.
    for i in 0..1000 {
        let seeded = i % 2 == 0;
        let mut created = 0;
        let got = get_session_restore_fragment(
            1,
            |_| if seeded { Some(7) } else { None },
            || {
                created += 1;
                8
            },
            |_, _| {},
        );
        let expected = if seeded { 7 } else { 8 };
        assert_eq!(got, expected, "i={i}");
        assert_eq!(created, usize::from(!seeded), "i={i}");
    }
}

#[test]
fn security_no_surface() {
    // The container handle is inert data (a Map key); no
    // interpretation surface.
    let got = get_session_restore_fragment(u64::MAX, |_| None, || 1, |_, _| {});
    assert_eq!(got, 1);
    let got2 = get_session_restore_fragment(0, |_| None, || 2, |_, _| {});
    assert_eq!(got2, 2);
}

#[test]
fn family_link_q2662_note() {
    // P6b: the container input is resolved by
    // #sessionRestoreContainer (the Q2662 row, :598 — separate
    // line); this port consumes the resolved handle. The essentials
    // anchor side is the Q2663 sibling.
    use rewritten_rust::zen::spaces::session_restore_anchor;
    // A non-essentials container yields an anchor (the flush
    // insertBefore target, Q2661 row).
    let anchor = session_restore_anchor(5, |_, _| false, |c| Some(c * 10));
    assert_eq!(anchor, Some(50));
}
