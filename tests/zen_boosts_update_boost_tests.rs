// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updateBoost(boost)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:482` (queue row Q0549 — own
// line, exact, no range; size 9): the destructure + getOrCreate +
// boostEntries.set + syncBoostToBackend + notify sequence.
// Pins from probe b247_probe.js U1–U7 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::update_boost;
use std::cell::RefCell;

/// The four-leg log: one entry per leg in call order, carrying the raw
/// values (the probe U-series witness).
#[derive(Debug, PartialEq, Eq)]
enum Leg {
    GetOrCreate(Option<String>),
    Set(Option<String>, Option<String>, TestEntry),
    Sync(Option<String>),
    Notify(Option<u64>, String),
}

/// The generic `<E>` entry carrier for these tests (the factory
/// EmptyBoostEntry / opaque stored BoostEntry origins — nothing
/// fabricated at the port level).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TestEntry(&'static str);

#[derive(Default)]
struct LegLog {
    legs: RefCell<Vec<Leg>>,
}

#[test]
fn unit_full_four_leg_sequence() {
    // Probe U1: the FULL order — getOrCreate → set → sync → notify —
    // with every leg's raw values.
    let log = LegLog::default();
    let entry = TestEntry("e1");
    update_boost(
        Some("d.com"),
        Some("i-1"),
        entry,
        |domain| {
            log.legs
                .borrow_mut()
                .push(Leg::GetOrCreate(domain.map(str::to_string)));
        },
        |domain, id, e| {
            log.legs.borrow_mut().push(Leg::Set(
                domain.map(str::to_string),
                id.map(str::to_string),
                e,
            ));
        },
        |domain| {
            log.legs
                .borrow_mut()
                .push(Leg::Sync(domain.map(str::to_string)));
        },
        |subject, topic| {
            log.legs
                .borrow_mut()
                .push(Leg::Notify(subject, topic.to_string()));
        },
    );
    assert_eq!(
        *log.legs.borrow(),
        vec![
            Leg::GetOrCreate(Some("d.com".to_string())),
            Leg::Set(
                Some("d.com".to_string()),
                Some("i-1".to_string()),
                TestEntry("e1")
            ),
            Leg::Sync(Some("d.com".to_string())),
            Leg::Notify(None, "zen-boosts-update".to_string()),
        ]
    );
}

#[test]
fn unit_domain_null_passthrough() {
    // Probe U2: the destructure carries the raw domain — null flows
    // into getOrCreate AND sync VERBATIM.
    let log = LegLog::default();
    update_boost(
        None,
        Some("i-1"),
        TestEntry("e1"),
        |domain| {
            log.legs
                .borrow_mut()
                .push(Leg::GetOrCreate(domain.map(str::to_string)));
        },
        |_, _, _| {},
        |domain| {
            log.legs
                .borrow_mut()
                .push(Leg::Sync(domain.map(str::to_string)));
        },
        |_, _| {},
    );
    assert_eq!(
        *log.legs.borrow(),
        vec![Leg::GetOrCreate(None), Leg::Sync(None)]
    );
}

#[test]
fn unit_id_null_passthrough() {
    // Probe U3: the null id flows into the set leg VERBATIM (the JS
    // Map.set(null, ...) is legal — the editor loadBoostFromStore
    // route carries the raw falsy id).
    let log = LegLog::default();
    update_boost(
        Some("d.com"),
        None,
        TestEntry("e1"),
        |_| {},
        |domain, id, e| {
            log.legs.borrow_mut().push(Leg::Set(
                domain.map(str::to_string),
                id.map(str::to_string),
                e,
            ));
        },
        |_| {},
        |_, _| {},
    );
    assert_eq!(
        *log.legs.borrow(),
        vec![Leg::Set(Some("d.com".to_string()), None, TestEntry("e1"))]
    );
}

