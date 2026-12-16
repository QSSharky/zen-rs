// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `saveBoostToStore(boost)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:504` (Q0551): a TRUTHY
// boost fires updateBoost FIRST, then writeToDisk + notify in the
// observed order; null/undefined skip the update. Probe pins
// (/tmp/opencode/b103_probe.js P6/P7/P8b; Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::save_boost_to_store;
use std::cell::Cell;
use std::cell::RefCell;

/// The recording harness: the seam call order plus the captured boost.
#[derive(Default)]
struct Recorder {
    order: RefCell<Vec<String>>,
    boost: RefCell<Option<String>>,
}

#[test]
fn unit_truthy_boost_order_update_write_notify() {
    // Probe P6a: Some(boost) — update FIRST (with the EXACT boost),
    // then write, then notify (the observed order; a swapped order
    // fails the compare).
    let rec = Recorder::default();
    save_boost_to_store(
        Some("b1".to_string()),
        |b| {
            rec.order.borrow_mut().push("update".to_string());
            *rec.boost.borrow_mut() = Some(b);
        },
        || rec.order.borrow_mut().push("write".to_string()),
        || rec.order.borrow_mut().push("notify".to_string()),
    );
    assert_eq!(
        *rec.order.borrow(),
        vec![
            "update".to_string(),
            "write".to_string(),
            "notify".to_string()
        ]
    );
    assert_eq!(*rec.boost.borrow(), Some("b1".to_string()));
}

#[test]
fn unit_none_skips_update_still_writes_notifies() {
    // Probe P7: None (the JS null stand-in) — update does NOT fire;
    // write + notify STILL fire in order (the JSDoc "If null, only
    // saves existing boosts").
    let rec = Recorder::default();
    save_boost_to_store::<String>(
        None,
        |_b| rec.order.borrow_mut().push("update".to_string()),
        || rec.order.borrow_mut().push("write".to_string()),
        || rec.order.borrow_mut().push("notify".to_string()),
    );
    assert_eq!(
        *rec.order.borrow(),
        vec!["write".to_string(), "notify".to_string()]
    );
}

#[test]
fn edge_boost_identity_verbatim() {
    // The boost flows byte-for-byte (unicode, dots, braces — no
    // transformation, no normalization).
    let rec = Recorder::default();
    let boost = "домен.{ид}";
    save_boost_to_store(
        Some(boost.to_string()),
        |b| *rec.boost.borrow_mut() = Some(b),
        || {},
        || {},
    );
    assert_eq!(*rec.boost.borrow(), Some(boost.to_string()));
}

#[test]
fn pin_write_notify_always_fire() {
    // Probe P7/P8b: write + notify fire for BOTH Some and None —
    // exactly once each, in order (the unconditional tail).
    for boost in [Some("a".to_string()), None] {
        let rec = Recorder::default();
        save_boost_to_store(
            boost,
            |_| {},
            || rec.order.borrow_mut().push("w".to_string()),
            || rec.order.borrow_mut().push("n".to_string()),
        );
        assert_eq!(*rec.order.borrow(), vec!["w".to_string(), "n".to_string()]);
    }
}

#[test]
fn family_pin_generic_carrier_instantiations() {
    // The <B> carrier instantiates across shapes — no concrete type
    // is fabricated by the port.
    let ints = RefCell::new(Vec::<i64>::new());
    save_boost_to_store(Some(7i64), |b| ints.borrow_mut().push(b), || {}, || {});
    assert_eq!(*ints.borrow(), vec![7i64]);
    let strs = Cell::new(0usize);
    save_boost_to_store::<String>(
        Some(String::new()),
        |_| strs.set(strs.get() + 1),
        || {},
        || {},
    );
    assert_eq!(strs.get(), 1);
}

#[test]
fn purity_repeated_calls_identical() {
    // Probe P8b: repeated calls are stateless — the even/odd pattern
    // (Some → uwn / None → wn) is identical every time.
    for k in 0..3 {
        let rec = Recorder::default();
        save_boost_to_store(
            if k % 2 == 0 {
                Some("b".to_string())
            } else {
                None
            },
            |_| rec.order.borrow_mut().push("u".to_string()),
            || rec.order.borrow_mut().push("w".to_string()),
            || rec.order.borrow_mut().push("n".to_string()),
        );
        let expected = if k % 2 == 0 {
            vec!["u".to_string(), "w".to_string(), "n".to_string()]
        } else {
            vec!["w".to_string(), "n".to_string()]
        };
        assert_eq!(*rec.order.borrow(), expected);
    }
}

#[test]
fn security_thousand_calls_total() {
    // 1000 alternating Some/None calls — total, no crash (the counter
    // witness: write + notify always; update on even k).
    let writes = Cell::new(0usize);
    let notifies = Cell::new(0usize);
    let updates = Cell::new(0usize);
    for k in 0..1000usize {
        let boost = if k % 2 == 0 { Some(k) } else { None };
        save_boost_to_store(
            boost,
            |_| updates.set(updates.get() + 1),
            || writes.set(writes.get() + 1),
            || notifies.set(notifies.get() + 1),
        );
    }
    assert_eq!(writes.get(), 1000);
    assert_eq!(notifies.get(), 1000);
    assert_eq!(updates.get(), 500);
}
