// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `isEssentialsPromo(element)` —
// `src/zen/drag-and-drop/ZenDragAndDrop.js:13` (Q1024 — size 13;
// the arrow body spans :13-14): the module-block const arrow —
// `element?.tagName.toUpperCase() == "ZEN-ESSENTIALS-PROMO"`.
// Citation: ZenDragAndDrop.js:13 — the queue row Q1024 (exact
// line, no range). Pins from probe b164_probe.js C4–C10, P20,
// P22 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::drag_and_drop::{is_essentials_promo, is_tab_group_label};

/// The element handle every present-element scenario uses.
const EL: u64 = 41;

/// The tag seam: returns the captured tag (owned — the call sites
/// may pass any lifetime), recording each call.
fn tag_seam(tag: impl Into<String>, log: &Rc<RefCell<usize>>) -> impl FnOnce(u64) -> String {
    let log = log.clone();
    let tag = tag.into();
    move |_el: u64| {
        *log.borrow_mut() += 1;
        tag
    }
}

/// Independent reference model: the probe as an explicit
/// control-flow encoding — the absence short-circuit FIRST, the
/// case normalization then, the strict comparison last. Distinct
/// code path from the unit (the `is_moving_tab` test template
/// precedent).
fn reference_promo(tag_present: bool, tag: &str) -> bool {
    if !tag_present {
        // undefined == "ZEN-ESSENTIALS-PROMO" → false (the
        // optional-chaining short-circuit — the seam never runs).
        return false;
    }
    if tag.to_uppercase() == "ZEN-ESSENTIALS-PROMO" {
        true
    } else {
        false
    }
}

#[test]
fn unit_exact_uppercase_match() {
    // The tag EQUALS the literal verbatim → TRUE (the identity
    // corner of the case normalization; probe C4).
    assert!(is_essentials_promo(
        Some(EL),
        tag_seam("ZEN-ESSENTIALS-PROMO", &counter())
    ));
}

#[test]
fn unit_lowercase_input_is_uppercased() {
    // `zen-essentials-promo` → the `.toUpperCase()` hop makes it
    // MATCH — case-INsensitive comparison (probe C5).
    let log: Rc<RefCell<usize>> = Rc::new(RefCell::new(0));
    assert!(is_essentials_promo(
        Some(EL),
        tag_seam("zen-essentials-promo", &log)
    ));
    assert_eq!(*log.borrow(), 1);
}

#[test]
fn unit_mixed_case_matches() {
    // `Zen-Essentials-Promo` — every casing normalizes to the
    // literal (probe C6).
    assert!(is_essentials_promo(
        Some(EL),
        tag_seam("Zen-Essentials-Promo", &counter())
    ));
}

#[test]
fn unit_near_miss_tags_are_false() {
    // Truncation, concatenation, underscore variant, EMPTY tag,
    // whitespace padding, first-letter swap — every near miss is
    // FALSE (probe C7 + P22 neighbors).
    let near: [&str; 6] = [
        "ZEN-ESSENTIALS-PROM",
        "ZEN-ESSENTIALSPROMO",
        "ZEN-ESSENTIALS_PROMO",
        "",
        "ZEN-ESSENTIALS-PROMO ",
        "XEN-ESSENTIALS-PROMO",
    ];
    for tag in near {
        assert!(
            !is_essentials_promo(Some(EL), tag_seam(tag, &counter())),
            "tag={tag:?}"
        );
    }
}

#[test]
fn unit_absent_element_short_circuits_seam_never_called() {
    // The ABSENT element (None — the `?.` hop): FALSE and the tag
    // seam is NEVER called — the short-circuit precedes the
    // comparison even though the tag WOULD have matched
    // (probe C8 — the strongest absence pin).
    let log: Rc<RefCell<usize>> = Rc::new(RefCell::new(0));
    assert!(!is_essentials_promo(
        None,
        tag_seam("ZEN-ESSENTIALS-PROMO", &log)
    ));
    assert_eq!(*log.borrow(), 0);
}

#[test]
fn unit_seam_called_exactly_once_for_present() {
    // A present element reads the tag EXACTLY ONCE — no double
    // `tagName` hop, no retry.
    let log: Rc<RefCell<usize>> = Rc::new(RefCell::new(0));
    assert!(is_essentials_promo(
        Some(EL),
        tag_seam("ZEN-ESSENTIALS-PROMO", &log)
    ));
    assert_eq!(*log.borrow(), 1);
    assert!(!is_essentials_promo(Some(EL), tag_seam("DIV", &log)));
    assert_eq!(*log.borrow(), 2);
}

