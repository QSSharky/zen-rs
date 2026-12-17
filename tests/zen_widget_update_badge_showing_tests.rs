// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#updateBadgeShowing()` — the
// leading-`#` private convention DROPPED (B171) —
// `src/zen/library/ZenLibraryWidget.sys.mjs:475` (Q1486 — size 6):
// `this.#footButtons.toggleAttribute("zen-library-badge",
// this.#isPending(this.#badgeDownload) || this.#recentNewDownload);`
// — the VERBATIM attribute name lives in the port + the || chain.
// Citation: ZenLibraryWidget.sys.mjs:475 — the queue row Q1486 (own
// line, exact, no range). Pins from probe b206_probe.js P5 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::update_badge_showing;
use std::cell::RefCell;

/// The IN-TEST reference — an independent ||-chain model.
fn ref_badge(is_pending: bool, recent_new_download: bool) -> bool {
    // JS: isPending || recentNewDownload — the visibility chain.
    is_pending || recent_new_download
}

#[test]
fn unit_attr_literal_verbatim() {
    // P5: the VERBATIM attribute name "zen-library-badge" reaches
    // the toggleAttribute seam (hyphenated, distinct from the
    // toolbar id literal).
    let name = RefCell::new(String::new());
    update_badge_showing(|n, _| *name.borrow_mut() = n.to_string(), false, false);
    assert_eq!(*name.borrow(), "zen-library-badge");
}

#[test]
fn unit_or_chain_pending_only() {
    // P5: isPending true + recent false — the chain yields true
    // (short-circuit: the first leg alone suffices).
    let value = RefCell::new(false);
    update_badge_showing(|_, v| *value.borrow_mut() = v, true, false);
    assert!(*value.borrow());
}

#[test]
fn unit_or_chain_recent_only() {
    // P5: isPending false + recent true — the chain yields true.
    let value = RefCell::new(false);
    update_badge_showing(|_, v| *value.borrow_mut() = v, false, true);
    assert!(*value.borrow());
}

#[test]
fn unit_or_chain_both_false_silent() {
    // P5 witness: BOTH bools false — the chain yields false (the
    // attribute gets cleared).
    let value = RefCell::new(true);
    update_badge_showing(|_, v| *value.borrow_mut() = v, false, false);
    assert!(!*value.borrow());
}

#[test]
fn unit_or_chain_both_true() {
    // The fourth corner of the domain: both true — the chain
    // yields true (no XOR quirk — plain ||).
    let value = RefCell::new(false);
    update_badge_showing(|_, v| *value.borrow_mut() = v, true, true);
    assert!(*value.borrow());
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one toggleAttribute out (no duplication).
    let calls = std::cell::Cell::new(0);
    update_badge_showing(|_, _| calls.set(calls.get() + 1), false, false);
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_repeated_calls_stable() {
    // The port carries no state — repeated calls deliver the same
    // attribute name every time.
    for _ in 0..3 {
        let name = RefCell::new(String::new());
        update_badge_showing(|n, _| *name.borrow_mut() = n.to_string(), true, false);
        assert_eq!(*name.borrow(), "zen-library-badge");
    }
}

#[test]
fn unit_security_exhaustive_bool_domain_no_panic() {
    // Security pin: the bool domain is exhaustive (4 corners) —
    // every combination passes cleanly; the port has no other
    // input surface.
    for pending in [true, false] {
        for recent in [true, false] {
            update_badge_showing(
                |_, v| {
                    assert_eq!(v, ref_badge(pending, recent));
                },
                pending,
                recent,
            );
        }
    }
}

#[test]
fn family_pair_hyphenated_literal_shape() {
    // Family pin: the hyphenated-literal family WITHIN this batch —
    // the downloads_list_wrapper port carries the toolbar id
    // "TabsToolbar-customization-target"; this port carries the
    // badge attribute "zen-library-badge" (witness: the two
    // literals coexist and differ — distinct DOM surfaces, shared
    // literal-in-port shape).
    let attr = RefCell::new(String::new());
    update_badge_showing(|n, _| *attr.borrow_mut() = n.to_string(), false, false);
    let id = RefCell::new(String::new());
    rewritten_rust::zen::library::downloads_list_wrapper(|n| {
        *id.borrow_mut() = n.to_string();
        None
    });
    assert_eq!(*attr.borrow(), "zen-library-badge");
    assert_eq!(*id.borrow(), "TabsToolbar-customization-target");
    assert_ne!(*attr.borrow(), *id.borrow());
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every bool pair matches the independent
    // reference — stable answers, no drift (both legs of the ||
    // chain observable: the pending leg alone AND the recent leg
    // alone).
    for i in 0..1000 {
        let pending = i % 2 == 0;
        let recent = i % 5 == 0;
        let value = RefCell::new(!pending);
        update_badge_showing(|_, v| *value.borrow_mut() = v, pending, recent);
        assert_eq!(*value.borrow(), ref_badge(pending, recent), "case {i}");
    }
}
