// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updateCurrentBoost()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1474` (Q0509 — size 8):
// `const boost = gZenBoostsManager.loadBoostFromStore(this
// .boostInfo.domain, this.boostInfo.id); boost.boostEntry.boostData =
// this.currentBoostData; gZenBoostsManager.updateBoost(boost);` —
// the THREE-leg order (load → write → commit) port-side. Citation:
// ZenBoostsEditor.mjs:1474 — the queue row Q0509 (own line, exact,
// no range). Pins from probe b210_probe.js P3 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::update_current_boost;
use std::cell::RefCell;

/// The IN-TEST reference — an independent three-leg model.
fn ref_update(seen: &mut Vec<String>, domain: &str, id: &str, data: u64) {
    // JS: loadBoostFromStore(domain, id) → write → updateBoost.
    seen.push(format!("load:{domain}:{id}"));
    seen.push(format!("write:{data}"));
    seen.push("commit".to_string());
}

#[test]
fn unit_load_args_forward() {
    // P3: the domain/id pair reaches the store-load seam verbatim.
    let args = RefCell::new((String::new(), String::new()));
    update_current_boost(
        "zen.example",
        "boost-7",
        42,
        |d, i| {
            *args.borrow_mut() = (d.to_string(), i.to_string());
            7
        },
        |_, _| (),
        |_| (),
    );
    assert_eq!(
        *args.borrow(),
        ("zen.example".to_string(), "boost-7".to_string())
    );
}

#[test]
fn unit_order_load_write_commit() {
    // P3 order witness: load FIRST, write SECOND, commit THIRD.
    let order = RefCell::new(Vec::new());
    update_current_boost(
        "d",
        "i",
        1,
        |_, _| {
            order.borrow_mut().push("load");
            7
        },
        |_, _| order.borrow_mut().push("write"),
        |_| order.borrow_mut().push("commit"),
    );
    assert_eq!(*order.borrow(), vec!["load", "write", "commit"]);
}

#[test]
fn unit_write_receives_loaded_handle_and_data() {
    // The write seam gets the LOADED boost handle (flowing from the
    // load leg) + the injected currentBoostData handle.
    let pair = RefCell::new((0u64, 0u64));
    update_current_boost(
        "d",
        "i",
        99,
        |_, _| 42,
        |b, d| {
            *pair.borrow_mut() = (b, d);
        },
        |_| (),
    );
    assert_eq!(*pair.borrow(), (42, 99));
}

#[test]
fn unit_commit_receives_handle() {
    // The commit seam receives the SAME loaded handle.
    let seen = std::cell::Cell::new(0);
    update_current_boost("d", "i", 1, |_, _| 77, |_, _| (), |b| seen.set(b));
    assert_eq!(seen.get(), 77);
}

#[test]
fn unit_each_seam_once() {
    // One call in — one load + one write + one commit.
    let calls = std::cell::Cell::new(0);
    update_current_boost(
        "d",
        "i",
        1,
        |_, _| {
            calls.set(calls.get() + 1);
            7
        },
        |_, _| calls.set(calls.get() + 1),
        |_| calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 3);
}

#[test]
fn unit_security_empty_strings_no_panic() {
    // Security pin: empty domain/id strings flow through the seams.
    let args = RefCell::new((String::new(), String::new()));
    update_current_boost(
        "",
        "",
        0,
        |d, i| {
            *args.borrow_mut() = (d.to_string(), i.to_string());
            1
        },
        |_, _| (),
        |_| (),
    );
    assert_eq!(*args.borrow(), (String::new(), String::new()));
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: the extreme handles (data + boost) pass cleanly.
    let pair = RefCell::new((0u64, 0u64));
    update_current_boost(
        "d",
        "i",
        u64::MAX,
        |_, _| u64::MAX,
        |b, d| *pair.borrow_mut() = (b, d),
        |_| (),
    );
    assert_eq!(*pair.borrow(), (u64::MAX, u64::MAX));
}

#[test]
fn family_pair_shared_load_seam_shape() {
    // Family pin: the sibling load→*→commit lifecycle — the
    // delete_boost port uses the SAME store-load seam shape (domain
    // + id → handle) but a DESTRUCTIVE tail (delete → clear →
    // close); this port commits (write → updateBoost) — witness:
    // both load seams receive identical arguments.
    let this_args = RefCell::new((String::new(), String::new()));
    update_current_boost(
        "dom",
        "id1",
        1,
        |d, i| {
            *this_args.borrow_mut() = (d.to_string(), i.to_string());
            7
        },
        |_, _| (),
        |_| (),
    );
    let sibling_args = RefCell::new((String::new(), String::new()));
    rewritten_rust::zen::boosts::delete_boost(
        "dom",
        "id1",
        |d, i| {
            *sibling_args.borrow_mut() = (d.to_string(), i.to_string());
            7
        },
        |_| (),
        || (),
        || (),
    );
    assert_eq!(*this_args.borrow(), *sibling_args.borrow());
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift (the i%3 spread covers
    // three domain/id shapes).
    for i in 0..1000 {
        let domain = match i % 3 {
            0 => "dom-a",
            1 => "dom-b",
            _ => "dom-c",
        };
        let id = format!("id-{i}");
        let mut expect = Vec::new();
        ref_update(&mut expect, domain, &id, i);
        let seen = RefCell::new(Vec::new());
        update_current_boost(
            domain,
            &id,
            i as u64,
            |d, inn| {
                seen.borrow_mut().push(format!("load:{d}:{inn}"));
                7
            },
            |_, data| seen.borrow_mut().push(format!("write:{data}")),
            |_| seen.borrow_mut().push("commit".to_string()),
        );
        assert_eq!(*seen.borrow(), expect, "case {i}");
    }
}
