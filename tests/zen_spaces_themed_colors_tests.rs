// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `themedColors` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1463` (Q2444):
// `return [...colors]` — a SHALLOW copy: fresh array, elements SHARED with
// the input, input unchanged (probe). Elements are polymorphic at the
// observed call site (`getGradient` :1777 reads `.algorithm`/`.lightness`,
// `#getSingleRGBColor` treats them as RGB arrays) — the port is generic
// over the element type and mirrors reference sharing with borrows.
// Expected values pinned by local Node v24 host-language probes; NOT
// original-code runs.
use rewritten_rust::zen::spaces::themed_colors;

#[test]
fn unit_anchors() {
    let src = [1, 2, 3];
    assert_eq!(themed_colors(&src), vec![&1, &2, &3]);
    assert_eq!(themed_colors(&[42][..]).len(), 1);
}

#[test]
fn shallow_element_sharing() {
    // Probe: `out[i] === src[i]` — elements are the SAME objects. Rust
    // mirror: the returned items BORROW the input storage (ptr equality).
    let src = [String::from("a"), String::from("b")];
    let out = themed_colors(&src);
    assert_eq!(out.len(), 2);
    assert!(std::ptr::eq(out[0], &src[0]));
    assert!(std::ptr::eq(out[1], &src[1]));
}

#[test]
fn input_unchanged() {
    // Probe: the input array is untouched by the spread copy.
    let src = vec![10, 20, 30];
    let before = src.clone();
    let out = themed_colors(&src);
    assert_eq!(src, before);
    assert_eq!(out.len(), 3);
}

#[test]
fn empty_input() {
    // Probe: `themedColors([])` → `[]`.
    let empty: [i32; 0] = [];
    assert!(themed_colors(&empty).is_empty());
    assert!(themed_colors(&Vec::<u8>::new()).is_empty());
}

#[test]
fn generic_element_types() {
    // The copy is type-agnostic (polymorphic call site): strings and
    // owned values copy the same way.
    let strs = themed_colors(&["oklch", "hsl"]);
    assert_eq!(strs, vec![&"oklch", &"hsl"]);
    let owned_src = [vec![1.0, 0.0], vec![0.0, 1.0]];
    let owned = themed_colors(&owned_src);
    assert_eq!(owned.len(), 2);
    assert_eq!(owned[0], &vec![1.0, 0.0]);
}

#[test]
fn purity_determinism() {
    let src = [7, 8, 9];
    let a = themed_colors(&src);
    let b = themed_colors(&src);
    assert_eq!(a, b);
    // Fresh array per call (probe: `out !== src`): two calls allocate
    // distinct arrays (equal data, distinct storage).
    assert!(a.as_ptr() != b.as_ptr());
}

#[test]
fn family_length_preservation() {
    // The consumer (`getGradient` :1777–:1781) branches on the length —
    // the copy must preserve it exactly for every input size.
    for n in 0..8usize {
        let src: Vec<i32> = (0..n as i32).collect();
        assert_eq!(themed_colors(&src).len(), n);
    }
}
