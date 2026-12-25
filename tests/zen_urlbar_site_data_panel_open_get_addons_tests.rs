// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#openGetAddons()` —
// `src/zen/urlbar/ZenSiteDataPanel.sys.mjs:707` (Q3073 — the
// two-leg sequencer half of the B215 orchestration pair; the name is
// UNIQUE on the original side — the name-match confirms the row).
// The sibling `#preparePanel` (Q3056, :232) is covered by
// zen_urlbar_site_data_panel_prepare_panel_tests.rs.
// Citations: ZenSiteDataPanel.sys.mjs:707 — the queue row Q3073
// (own line, exact, no range). Pins from probe b215_probe.js P1
// (Node host-language reimplementation; NOT original-code runs).
// Complexity 7 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::urlbar::open_get_addons;

// G1: format-нога вызвана С pref «extensions.getAddons.link.url» VERBATIM (:710).
#[test]
fn g1_pref_verbatim() {
    let seen = std::cell::RefCell::new(Vec::<String>::new());
    open_get_addons(
        |p| {
            seen.borrow_mut().push(p.to_string());
            "url".to_string()
        },
        |_, _| {},
    );
    assert_eq!(*seen.borrow(), ["extensions.getAddons.link.url"]);
}

// G2: open-нога получает форматированный URL (сквозной поток, :712).
#[test]
fn g2_url_passthrough() {
    let opened = std::cell::RefCell::new(Vec::<String>::new());
    open_get_addons(
        |_p| "formatted-url".to_string(),
        |u, _| opened.borrow_mut().push(u),
    );
    assert_eq!(*opened.borrow(), ["formatted-url"]);
}

// G3: open-нога получает true — VERBATIM булев аргумент (:712).
#[test]
fn g3_true_verbatim() {
    let flags = std::cell::RefCell::new(Vec::<bool>::new());
    open_get_addons(|_p| "u".to_string(), |_, f| flags.borrow_mut().push(f));
    assert_eq!(*flags.borrow(), [true]);
}

// G4: порядок — format ПЕРЕД open (:709 до :712).
#[test]
fn g4_format_before_open() {
    let order = std::cell::RefCell::new(Vec::<&str>::new());
    open_get_addons(
        |_p| {
            order.borrow_mut().push("format");
            "u".to_string()
        },
        |_, _| order.borrow_mut().push("open"),
    );
    assert_eq!(*order.borrow(), ["format", "open"]);
}

// G5: ровно ОДИН вызов каждой ноги.
#[test]
fn g5_one_call_each() {
    let counts = std::cell::Cell::new((0u32, 0u32));
    open_get_addons(
        |_p| {
            counts.set((counts.get().0 + 1, counts.get().1));
            "u".to_string()
        },
        |_, _| counts.set((counts.get().0, counts.get().1 + 1)),
    );
    assert_eq!(counts.get(), (1, 1));
}

// G6: PURE — два вызова -> идентичные вызовы.
#[test]
fn g6_pure_two_calls() {
    let r1 = std::cell::RefCell::new(Vec::<String>::new());
    let r2 = std::cell::RefCell::new(Vec::<String>::new());
    open_get_addons(
        |p| {
            r1.borrow_mut().push(p.to_string());
            "u".to_string()
        },
        |u, _| r1.borrow_mut().push(u),
    );
    open_get_addons(
        |p| {
            r2.borrow_mut().push(p.to_string());
            "u".to_string()
        },
        |u, _| r2.borrow_mut().push(u),
    );
    assert_eq!(*r1.borrow(), *r2.borrow());
}

// G7: возврат format-ноги течёт в open-ногу (произвольная строка).
#[test]
fn g7_return_flows_through() {
    let got = std::cell::RefCell::new(Vec::<String>::new());
    open_get_addons(
        |_p| "custom-amo-url".to_string(),
        |u, _| got.borrow_mut().push(u),
    );
    assert_eq!(*got.borrow(), ["custom-amo-url"]);
}