#[test]
fn unit_notify_topic_verbatim() {
    // Probe U4: the composed Q0550 notify port — the subject is the
    // literal NULL (None) and the topic «zen-boosts-update» rides
    // INSIDE the port (the B246 unzap composition precedent).
    let log = LegLog::default();
    update_boost(
        Some("d.com"),
        Some("i-1"),
        TestEntry("e1"),
        |_| {},
        |_, _, _| {},
        |_| {},
        |subject, topic| {
            log.legs
                .borrow_mut()
                .push(Leg::Notify(subject, topic.to_string()));
        },
    );
    let legs = log.legs.borrow();
    let notifies: Vec<&Leg> = legs
        .iter()
        .filter(|l| matches!(l, Leg::Notify(..)))
        .collect();
    assert_eq!(notifies.len(), 1);
    assert_eq!(
        notifies[0],
        &Leg::Notify(None, "zen-boosts-update".to_string())
    );
}

#[test]
fn unit_get_or_create_fires_once_with_domain() {
    // The getOrCreate leg fires EXACTLY once with the domain value
    // (probe U7 — the result is NOT captured as a value; the set leg
    // re-resolves through caller state).
    let log = LegLog::default();
    update_boost(
        Some("d.com"),
        Some("i-1"),
        TestEntry("e1"),
        |domain| {
            log.legs
                .borrow_mut()
                .push(Leg::GetOrCreate(domain.map(str::to_string)));
        },
        |_, _, _| {},
        |_| {},
        |_, _| {},
    );
    let legs = log.legs.borrow();
    let creates: Vec<&Leg> = legs
        .iter()
        .filter(|l| matches!(l, Leg::GetOrCreate(..)))
        .collect();
    assert_eq!(creates.len(), 1);
    assert_eq!(creates[0], &Leg::GetOrCreate(Some("d.com".to_string())));
}

#[test]
fn unit_set_carries_domain_id_entry_verbatim() {
    // The set leg carries (domain, id, entry) VERBATIM — the three
    // destructured members.
    let log = LegLog::default();
    let entry = TestEntry("payload");
    update_boost(
        Some("x.y"),
        Some("id-9"),
        entry,
        |_| {},
        |domain, id, e| {
            log.legs.borrow_mut().push(Leg::Set(
                domain.map(str::to_string),
                id.map(str::to_string),
                e,
            ));
        },
        |_| {},
        |_, _| {},
    );
    assert_eq!(
        *log.legs.borrow(),
        vec![Leg::Set(
            Some("x.y".to_string()),
            Some("id-9".to_string()),
            TestEntry("payload")
        )]
    );
}

#[test]
fn unit_sync_carries_raw_domain() {
    // The syncBoostToBackend leg (the Q0525 NOT_STARTED seam —
    // unported-covering rule) carries the RAW domain.
    let log = LegLog::default();
    update_boost(
        Some("d.com"),
        Some("i-1"),
        TestEntry("e1"),
        |_| {},
        |_, _, _| {},
        |domain| {
            log.legs
                .borrow_mut()
                .push(Leg::Sync(domain.map(str::to_string)));
        },
        |_, _| {},
    );
    let legs = log.legs.borrow();
    let syncs: Vec<&Leg> = legs.iter().filter(|l| matches!(l, Leg::Sync(..))).collect();
    assert_eq!(syncs.len(), 1);
    assert_eq!(syncs[0], &Leg::Sync(Some("d.com".to_string())));
}

#[test]
fn unit_generic_entry_carrier_flows_untouched() {
    // The `<E>` entry carrier is GENERIC — an arbitrary test type
    // flows from the argument into the set leg UNTOUCHED (the
    // save_boost_to_store generic-B precedent).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct OtherEntry(u32);
    let seen: RefCell<Vec<Option<u32>>> = RefCell::new(Vec::new());
    update_boost(
        Some("d.com"),
        Some("i-1"),
        OtherEntry(42),
        |_| {},
        |_, _, e: OtherEntry| {
            seen.borrow_mut().push(Some(e.0));
        },
        |_| {},
        |_, _| {},
    );
    assert_eq!(*seen.borrow(), vec![Some(42)]);
}
