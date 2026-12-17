// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#rowPositions(strip)` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:480`
// (Q1738 — size 13): the «tab, .tab-group-label-container» query,
// the id-chain `row.id || row.closest("[id]")?.id` (the ||
// short-circuit), the truthiness guard, the rect and the set.
// Citation: ZenLibrarySpacesSection.mjs:480 — the queue row
// Q1738 (own line, exact, no range). Pins from probe
// b218_probe.js P1 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::row_positions;
use std::cell::RefCell;

/// The IN-TEST reference — the positions for the given rows.
fn ref_positions(
    rows: &[u64],
    own_ids: &[(u64, u64)],
    closest_ids: &[(u64, u64)],
    rects: &[(u64, (f64, f64))],
) -> Vec<(u64, f64, f64)> {
    let mut out = Vec::new();
    for row in rows {
        let id = own_ids
            .iter()
            .find(|(r, _)| r == row)
            .map(|(_, id)| *id)
            .or_else(|| {
                closest_ids
                    .iter()
                    .find(|(r, _)| r == row)
                    .map(|(_, id)| *id)
            });
        if let Some(id) = id {
            let (left, top) = rects
                .iter()
                .find(|(r, _)| r == row)
                .map(|(_, rc)| *rc)
                .unwrap();
            out.push((id, left, top));
        }
    }
    out
}

/// The harness — the row fixtures + the order log.
fn run_rp(
    order: &RefCell<Vec<String>>,
    rows: Vec<u64>,
    own_ids: Vec<(u64, u64)>,
    closest_ids: Vec<(u64, u64)>,
    rects: Vec<(u64, (f64, f64))>,
) -> Vec<(u64, f64, f64)> {
    let own_ids_map: Vec<(u64, u64)> = own_ids;
    let closest_ids_map: Vec<(u64, u64)> = closest_ids;
    let rects_map: Vec<(u64, (f64, f64))> = rects;
    row_positions(
        move |sel| {
            order.borrow_mut().push(format!("queryRows:{sel}"));
            rows.clone()
        },
        move |row| {
            order.borrow_mut().push(format!("rowId:{row}"));
            own_ids_map
                .iter()
                .find(|(r, _)| *r == row)
                .map(|(_, id)| *id)
        },
        move |row, sel| {
            order.borrow_mut().push(format!("closest:{row}:{sel}"));
            closest_ids_map
                .iter()
                .find(|(r, _)| *r == row)
                .map(|(_, id)| *id)
        },
        move |row| {
            order.borrow_mut().push(format!("rect:{row}"));
            rects_map
                .iter()
                .find(|(r, _)| *r == row)
                .map(|(_, rc)| *rc)
                .unwrap()
        },
    )
}

#[test]
fn unit_reference_positions() {
    // P1: the reference positions for the 4-row fixture match.
    let rows = vec![1u64, 2, 3, 4];
    let own = vec![(1, 10), (4, 40)];
    let closest = vec![(2, 20)];
    let rects = vec![
        (1, (100.0, 200.0)),
        (2, (300.0, 400.0)),
        (4, (500.0, 600.0)),
    ];
    let expected = ref_positions(&rows, &own, &closest, &rects);
    let order = RefCell::new(Vec::new());
    let got = run_rp(&order, rows, own, closest, rects);
    assert_eq!(got, expected);
    assert_eq!(expected.len(), 3);
}

#[test]
fn order_exact_sequence() {
    // P1: the EXACT leg sequence — queryRows FIRST; row 1: rowId +
    // rect + set (closest SKIPPED); row 2: rowId + closest + rect +
    // set; row 3: rowId + closest (then NOTHING); row 4: rowId +
    // rect + set.
    let order = RefCell::new(Vec::new());
    run_rp(
        &order,
        vec![1, 2, 3, 4],
        vec![(1, 10), (4, 40)],
        vec![(2, 20)],
        vec![
            (1, (100.0, 200.0)),
            (2, (300.0, 400.0)),
            (4, (500.0, 600.0)),
        ],
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "queryRows:tab, .tab-group-label-container",
            "rowId:1",
            "rect:1",
            "rowId:2",
            "closest:2:[id]",
            "rect:2",
            "rowId:3",
            "closest:3:[id]",
            "rowId:4",
            "rect:4",
        ]
    );
}

