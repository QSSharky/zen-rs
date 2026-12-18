// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `update_font_button_visuals` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1440` (Q0508 — size 29, SYNC).
// Pins from probe b272_probe.js P1–P10 (Node host-language
// reimplementation; NOT original-code runs). Хендлы (прецедент пробы):
// grid=101, select=202, children 301+, options 401+. CHAIN-WITNESS
// (§9-закрытие): on_font_change Q0507 (DONE, :800 шов
// update_font_button_visuals) → РЕАЛЬНЫЙ этот порт — сквозная host-wire
// цепь (тест unit_chain_witness; Q0446 D6 форма).
use rewritten_rust::zen::boosts::editor_ops::{on_font_change, update_font_button_visuals};
use std::cell::RefCell;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног + чистоты.
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

const GRID: u64 = 101;
const SELECT: u64 = 202;

// run_-хелпер (стиль B270/B271): швы строятся ЗДЕСЬ; buttons/options —
// конфигурация DOM-сценария: (id, font_data: None = АТРИБУТ ОТСУТСТВУЕТ —
// getAttribute → null, проба P2) и (id, value). Ноги witness'ят все 10
// швов порта в порядке источника.
fn run_ufbv(
    font_family: &str,
    buttons: &[(u64, Option<&str>)],
    options: &[(u64, &str)],
    log: &RefCell<Vec<String>>,
) {
    update_font_button_visuals(
        font_family,
        |id| {
            log.borrow_mut().push(format!("get-element-by-id:{id}"));
            if id == "zen-boost-font-grid" {
                GRID
            } else {
                SELECT
            }
        },
        |_| {
            log.borrow_mut().push(format!("get-children:{GRID}"));
            buttons.iter().map(|(id, _)| *id).collect()
        },
        |child, attr| {
            log.borrow_mut()
                .push(format!("get-attribute:{child}:{attr}"));
            buttons
                .iter()
                .find(|(id, _)| *id == child)
                .and_then(|(_, fd)| fd.map(|s| s.to_string()))
        },
        |child, class| {
            log.borrow_mut()
                .push(format!("class-list-add:{child}:{class}"))
        },
        |child, class| {
            log.borrow_mut()
                .push(format!("class-list-remove:{child}:{class}"))
        },
        |_| {
            log.borrow_mut().push(format!("get-options:{SELECT}"));
            options.iter().map(|(id, _)| *id).collect()
        },
        |option| {
            log.borrow_mut().push(format!("get-option-value:{option}"));
            options
                .iter()
                .find(|(id, _)| *id == option)
                .map(|(_, v)| v.to_string())
                .expect("option id present in the scenario")
        },
        |sel, value| {
            log.borrow_mut()
                .push(format!("set-select-value:{sel}:{value}"))
        },
        |sel, attr, value| {
            log.borrow_mut()
                .push(format!("set-attribute:{sel}:{attr}:{value}"))
        },
        |sel, attr| {
            log.borrow_mut()
                .push(format!("remove-attribute:{sel}:{attr}"))
        },
    )
}

// Тест 1 — happy-path полная цепь (проба P1): 2 кнопки (match → ADD;
// no-match → REMOVE) + options (первый match на индексе 1) + family
// non-empty + foundActive → else → REMOVE has-selection.
#[test]
fn unit_happy_chain() {
    let log = new_leg_log();
    run_ufbv(
        "Arial",
        &[(301, Some("Arial")), (302, Some("Verdana"))],
        &[(401, "Comic"), (402, "Arial")],
        &log,
    );
    assert_legs(
        &log,
        &[
            "get-element-by-id:zen-boost-font-grid",
            "get-children:101",
            "get-attribute:301:font-data",
            "class-list-add:301:zen-boost-font-button-active",
            "get-attribute:302:font-data",
            "class-list-remove:302:zen-boost-font-button-active",
            "get-element-by-id:zen-boost-font-select",
            "get-options:202",
            "get-option-value:401",
            "get-option-value:402",
            "set-select-value:202:Arial",
            "remove-attribute:202:has-selection",
        ],
    );
}