#[test]
fn unit_literal_pin_the_true_set_is_exactly_the_case_variants() {
    // The literal pin (the `movingtab` mirror-pair precedent,
    // probe P22): the tags answering TRUE are exactly the case
    // variants of `"ZEN-ESSENTIALS-PROMO"`; every structural
    // neighbor answers false — the port compares against THE
    // pinned literal, nothing adjacent.
    let true_set: [&str; 3] = [
        "ZEN-ESSENTIALS-PROMO",
        "zen-essentials-promo",
        "ZeN-eSsEnTiAlS-pRoMo",
    ];
    for tag in true_set {
        assert!(
            is_essentials_promo(Some(EL), tag_seam(tag, &counter())),
            "tag={tag:?}"
        );
    }
    let literal = "ZEN-ESSENTIALS-PROMO";
    let neighbors: [String; 6] = [
        literal[..literal.len() - 1].to_string(),
        literal[1..].to_string(),
        literal.replace('-', "_"),
        literal.replace('-', ""),
        format!(" {literal}"),
        format!("{literal}x"),
    ];
    for tag in neighbors {
        assert!(
            !is_essentials_promo(Some(EL), tag_seam(tag.clone(), &counter())),
            "tag={tag:?}"
        );
    }
}

#[test]
fn unit_cyrillic_homoglyph_does_not_match() {
    // The homoglyph pin (probe C10): a Cyrillic `е` (U+0435)
    // inside the word does NOT match the Latin literal — the
    // case mapping keeps the script, the comparison is
    // codepoint-exact (the escape keeps THIS file ASCII).
    let cyrillic = "ZEN-ESSENTI\u{0435}ALS-PROMO";
    assert!(!is_essentials_promo(
        Some(EL),
        tag_seam(cyrillic, &counter())
    ));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over the tag domain × the presence domain: the unit
    // equals the reference encoding in every cell (12 cells).
    let tags: [&str; 6] = [
        "ZEN-ESSENTIALS-PROMO",
        "zen-essentials-promo",
        "Zen-Essentials-Promo",
        "DIV",
        "ZEN-ESSENTIALS_PROMO",
        "",
    ];
    for &present in &[true, false] {
        for tag in tags {
            assert_eq!(
                is_essentials_promo(
                    if present { Some(EL) } else { None },
                    tag_seam(tag, &counter())
                ),
                reference_promo(present, tag),
                "present={present} tag={tag:?}"
            );
        }
    }
}

#[test]
fn purity_repeated_calls_are_stable() {
    // Purity ×1000: two scenarios (matching / non-matching)
    // INTERLEAVED — results never deviate; the port holds no
    // state (probe P20).
    let mut first_match: Option<bool> = None;
    let mut first_miss: Option<bool> = None;
    for i in 0..1000 {
        let m = is_essentials_promo(Some(EL), tag_seam("zen-essentials-promo", &counter()));
        let x = is_essentials_promo(Some(EL), tag_seam("DIV", &counter()));
        if i == 0 {
            first_match = Some(m);
            first_miss = Some(x);
        } else {
            assert_eq!(Some(m), first_match);
            assert_eq!(Some(x), first_miss);
        }
    }
    assert_eq!(first_match, Some(true));
    assert_eq!(first_miss, Some(false));
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`,
    // `javascript:`, `; rm -rf /` as tag values — the port is a
    // pure comparison: payloads neither match nor trigger any
    // evaluation surface (the `is_moving_tab` precedent).
    let payloads: [&str; 3] = ["<script>alert(1)</script>", "javascript:", "; rm -rf /"];
    for tag in payloads {
        assert!(
            !is_essentials_promo(Some(EL), tag_seam(tag, &counter())),
            "tag={tag:?}"
        );
    }
}

#[test]
fn family_pin_independence_from_sibling_probe() {
    // The sibling const-block probe `isTabGroupLabel`
    // (`ZenDragAndDrop.js:12` — imported BY NAME ONLY; the queue
    // row Q1023 citation lives in its own test binary): the two
    // probes share NO state — an adversarial interleaving never
    // cross-wires a tag answer into the delegation probe or back
    // (probe P21).
    let seq: Vec<bool> = (0..10)
        .flat_map(|i| {
            [
                is_essentials_promo(Some(i), tag_seam("ZEN-ESSENTIALS-PROMO", &counter())),
                is_tab_group_label(i, |_el| false),
            ]
        })
        .collect();
    let expected: Vec<bool> = (0..20).map(|i| i % 2 == 0).collect();
    assert_eq!(seq, expected);
}

/// A throwaway call-counter log (the call-count pins use their own
/// explicit log; the rest only need a sink).
fn counter() -> Rc<RefCell<usize>> {
    Rc::new(RefCell::new(0))
}
