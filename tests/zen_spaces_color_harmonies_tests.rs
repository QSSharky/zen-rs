// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `colorHarmonies` —
// `src/zen/spaces/ZenGradientGenerator.mjs:360` (Q2403): the static
// harmony table — six `{ type, angles }` literals, fresh array per call
// (probe). Data verbatim; the `type` key maps to the `harmony_type`
// field (keyword-adjacent name adapted, data unchanged). Expected values
// pinned by local Node v24 host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::color_harmonies;

#[test]
fn unit_anchors() {
    let h = color_harmonies();
    assert_eq!(h.len(), 6);
    assert_eq!(h[0].harmony_type, "complementary");
    assert_eq!(h[0].angles, &[180][..]);
    assert_eq!(h[5].harmony_type, "floating");
    assert!(h[5].angles.is_empty());
}

#[test]
fn exact_data_verbatim() {
    // Every entry verbatim from the original literals (probe JSON pin).
    let h = color_harmonies();
    let expected: [(&str, &[i32]); 6] = [
        ("complementary", &[180]),
        ("singleAnalogous", &[310]),
        ("splitComplementary", &[150, 210]),
        ("analogous", &[50, 310]),
        ("triadic", &[120, 240]),
        ("floating", &[]),
    ];
    for (entry, (kind, angles)) in h.iter().zip(expected.iter()) {
        assert_eq!(entry.harmony_type, *kind);
        assert_eq!(entry.angles, *angles);
    }
}

#[test]
fn order_preserved() {
    // The original order: complementary, singleAnalogous,
    // splitComplementary, analogous, triadic, floating.
    let h = color_harmonies();
    let types: Vec<&str> = h.iter().map(|e| e.harmony_type).collect();
    assert_eq!(
        types,
        vec![
            "complementary",
            "singleAnalogous",
            "splitComplementary",
            "analogous",
            "triadic",
            "floating"
        ]
    );
}

#[test]
fn floating_empty_angles() {
    // "floating" carries an EMPTY angle list (probe) — the only entry
    // without offsets.
    let h = color_harmonies();
    let floating = h.iter().find(|e| e.harmony_type == "floating").unwrap();
    assert!(floating.angles.is_empty());
    for entry in h.iter().filter(|e| e.harmony_type != "floating") {
        assert!(!entry.angles.is_empty());
    }
}

#[test]
fn fresh_per_call() {
    // The original builds a FRESH array per call (probe); two calls give
    // equal data but independent vectors.
    let a = color_harmonies();
    let b = color_harmonies();
    assert_eq!(a, b);
    // Independent storage: popping from one leaves the other intact.
    let mut a2 = a.clone();
    a2.pop();
    assert_eq!(a2.len(), 5);
    assert_eq!(b.len(), 6);
}

#[test]
fn purity_determinism() {
    let a = color_harmonies();
    let b = color_harmonies();
    assert_eq!(a, b);
    for (x, y) in a.iter().zip(b.iter()) {
        assert_eq!(x.harmony_type, y.harmony_type);
        assert_eq!(x.angles, y.angles);
    }
}

#[test]
fn family_angles_semantics() {
    // Hue offsets are degrees in [0, 360); the classic relations hold:
    // complementary = 180, triadic = 120/240 (thirds), splitComplementary
    // = 150/210 (±30 around the complement), analogous pairs share 310
    // (probe pins the raw data these derive from).
    let h = color_harmonies();
    for entry in h.iter() {
        for angle in entry.angles {
            assert!((0..360).contains(angle));
        }
    }
    let comp = &h[0];
    assert_eq!(comp.angles, &[180][..]);
    let triadic = h.iter().find(|e| e.harmony_type == "triadic").unwrap();
    assert_eq!(triadic.angles, &[120, 240][..]);
}