#[test]
fn verbatim_selectors() {
    // P1: BOTH selectors are VERBATIM — «tab, .tab-group-label-container»
    // (the query) + «[id]» (the closest).
    let order = RefCell::new(Vec::new());
    run_rp(&order, vec![1], vec![], vec![(1, 5)], vec![(1, (1.0, 2.0))]);
    let legs = order.borrow();
    assert!(legs.contains(&"queryRows:tab, .tab-group-label-container".to_string()));
    assert!(legs.contains(&"closest:1:[id]".to_string()));
}

#[test]
fn or_short_circuit_closest_never_called() {
    // P1: the OWN id present → the closest seam is NEVER called
    // (the || short-circuit — the probe-P1 row-1 witness).
    let order = RefCell::new(Vec::new());
    run_rp(
        &order,
        vec![7],
        vec![(7, 70)],
        vec![(7, 700)],
        vec![(7, (1.0, 1.0))],
    );
    let legs = order.borrow();
    assert!(!legs.iter().any(|l| l.starts_with("closest:")));
    assert!(legs.contains(&"rowId:7".to_string()));
}

#[test]
fn no_id_rows_skipped() {
    // P1: BOTH id sources absent → the row is SKIPPED (no rect, no
    // position — the truthiness guard).
    let order = RefCell::new(Vec::new());
    let got = run_rp(&order, vec![3], vec![], vec![], vec![(3, (9.0, 9.0))]);
    assert!(got.is_empty());
    let legs = order.borrow();
    assert!(!legs.iter().any(|l| l.starts_with("rect:")));
    // The closest seam STILL ran (the own id absent).
    assert!(legs.contains(&"closest:3:[id]".to_string()));
}

#[test]
fn positions_payload_flow() {
    // P1: the positions carry (id, left, top) from the rect — the
    // set payload order (left BEFORE top).
    let order = RefCell::new(Vec::new());
    let got = run_rp(
        &order,
        vec![1],
        vec![(1, 42)],
        vec![],
        vec![(1, (7.5, -3.25))],
    );
    assert_eq!(got, vec![(42, 7.5, -3.25)]);
}

#[test]
fn empty_rows_query_only() {
    // P1: the empty rows → the query leg ONLY (1 leg).
    let order = RefCell::new(Vec::new());
    let got = run_rp(&order, vec![], vec![], vec![], vec![]);
    assert!(got.is_empty());
    assert_eq!(
        *order.borrow(),
        vec!["queryRows:tab, .tab-group-label-container"]
    );
}

#[test]
fn purity_x1000() {
    // 1000 iterations — 2 rows with own ids → ALWAYS 5 legs
    // (queryRows + 2×(rowId + rect) — the closest seam is skipped
    // by the || short-circuit); the positions stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let got = run_rp(
            &order,
            vec![i, i + 1],
            vec![(i, i), (i + 1, i + 1)],
            vec![],
            vec![
                (i, (i as f64, i as f64)),
                (i + 1, ((i + 1) as f64, (i + 1) as f64)),
            ],
        );
        assert_eq!(order.borrow().len(), 5, "iteration {i}");
        assert_eq!(got.len(), 2, "iteration {i}");
        assert_eq!(got[0].0, i, "iteration {i}");
        assert_eq!(got[1].0, i + 1, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX row/id handles + f64 extremes in the rects.
    let order = RefCell::new(Vec::new());
    let got = run_rp(
        &order,
        vec![u64::MAX],
        vec![(u64::MAX, u64::MAX)],
        vec![],
        vec![(u64::MAX, (f64::INFINITY, f64::NEG_INFINITY))],
    );
    assert_eq!(got, vec![(u64::MAX, f64::INFINITY, f64::NEG_INFINITY)]);
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    let got0 = run_rp(&zero, vec![0], vec![(0, 0)], vec![], vec![(0, (0.0, 0.0))]);
    assert_eq!(got0, vec![(0, 0.0, 0.0)]);
}
