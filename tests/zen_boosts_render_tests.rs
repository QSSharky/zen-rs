// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `render()` —
// `src/zen/boosts/ZenZapBar.mjs:91` (Q0617 — size 34): the lit-html
// template method — the FIRST interpolated-template port of the
// mission (the B134/Q2523 precedent covers the PURE static
// template). The computed values (title ?? fallback, label ternary,
// helper l10n ternary) ride the carrier; the four handler closures
// CONSTRUCTED at template-evaluation time ride the construction
// seams. Pins from probe b305_probe.js U1a-U7 (15/15; Node v24
// host-language reimplementation with deterministic mocks).
// Attribution: the canonical name render is NON-UNIQUE on the
// original side (x6 renders); this test carries the R4 citation
// edge (file:line above + the canonical import segment below).
// NOTE: the unhover/unzap legs carry ONLY what the JS closures
// capture (:104 `() =>` — nothing; :105 — selector only); the
// probe's log wrapper knew the index from its own forEach context —
// the SEAM contract does not.

use std::cell::RefCell;

use rewritten_rust::zen::boosts::render;
use rewritten_rust::zen::boosts::ZapBarRender;
use rewritten_rust::zen::boosts::ZapBarState;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The MOCKED run — the construction seams log in attribute order
/// (:103 hover / :104 unhover / :105 unzap / :121 disable).
fn run_mocked(
    log: &RefCell<Vec<String>>,
    selectors: &[&str],
    tooltips: &[String],
    hovered_index: i64,
) -> ZapBarRender {
    let state = ZapBarState { hovered_index };
    render(
        &state,
        selectors,
        tooltips,
        |index, selector| {
            log.borrow_mut().push(format!("hover:{index}:{selector}"));
        },
        || log.borrow_mut().push("unhover".to_string()),
        |selector| log.borrow_mut().push(format!("unzap:{selector}")),
        || log.borrow_mut().push("disable".to_string()),
    )
}

// T1 (U1a) — label-тернар: hovered=1 из 3 → ["1", "×", "3"].
#[test]
fn unit_label_ternary() {
    let log = new_leg_log();
    let r = run_mocked(
        &log,
        &[".a", ".b", ".c"],
        &["t0".to_string(), "t1".to_string(), "t2".to_string()],
        1,
    );
    let labels: Vec<&str> = r.entries.iter().map(|e| e.label.as_str()).collect();
    assert_eq!(labels, vec!["1", "×", "3"]);
}

// T2 (U1b) — hovered=-1 (дефолт :21) → ВСЕ числовые.
#[test]
fn behavioral_label_default_no_hover() {
    let log = new_leg_log();
    let r = run_mocked(&log, &[".a", ".b"], &[], -1);
    let labels: Vec<&str> = r.entries.iter().map(|e| e.label.as_str()).collect();
    assert_eq!(labels, vec!["1", "2"]);
}

// T3 (U1c) — hovered=0 → первая запись «×».
#[test]
fn behavioral_label_first_hovered() {
    let log = new_leg_log();
    let r = run_mocked(&log, &[".a", ".b", ".c"], &[], 0);
    let labels: Vec<&str> = r.entries.iter().map(|e| e.label.as_str()).collect();
    assert_eq!(labels, vec!["×", "2", "3"]);
}

// T4 (U2a/U2b) — title: presente → значение; короткая масса → ?? "".
#[test]
fn behavioral_title_fallback() {
    let log = new_leg_log();
    let r = run_mocked(&log, &[".a", ".b"], &["zen-unzap-tooltip".to_string()], -1);
    let titles: Vec<&str> = r.entries.iter().map(|e| e.title.as_str()).collect();
    assert_eq!(titles, vec!["zen-unzap-tooltip", ""]);
}

// T5 (U2c) — лишние tooltips игнорируются (map по entries).
#[test]
fn behavioral_extra_tooltips_ignored() {
    let log = new_leg_log();
    let tooltips: Vec<String> = (0..3).map(|i| format!("t{i}")).collect();
    let r = run_mocked(&log, &[".a"], &tooltips, -1);
    assert_eq!(r.entries.len(), 1);
    assert_eq!(r.entries[0].title, "t0");
}

// T6 (U3a) — helper l10n: непустой список → «zen-remove-zap-helper».
#[test]
fn unit_helper_remove_polarity() {
    let log = new_leg_log();
    let r = run_mocked(&log, &[".a"], &[], -1);
    assert_eq!(r.helper_l10n_id, "zen-remove-zap-helper");
}

// T7 (U3b) — helper l10n: пустой список → «zen-add-zap-helper».
#[test]
fn behavioral_helper_add_polarity() {
    let log = new_leg_log();
    let r = run_mocked(&log, &[], &[], -1);
    assert_eq!(r.helper_l10n_id, "zen-add-zap-helper");
}

// T8 (U4a) — порядок construction-ног: hover/unhover/unzap на
// запись (атрибуты :103/:104/:105), затем disable (:121).
#[test]
fn behavioral_construction_order() {
    let log = new_leg_log();
    let _ = run_mocked(&log, &[".a", ".b"], &[], -1);
    assert_legs(
        &log,
        &[
            "hover:0:.a",
            "unhover",
            "unzap:.a",
            "hover:1:.b",
            "unhover",
            "unzap:.b",
            "disable",
        ],
    );
}

// T9 (U4b/U4c) — пустые entries → ТОЛЬКО disable-нога; disable
// РОВНО ОДИН раз.
#[test]
fn behavioral_empty_entries_disable_once() {
    let log = new_leg_log();
    let r = run_mocked(&log, &[], &[], -1);
    assert_legs(&log, &["disable"]);
    assert_eq!(r.entries.len(), 0);
}

// T10 (U5a/U5b) — selector VERBATIM в hover/unzap-ногах (спецсимволы
// + пустая строка).
#[test]
fn behavioral_selector_verbatim() {
    let log = new_leg_log();
    let _ = run_mocked(&log, &[".cls:hover", ""], &[], -1);
    let legs = log.borrow();
    assert_eq!(legs[0], "hover:0:.cls:hover");
    assert_eq!(legs[5], "unzap:");
}

// T11 (U6a) — count-поле НЕ читается (квирк деструктуры :98):
// рендер идентичен — порт принимает только selectors (count-данные
// в шов не попадают).
#[test]
fn behavioral_count_unread() {
    let log = new_leg_log();
    let _ = run_mocked(&log, &[".a"], &["t0".to_string()], 0);
    assert_legs(&log, &["hover:0:.a", "unhover", "unzap:.a", "disable"]);
}

// T12 (U7) — the PURITY: матрица ×1000 — идентичные carrier + ноги.
#[test]
fn purity_1000_full_sequence() {
    let (legs, labels) = purity_x1000(|| {
        let log = new_leg_log();
        let r = run_mocked(
            &log,
            &[".a", ".b"],
            &["t0".to_string(), "t1".to_string()],
            1,
        );
        (
            log.into_inner(),
            r.entries
                .iter()
                .map(|e| e.label.clone())
                .collect::<Vec<String>>(),
        )
    });
    assert_eq!(legs.len(), 7);
    assert_eq!(legs[1], "unhover");
    assert_eq!(legs[6], "disable");
    assert_eq!(labels, vec!["1".to_string(), "×".to_string()]);
}
