// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#initExtensionsPanel()` —
// `src/zen/urlbar/ZenSiteDataPanel.sys.mjs:214` (Q3054 — the
// extensions-panel half of the panel-init pair; the name is UNIQUE
// on the original side — the name-match confirms the row). The
// sibling `#initUnifiedPanel` (Q3055, :226) is covered by
// zen_urlbar_site_data_panel_init_unified_panel_tests.rs.
// Citations: ZenSiteDataPanel.sys.mjs:214 — the queue row Q3054
// (own line, exact, no range). Pins from probe b211_probe.js P2
// (Node host-language reimplementation; NOT original-code runs).
// Complexity 11 ≤ 20 — the floor-7 test set (the GOAL §3 rule) +
// the truth-table witness E7.
use rewritten_rust::zen::urlbar::{init_extensions_panel, ExtensionsPanelInitUpdate};

fn update(p: bool, v: bool, m: bool) -> ExtensionsPanelInitUpdate {
    init_extensions_panel(p, v, m)
}

fn flags(out: &ExtensionsPanelInitUpdate) -> (bool, bool, bool) {
    (out.id_set, out.main_view_id_set, out.panel_returned)
}

// P2.1: все три присутствуют -> оба эффекта + возврат (:218/:221/:223).
#[test]
fn e1_all_present_full_effects() {
    assert_eq!(flags(&update(true, true, true)), (true, true, true));
}

// P2.2: панель отсутствует -> chaining short-circuit, краш на :218 —
// НИ одного эффекта, возврата нет.
#[test]
fn e2_panel_absent_nothing_fires() {
    assert_eq!(flags(&update(false, true, true)), (false, false, false));
}

// P2.3: view отсутствует (панель есть) -> null.setAttribute краш на
// :218 — ни эффекта, ни возврата.
#[test]
fn e3_view_absent_nothing_fires() {
    assert_eq!(flags(&update(true, false, true)), (false, false, false));
}

// P2.4: multiview отсутствует (панель+view есть) -> id сработал,
// краш на :221, возврата нет.
#[test]
fn e4_multiview_absent_id_only() {
    assert_eq!(flags(&update(true, true, false)), (true, false, false));
}

// P2.5: reachability-цепь — main IMPLIES id; returned IMPLIES main
// (краш блокирует последующие шаги — во ВСЕХ 8 комбинациях).
#[test]
fn e5_reachability_chain_invariant() {
    for p in [true, false] {
        for v in [true, false] {
            for m in [true, false] {
                let (id, main, ret) = flags(&update(p, v, m));
                assert!(!main || id, "main without id at ({p},{v},{m})");
                assert!(!ret || main, "return without main at ({p},{v},{m})");
            }
        }
    }
}

// The port is PURE (no hidden state): the same input twice ->
// identical outcomes.
#[test]
fn e6_same_input_twice_identical_outcome() {
    assert_eq!(update(true, true, true), update(true, true, true));
}

// P2.7: полная таблица истинности (8 комбинаций) — краш-домен
// смоделирован как reachability (probe E7).
#[test]
fn e7_full_truth_table() {
    let cases: [((bool, bool, bool), (bool, bool, bool)); 8] = [
        ((true, true, true), (true, true, true)),
        ((true, true, false), (true, false, false)),
        ((true, false, true), (false, false, false)),
        ((true, false, false), (false, false, false)),
        ((false, true, true), (false, false, false)),
        ((false, true, false), (false, false, false)),
        ((false, false, true), (false, false, false)),
        ((false, false, false), (false, false, false)),
    ];
    for ((p, v, m), want) in cases {
        assert_eq!(flags(&update(p, v, m)), want, "table at ({p},{v},{m})");
    }
}
