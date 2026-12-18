// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#deleteGlance(glanceID)` —
// `src/zen/glance/ZenGlanceManager.mjs:1250` (Q1261 — size 11):
// the `!entry` GUARD (absent entry → ZERO legs) + the glances
// delete + the ??-chain/typeof-string guard (host-resolved) +
// the URL.revokeObjectURL — 1/2 legs. Citation:
// ZenGlanceManager.mjs:1250 — the queue row Q1261 (own line,
// exact, no range). Pins from probe b224_probe.js P2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::delete_glance;
use std::cell::RefCell;

fn run_dg(
    order: &RefCell<Vec<String>>,
    glance_id: u64,
    entry_present: bool,
    resolved_url: Option<u64>,
) {
    delete_glance(
        glance_id,
        entry_present,
        resolved_url,
        |id| order.borrow_mut().push(format!("deleteGlanceEntry:{id}")),
        |url| order.borrow_mut().push(format!("revokeObjectURL:{url}")),
    );
}

#[test]
fn unit_reference_present_path() {
    // P2: the reference present-path sequence matches.
    let order = RefCell::new(Vec::new());
    run_dg(&order, 99, true, Some(77));
    assert_eq!(
        *order.borrow(),
        vec!["deleteGlanceEntry:99", "revokeObjectURL:77"]
    );
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn order_exact_sequence() {
    // P2: the EXACT order — the glances delete BEFORE the
    // revokeObjectURL (the JS source order).
    let order = RefCell::new(Vec::new());
    run_dg(&order, 99, true, Some(77));
    let legs = order.borrow();
    assert!(legs[0].starts_with("deleteGlanceEntry:"));
    assert!(legs[1].starts_with("revokeObjectURL:"));
}

#[test]
fn guard_absent_zero_legs() {
    // P2: the ABSENT-entry guard corner — ZERO legs (the seam
    // NEVER called — the probe P2 absent witness).
    let order = RefCell::new(Vec::new());
    run_dg(&order, 99, false, Some(77));
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn no_url_one_leg() {
    // P2: the ??-chain-None corner (elementData AND
    // elementImageData absent/non-string — host maps None) —
    // 1 leg (the delete ONLY; the revoke SKIPPED).
    let order = RefCell::new(Vec::new());
    run_dg(&order, 99, true, None);
    assert_eq!(*order.borrow(), vec!["deleteGlanceEntry:99"]);
}

#[test]
fn glance_id_flows_into_delete() {
    // P2: the glance_id flows into the deleteGlanceEntry leg
    // (the map-delete key).
    let order = RefCell::new(Vec::new());
    run_dg(&order, 999, true, None);
    assert!(order
        .borrow()
        .contains(&"deleteGlanceEntry:999".to_string()));
}

#[test]
fn url_flows_into_revoke() {
    // P2: the resolved_url flows into the revokeObjectURL leg
    // (the B224 image_bitmap_to_object_url product — the
    // release contract).
    let order = RefCell::new(Vec::new());
    run_dg(&order, 1, true, Some(888));
    assert!(order.borrow().contains(&"revokeObjectURL:888".to_string()));
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY 1 delete + 1 revoke (present path);
    // 0 (absent); 1 delete (no-url).
    let full = RefCell::new(Vec::new());
    run_dg(&full, 1, true, Some(2));
    assert_eq!(full.borrow().len(), 2);
    let absent = RefCell::new(Vec::new());
    run_dg(&absent, 1, false, Some(2));
    assert_eq!(absent.borrow().len(), 0);
    let no_url = RefCell::new(Vec::new());
    run_dg(&no_url, 1, true, None);
    assert_eq!(no_url.borrow().len(), 1);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the present path ALWAYS 2 legs; the
    // absent corner ALWAYS 0 (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_dg(&order, i, true, Some(i + 1));
        assert_eq!(order.borrow().len(), 2, "iteration {i}");
        let absent = RefCell::new(Vec::new());
        run_dg(&absent, i, false, Some(i + 1));
        assert_eq!(absent.borrow().len(), 0, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    run_dg(&order, u64::MAX, true, Some(u64::MAX));
    let legs = order.borrow();
    assert_eq!(legs[0], format!("deleteGlanceEntry:{}", u64::MAX));
    assert_eq!(legs[1], format!("revokeObjectURL:{}", u64::MAX));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_dg(&zero, 0, true, Some(0));
    assert_eq!(zero.borrow().len(), 2);
}