// Тест 2 — LOOSE-== ловушки (пробы P2/P3): (a) атрибут ОТСУТСТВУЕТ
// (null) vs family "" — JS null == "" FALSE → REMOVE; (b) атрибут ""
// vs family "" — "" == "" TRUE → ADD. Контраст в одном тесте.
#[test]
fn unit_loose_eq_traps() {
    // (a) P2: null == "" → no match.
    let log = new_leg_log();
    run_ufbv("", &[(301, None)], &[(401, "")], &log);
    assert_legs(
        &log,
        &[
            "get-element-by-id:zen-boost-font-grid",
            "get-children:101",
            "get-attribute:301:font-data",
            "class-list-remove:301:zen-boost-font-button-active",
            "get-element-by-id:zen-boost-font-select",
            "get-options:202",
            "get-option-value:401",
            "set-select-value:202:",
            "remove-attribute:202:has-selection",
        ],
    );
    // (b) P3: "" == "" → match.
    let log = new_leg_log();
    run_ufbv("", &[(301, Some(""))], &[(401, "")], &log);
    assert_legs(
        &log,
        &[
            "get-element-by-id:zen-boost-font-grid",
            "get-children:101",
            "get-attribute:301:font-data",
            "class-list-add:301:zen-boost-font-button-active",
            "get-element-by-id:zen-boost-font-select",
            "get-options:202",
            "get-option-value:401",
            "set-select-value:202:",
            "remove-attribute:202:has-selection",
        ],
    );
}

// Тест 3 — MULTIPLE matches (проба P4): ADD вызывается НА КАЖДУЮ
// совпавшую кнопку (DOM-идемпотентность — квирк оригинала);
// foundActive=true → финал else → REMOVE.
#[test]
fn unit_multi_match_add_per_button() {
    let log = new_leg_log();
    run_ufbv(
        "Arial",
        &[(301, Some("Arial")), (302, Some("Arial"))],
        &[(401, "Arial")],
        &log,
    );
    assert_legs(
        &log,
        &[
            "get-element-by-id:zen-boost-font-grid",
            "get-children:101",
            "get-attribute:301:font-data",
            "class-list-add:301:zen-boost-font-button-active",
            "get-attribute:302:font-data",
            "class-list-add:302:zen-boost-font-button-active",
            "get-element-by-id:zen-boost-font-select",
            "get-options:202",
            "get-option-value:401",
            "set-select-value:202:Arial",
            "remove-attribute:202:has-selection",
        ],
    );
}

// Тест 4 — NO match + NO option match + family non-empty (проба P5):
// все REMOVE + НОЛЬ записей + SET has-selection (предусловие SET:
// family non-empty AND !foundActive).
#[test]
fn unit_no_match_sets_has_selection() {
    let log = new_leg_log();
    run_ufbv("Arial", &[(301, Some("Verdana"))], &[(401, "Comic")], &log);
    assert_legs(
        &log,
        &[
            "get-element-by-id:zen-boost-font-grid",
            "get-children:101",
            "get-attribute:301:font-data",
            "class-list-remove:301:zen-boost-font-button-active",
            "get-element-by-id:zen-boost-font-select",
            "get-options:202",
            "get-option-value:401",
            "set-attribute:202:has-selection:true",
        ],
    );
}

// Тест 5 — options break (проба P6): ПЕРВАЯ совпавшая опция побеждает;
// ВТОРАЯ равная опция НЕ читается (loop exited) — ровно ОДНА запись.
#[test]
fn unit_first_option_match_breaks() {
    let log = new_leg_log();
    run_ufbv(
        "Arial",
        &[(301, Some("Arial"))],
        &[(401, "Arial"), (402, "Arial")],
        &log,
    );
    assert_legs(
        &log,
        &[
            "get-element-by-id:zen-boost-font-grid",
            "get-children:101",
            "get-attribute:301:font-data",
            "class-list-add:301:zen-boost-font-button-active",
            "get-element-by-id:zen-boost-font-select",
            "get-options:202",
            "get-option-value:401",
            "set-select-value:202:Arial",
            "remove-attribute:202:has-selection",
        ],
    );
}

