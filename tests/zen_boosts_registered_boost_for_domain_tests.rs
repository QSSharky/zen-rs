// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `registeredBoostForDomain(domain)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:663` (queue row Q0559 — own
// line, exact, no range; size 10): the #getDomainEntry guard + the
// loadActiveBoostFromStore chain with the changeWasMade ?? false tail.
// Pins from probe b247_probe.js R1–R8 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::registered_boost_for_domain;
use std::cell::RefCell;

/// The two-leg log: getDomainEntry THEN loadActive (guard-first
/// order — the probe R8 witness).
#[derive(Debug, PartialEq, Eq)]
enum Leg {
    GetDomainEntry(Option<String>),
    LoadActive(Option<String>),
}

/// The generic `<E>` entry carrier (the guard tests PRESENCE only —
/// nothing fabricated at the port level).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TestCarrier;

#[derive(Default)]
struct LegLog {
    legs: RefCell<Vec<Leg>>,
}

/// The get_domain_entry high-level seam (the load_active_boost_from_store
/// precedent — the raw falsy domain flows in).
fn get_entry_seam(
    log: &LegLog,
    entry: Option<TestCarrier>,
) -> impl FnOnce(Option<&str>) -> Option<TestCarrier> + '_ {
    move |domain: Option<&str>| {
        log.legs
            .borrow_mut()
            .push(Leg::GetDomainEntry(domain.map(str::to_string)));
        entry
    }
}

/// The load-active rideback seam (the chain boost?.boostEntry.boostData.
/// changeWasMade ?? false rides back host-side — the apply_size_override
/// load_size_override precedent).
fn load_seam(log: &LegLog, answer: bool) -> impl FnOnce(Option<&str>) -> bool + '_ {
    move |domain: Option<&str>| {
        log.legs
            .borrow_mut()
            .push(Leg::LoadActive(domain.map(str::to_string)));
        answer
    }
}

/// Independent test reference for the original body
/// (ZenBoostsManager.sys.mjs:663-672): the guard + the chain tail.
fn reference_registered(entry_present: bool, change_was_made: bool) -> bool {
    if entry_present {
        change_was_made
    } else {
        false
    }
}

#[test]
fn unit_entry_absent_false_load_never_fires() {
    // Probe R1: the entry absent → false; the loadActive leg NEVER
    // fires (the guard witness).
    let log = LegLog::default();
    let r = registered_boost_for_domain(
        Some("d.com"),
        get_entry_seam(&log, None),
        load_seam(&log, true),
    );
    assert!(!r);
    assert_eq!(
        *log.legs.borrow(),
        vec![Leg::GetDomainEntry(Some("d.com".to_string()))]
    );
    assert!(!reference_registered(false, true));
}

#[test]
fn unit_entry_present_load_fires_with_answer() {
    // The entry present → the loadActive leg fires with the domain and
    // its answer is returned.
    let log = LegLog::default();
    let r = registered_boost_for_domain(
        Some("d.com"),
        get_entry_seam(&log, Some(TestCarrier)),
        load_seam(&log, true),
    );
    assert!(r);
    assert_eq!(
        *log.legs.borrow(),
        vec![
            Leg::GetDomainEntry(Some("d.com".to_string())),
            Leg::LoadActive(Some("d.com".to_string())),
        ]
    );
    assert!(reference_registered(true, true));
}

#[test]
fn unit_load_false_answer_returns_false() {
    // The entry present + the chain answer false → false (the R4
    // mirror: changeWasMade false).
    let log = LegLog::default();
    let r = registered_boost_for_domain(
        Some("d.com"),
        get_entry_seam(&log, Some(TestCarrier)),
        load_seam(&log, false),
    );
    assert!(!r);
    assert_eq!(log.legs.borrow().len(), 2);
    assert!(!reference_registered(true, false));
}

#[test]
fn unit_guard_first_order() {
    // Probe R8: getDomainEntry PRECEDES loadActive — the load leg runs
    // only through the guard.
    let log = LegLog::default();
    registered_boost_for_domain(
        Some("d.com"),
        get_entry_seam(&log, Some(TestCarrier)),
        load_seam(&log, true),
    );
    let legs = log.legs.borrow();
    assert_eq!(
        *legs,
        vec![
            Leg::GetDomainEntry(Some("d.com".to_string())),
            Leg::LoadActive(Some("d.com".to_string())),
        ]
    );
    assert!(matches!(legs[0], Leg::GetDomainEntry(_)));
    assert!(matches!(legs[1], Leg::LoadActive(_)));
}

#[test]
fn unit_domain_none_flows_to_seams() {
    // The falsy-carrying domain: None flows into the getDomainEntry
    // seam VERBATIM (the load-position RAW precedent — the null route
    // via updateBoost → #syncBoostToBackend(null)).
    let log = LegLog::default();
    let r = registered_boost_for_domain(None, get_entry_seam(&log, None), load_seam(&log, true));
    assert!(!r);
    assert_eq!(*log.legs.borrow(), vec![Leg::GetDomainEntry(None)]);
}

#[test]
fn unit_domain_none_entry_present_loads_with_none() {
    // None domain + entry present → the loadActive leg fires with None
    // (the raw domain flows through both seams).
    let log = LegLog::default();
    let r = registered_boost_for_domain(
        None,
        get_entry_seam(&log, Some(TestCarrier)),
        load_seam(&log, true),
    );
    assert!(r);
    assert_eq!(
        *log.legs.borrow(),
        vec![Leg::GetDomainEntry(None), Leg::LoadActive(None)]
    );
}

#[test]
fn unit_empty_string_domain_verbatim() {
    // Some("") — the empty string rides VERBATIM into both seams (the
    // falsy-carrying convention: only None/Some distinguish).
    let log = LegLog::default();
    registered_boost_for_domain(
        Some(""),
        get_entry_seam(&log, Some(TestCarrier)),
        load_seam(&log, false),
    );
    assert_eq!(
        *log.legs.borrow(),
        vec![
            Leg::GetDomainEntry(Some(String::new())),
            Leg::LoadActive(Some(String::new())),
        ]
    );
}

#[test]
fn unit_generic_carrier_other_type() {
    // The `<E>` carrier is GENERIC — an arbitrary test type works in
    // the get_domain_entry seam (the guard tests presence only).
    let log = LegLog::default();
    let r = registered_boost_for_domain(
        Some("d.com"),
        |domain: Option<&str>| {
            log.legs
                .borrow_mut()
                .push(Leg::GetDomainEntry(domain.map(str::to_string)));
            Some(42u8)
        },
        load_seam(&log, true),
    );
    assert!(r);
    assert_eq!(log.legs.borrow().len(), 2);
}
