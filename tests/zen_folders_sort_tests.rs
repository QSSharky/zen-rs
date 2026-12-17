// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the `storeDataForSessionStore`
// DOM-order sort comparator — `src/zen/folders/ZenFolders.mjs:1265`
// (Q1164 — size 10): `allData.sort((a, b) => { const position
// = a.compareDocumentPosition(b); if (position &
// Node.DOCUMENT_POSITION_FOLLOWING) { return -1; } if
// (position & Node.DOCUMENT_POSITION_PRECEDING) { return 1; }
// return 0; })` — the bit tests in JS ORDER (FOLLOWING
// FIRST — the 6-mask precedence), the STABLE sort (the V8
// contract). The cluster siblings (map, for_each, filter) are
// NAME-ONLY per the B138 lesson. Pins from probe b145_probe.js
// P4a–P4f (Node v24 host-language reimplementation; NOT
// original-code runs). Citation: ZenFolders.mjs:1265 — the
// queue row Q1164 (exact line, no ranges).
use rewritten_rust::zen::folders::callbacks_ops::{
    sort, DOCUMENT_POSITION_FOLLOWING, DOCUMENT_POSITION_PRECEDING,
};

/// Sort with a mask TABLE — the comparator looks the pair up
/// (absent pair → 0, the JS fallthrough).
fn sort_with(items: &mut [u64], masks: &[(u64, u64, u32)]) {
    sort(items, |a, b| {
        masks
            .iter()
            .find(|(x, y, _)| *x == a && *y == b)
            .map(|(_, _, m)| *m)
            .unwrap_or(0)
    });
}

#[test]
fn unit_constants_verbatim() {
    // The DOM contract constants — VERBATIM values (MDN:
    // FOLLOWING = 4; the CONTAINS+PRECEDING combination = 0x0A
    // proves PRECEDING = 2; probe P4).
    assert_eq!(DOCUMENT_POSITION_FOLLOWING, 0x04_u32);
    assert_eq!(DOCUMENT_POSITION_PRECEDING, 0x02_u32);
}

// NOTE on comparator call order: Rust's `sort_by` calls the
// comparator in INSERTION order (a 2-element [a, b] compares
// (b, a) — the later element first; verified empirically),
// NOT the JS «a-before-b» order. The port is sound under
// ANTISYMMETRY: the DOM mask satisfies f(a,b)=LESS ⟺
// f(b,a)=GREATER (FOLLOWING(a,b) ⟺ PRECEDING(b,a) for
// connected nodes) — so the final order is call-order
// independent. The tables below are ANTISYMMETRIC pairs for
// that reason (one direction alone would pin Rust's internal
// call order — an implementation detail, NOT the JS contract).

#[test]
fn unit_following_bit_yields_less() {
    // P4a: the FOLLOWING bit (4) → LESS — the antisymmetric
    // table «1 before 2» (f(1,2)=FOLLOWING→Less; f(2,1)=
    // PRECEDING→Greater): BOTH inputs converge to [1, 2].
    let table = [(1_u64, 2_u64, 4_u32), (2, 1, 2)];
    let mut items = vec![2_u64, 1];
    sort_with(&mut items, &table);
    assert_eq!(items, vec![1, 2]);
    let mut items2 = vec![1_u64, 2];
    sort_with(&mut items2, &table);
    assert_eq!(items2, vec![1, 2]);
}

#[test]
fn unit_preceding_bit_yields_greater() {
    // P4b: the PRECEDING bit (2) → GREATER — the mirrored
    // antisymmetric table «2 before 1»: BOTH inputs converge
    // to [2, 1].
    let table = [(2_u64, 1_u64, 4_u32), (1, 2, 2)];
    let mut items = vec![1_u64, 2];
    sort_with(&mut items, &table);
    assert_eq!(items, vec![2, 1]);
    let mut items2 = vec![2_u64, 1];
    sort_with(&mut items2, &table);
    assert_eq!(items2, vec![2, 1]);
}

#[test]
fn unit_zero_mask_equal_stability() {
    // P4c+P4f: mask 0 → EQUAL — the STABLE sort preserves the
    // input order (the V8 Array.sort contract).
    let mut items = vec![3_u64, 1, 2];
    sort_with(&mut items, &[]);
    assert_eq!(items, vec![3, 1, 2]);
}

#[test]
fn unit_both_bits_following_precedence() {
    // P4d: mask 6 (BOTH bits) — FOLLOWING is checked FIRST →
    // LESS (the JS order is the precedence). Table: the 6-mask
    // ONLY on the (1, 2) direction — Rust's 2-element call IS
    // (1, 2) for input [2, 1] (insertion order — verified), so
    // the table is hit; «1 before 2» (Less) must swap [2, 1]
    // to [1, 2]. A PRECEDING-first port would yield Greater →
    // no swap — the test would fail.
    let mut items = vec![2_u64, 1];
    sort_with(&mut items, &[(1_u64, 2_u64, 6_u32)]);
    assert_eq!(items, vec![1, 2]);
    // P4e: mask 8 (no cluster bit) → EQUAL → stays (any order).
    let mut items2 = vec![2_u64, 1];
    sort_with(&mut items2, &[(2_u64, 1_u64, 8_u32)]);
    assert_eq!(items2, vec![2, 1]);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The document-order model: a fixed DOM order → the mask
    // table (a before b → FOLLOWING; a after b → PRECEDING);
    // the port's sort must reproduce the document order for
    // EVERY input permutation. The reference sorts by the
    // order KEY (a different algorithm — the results must
    // coincide).
    let order = vec![30_u64, 10, 20]; // document order
    let pos = |x: u64| order.iter().position(|&v| v == x).unwrap_or(99);
    let mut masks: Vec<(u64, u64, u32)> = vec![];
    for &a in &order {
        for &b in &order {
            if a == b {
                continue;
            }
            let m = if pos(a) < pos(b) { 4 } else { 2 };
            masks.push((a, b, m));
        }
    }
    let permutations: Vec<Vec<u64>> = vec![
        vec![30, 10, 20],
        vec![10, 20, 30],
        vec![20, 30, 10],
        vec![30, 20, 10],
    ];
    for perm in permutations {
        let mut items = perm.clone();
        sort_with(&mut items, &masks);
        assert_eq!(items, order, "perm={perm:?}");
        // The reference (key sort) agrees.
        let mut want = perm.clone();
        want.sort_by_key(|x| pos(*x));
        assert_eq!(items, want);
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 sorts — the identical result each time.
    let base = vec![30_u64, 10, 20];
    let want = {
        let mut items = base.clone();
        sort_with(&mut items, &[]);
        items
    };
    for i in 0..1000 {
        let mut items = base.clone();
        sort_with(&mut items, &[]);
        assert_eq!(items, want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX items with a zero-mask
    // comparator pass through VERBATIM (stable order, no
    // arithmetic on the handles inside the port).
    let mut items = vec![u64::MAX, u64::MAX - 1, u64::MAX];
    sort_with(&mut items, &[]);
    assert_eq!(items, vec![u64::MAX, u64::MAX - 1, u64::MAX]);
}