// Тест 6 — NO option match (проба P7): НОЛЬ set-select-value ног —
// select СОХРАНЯЕТ прежнее значение (NO-RESET квирк); кнопка совпала →
// foundActive → финал else → REMOVE.
#[test]
fn unit_no_option_match_no_write() {
    let log = new_leg_log();
    run_ufbv("Arial", &[(301, Some("Arial"))], &[(401, "Verdana")], &log);
    assert_legs(
        &log,
        &[
            "get-element-by-id:zen-boost-font-grid",
            "get-children:101",
            "get-attribute:301:font-data",
            "class-list-add:301:zen-boost-font-button-active",
            "get-element-by-id:zen-boost-font-select",
            "get-options:202",
            "get-option-value:401",
            "remove-attribute:202:has-selection",
        ],
    );
}

// Тест 7 — граничные DOM-состояния (пробы P8/P9): (a) family "" +
// foundActive → else → REMOVE (SET требует ОБОИХ условий: family
// non-empty AND !foundActive); (b) ZERO children + ZERO options — оба
// цикла пропущены, финальная attribute-логика ВСЁ РАВНО выполняется
// (non-empty family, no match → SET).
#[test]
fn unit_empty_family_and_zero_dom() {
    // (a) P8: family "" → никогда SET.
    let log = new_leg_log();
    run_ufbv("", &[(301, Some(""))], &[(401, "Arial")], &log);
    assert_legs(
        &log,
        &[
            "get-element-by-id:zen-boost-font-grid",
            "get-children:101",
            "get-attribute:301:font-data",
            "class-list-add:301:zen-boost-font-button-active",
            "get-element-by-id:zen-boost-font-select",
            "get-options:202",
            "get-option-value:401",
            "remove-attribute:202:has-selection",
        ],
    );
    // (b) P9: пустые коллекции.
    let log = new_leg_log();
    run_ufbv("Arial", &[], &[], &log);
    assert_legs(
        &log,
        &[
            "get-element-by-id:zen-boost-font-grid",
            "get-children:101",
            "get-element-by-id:zen-boost-font-select",
            "get-options:202",
            "set-attribute:202:has-selection:true",
        ],
    );
}

// Тест 8 — CHAIN-WITNESS (§9-закрытие): on_font_change Q0507 (DONE —
// :800 шов update_font_button_visuals, ПЕРВАЯ trailing-нога) → шов-
// замыкание ВЫЗЫВАЕТ РЕАЛЬНЫЙ этот порт (Q0446 D6 форма — host применяет
// запись family ПЕРЕД вызовом шва: family = POST-WRITE значение).
#[test]
fn unit_chain_witness() {
    let log = new_leg_log();
    let buttons = [(301u64, Some("Arial"))];
    let options = [(401u64, "Arial")];
    // on_font_change("Verdana" → "Arial"): same-font НЕТ → next = "Arial";
    // changeWasMade=true UNCONDITIONAL; TAIL update_current_boost.
    let (next_family, change_was_made) = on_font_change(
        "Verdana",
        "Arial",
        || run_ufbv("Arial", &buttons, &options, &log),
        || log.borrow_mut().push("update-current-boost".to_string()),
    );
    assert_eq!(next_family, "Arial");
    assert!(change_was_made);
    assert_legs(
        &log,
        &[
            // Тело — цепь update_font_button_visuals (форма P1).
            "get-element-by-id:zen-boost-font-grid",
            "get-children:101",
            "get-attribute:301:font-data",
            "class-list-add:301:zen-boost-font-button-active",
            "get-element-by-id:zen-boost-font-select",
            "get-options:202",
            "get-option-value:401",
            "set-select-value:202:Arial",
            "remove-attribute:202:has-selection",
            // Хвост on_font_change: updateCurrentBoost Q0509 (host-wired).
            "update-current-boost",
        ],
    );
}

// Тест 9 — чистота ×1000 (проба P10): идентичный вход → идентичная
// цепь ног (складка лога на каждый вызов — сравнение со ПЕРВЫМ).
#[test]
fn unit_purity_x1000() {
    let buttons = [(301u64, Some("Arial")), (302u64, Some("Verdana"))];
    let options = [(401u64, "Comic"), (402u64, "Arial")];
    let first = purity_x1000(|| {
        let log = new_leg_log();
        run_ufbv("Arial", &buttons, &options, &log);
        // Привязка ДО tail — временный Ref уничтожается до `log` (E0597
        // drop-order; create_program purity-паттерн).
        let legs = log.borrow().to_vec();
        legs
    });
    assert!(!first.is_empty());
}
