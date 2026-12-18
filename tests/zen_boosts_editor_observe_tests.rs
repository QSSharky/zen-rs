// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `observe` — `src/zen/boosts/ZenBoostsEditor.mjs:213`
// (Q0456 — size 27, SYNC — switch-dispatcher over SEVEN verbatim topics).
// Pins from probe b273_probe.js P1–P10 (Node host-language
// reimplementation; NOT original-code runs). CANONICAL PATH:
// zen::boosts::editor_ops::observe — NOT flat-re-exported (the B245
// rule: zen::mods + manager_ops Q0524 + share_dialog Q0418/Q0424 already
// carry `observe`; the test-binary name follows the B245 dialog_observe
// pattern — editor_observe). CHAIN-WITNESS (тест 8): «zap-state-update»
// → РЕАЛЬНЫЙ on_update_zap_button_visual (Q0476) + «zen-theme-change»
// → РЕАЛЬНЫЙ update_color_scheme (Q0457) — D6 host-wire форма.
use rewritten_rust::zen::boosts::editor_ops::{
    observe, on_update_zap_button_visual, update_color_scheme,
};
use std::cell::RefCell;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног + чистоты.
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

// run_-хелпер (стиль B270/B272): швы строятся ЗДЕСЬ (ОДИН замыкание на
// JS-ветвь — manager_ops Q0524 прецедент); subject параметризован (мёртвый
// параметр — B226 carry; матрица тест 7). Ноги зеркалят пробные leg-имена.
fn run_obs(subject: u64, topic: &str, data: Option<&str>, log: &RefCell<Vec<String>>) -> bool {
    observe(
        subject,
        topic,
        data,
        || log.borrow_mut().push("on-zap-state-update".to_string()),
        |d| {
            log.borrow_mut()
                .push(format!("on-picker-state-update:{}", d.unwrap_or("null")))
        },
        |d| {
            log.borrow_mut()
                .push(format!("on-picker-picked:{}", d.unwrap_or("null")))
        },
        || log.borrow_mut().push("on-zap-list-update".to_string()),
        || log.borrow_mut().push("close-editor-window".to_string()),
        || log.borrow_mut().push("on-theme-change".to_string()),
    )
}

// Тест 1 — «zap-state-update» ветвь (проба P1): ОДНА нога, сигнал false.
#[test]
fn unit_zap_state_update_arm() {
    let log = new_leg_log();
    let signal = run_obs(999, "zap-state-update", None, &log);
    assert!(!signal);
    assert_legs(&log, &["on-zap-state-update"]);
}

// Тест 2 — picker-ветви: data FLOWS (пробы P2/P3) + None-вариант
// (JS-строфикация «null» в харнессе).
#[test]
fn unit_picker_branches_data_flow() {
    let log = new_leg_log();
    let s1 = run_obs(999, "selector-picker-state-update", Some("SEL"), &log);
    let s2 = run_obs(999, "selector-picker-picked", Some("SEL"), &log);
    let s3 = run_obs(999, "selector-picker-state-update", None, &log);
    assert!(!s1 && !s2 && !s3);
    assert_legs(
        &log,
        &[
            "on-picker-state-update:SEL",
            "on-picker-picked:SEL",
            "on-picker-state-update:null",
        ],
    );
}

// Тест 3 — «zap-list-update» — ЕДИНСТВЕННАЯ write-ветвь (проба P4):
// нога + сигнал TRUE (порт РЕШАЕТ, хост ПРИМЕНЯЕТ запись).
#[test]
fn unit_zap_list_update_write_signal() {
    let log = new_leg_log();
    let signal = run_obs(999, "zap-list-update", None, &log);
    assert!(signal, "zap-list-update is the ONLY write arm (probe P4)");
    assert_legs(&log, &["on-zap-list-update"]);
}

// Тест 4 — or-pattern ветвь (пробы P5/P6): «zen-boosts-kill-editor» и
// «zen-boosts-active-change» — ДВА отдельных JS-кейса с ИДЕНТИЧНЫМ телом
// → одна close-нога на каждый topic.
#[test]
fn unit_close_topics_or_pattern() {
    let log = new_leg_log();
    let s1 = run_obs(999, "zen-boosts-kill-editor", None, &log);
    let s2 = run_obs(999, "zen-boosts-active-change", None, &log);
    assert!(!s1 && !s2);
    assert_legs(&log, &["close-editor-window", "close-editor-window"]);
}

// Тест 5 — «zen-theme-change» ветвь (проба P7): theme-нога, сигнал false.
#[test]
fn unit_theme_change_arm() {
    let log = new_leg_log();
    let signal = run_obs(999, "zen-theme-change", None, &log);
    assert!(!signal);
    assert_legs(&log, &["on-theme-change"]);
}

// Тест 6 — NO default (пробы P8/P9): неизвестный topic + пустой topic —
// НОЛЬ ног, сигнал false (switch матчит литералы).
#[test]
fn unit_unknown_topic_silent() {
    let log = new_leg_log();
    let s1 = run_obs(999, "bogus-topic", Some("SEL"), &log);
    let s2 = run_obs(999, "", None, &log);
    assert!(!s1 && !s2);
    assert_legs(&log, &[]);
}

// Тест 7 — DEAD subject (B226 carry): все 7 topics при subject=1 и
// subject=2 — ИДЕНТИЧНЫЙ вывод (ноги + сигнал); JS-тело subject НЕ читает.
#[test]
fn unit_subject_dead_matrix() {
    let topics = [
        "zap-state-update",
        "selector-picker-state-update",
        "selector-picker-picked",
        "zap-list-update",
        "zen-boosts-kill-editor",
        "zen-boosts-active-change",
        "zen-theme-change",
    ];
    for topic in topics {
        let log_a = new_leg_log();
        let log_b = new_leg_log();
        let sig_a = run_obs(1, topic, Some("SEL"), &log_a);
        let sig_b = run_obs(2, topic, Some("SEL"), &log_b);
        assert_eq!(sig_a, sig_b, "subject must not affect the signal ({topic})");
        assert_eq!(
            log_a.borrow().clone(),
            log_b.borrow().clone(),
            "dead subject ({topic})"
        );
    }
}

// Тест 8 — CHAIN-WITNESS (D6 host-wire): «zap-state-update» → РЕАЛЬНЫЙ
// on_update_zap_button_visual (Q0476 — get_element_by_id/send_query/
// set_attribute швы мокаются); «zen-theme-change» → РЕАЛЬНЫЙ
// update_color_scheme (Q0457 — is_dark_mode=true, code_editor_ready=
// false → ОДНА нога). Сигналы обеих вызовов — false.
#[test]
fn unit_chain_witness() {
    let log = new_leg_log();
    // Вызов 1 — zap-state-update → РЕАЛЬНЫЙ Q0476 порт (send_query → true
    // → «enabled»/«true» VERBATIM; mode-порядок ["zap","focus"] — порт-side).
    let sig1 = observe(
        999,
        "zap-state-update",
        None,
        || {
            on_update_zap_button_visual(
                |id| {
                    log.borrow_mut().push(format!("get-element-by-id:{id}"));
                    if id == "zen-boost-zap" {
                        301
                    } else {
                        302
                    }
                },
                |topic, mode| {
                    log.borrow_mut().push(format!("send-query:{topic}:{mode}"));
                    true
                },
                |btn, attr, value| {
                    log.borrow_mut()
                        .push(format!("set-attribute:{btn}:{attr}:{value}"));
                },
            );
        },
        |_| log.borrow_mut().push("UNEXPECTED-picker-state".to_string()),
        |_| {
            log.borrow_mut()
                .push("UNEXPECTED-picker-picked".to_string())
        },
        || log.borrow_mut().push("UNEXPECTED-zap-list".to_string()),
        || log.borrow_mut().push("UNEXPECTED-close".to_string()),
        || log.borrow_mut().push("UNEXPECTED-theme".to_string()),
    );
    // Вызов 2 — zen-theme-change → РЕАЛЬНЫЙ Q0457 порт (dark, editor
    // НЕ готов → одна нога set-color-scheme).
    let sig2 = observe(
        999,
        "zen-theme-change",
        None,
        || log.borrow_mut().push("UNEXPECTED-zap-state".to_string()),
        |_| log.borrow_mut().push("UNEXPECTED-picker-state".to_string()),
        |_| {
            log.borrow_mut()
                .push("UNEXPECTED-picker-picked".to_string())
        },
        || log.borrow_mut().push("UNEXPECTED-zap-list".to_string()),
        || log.borrow_mut().push("UNEXPECTED-close".to_string()),
        || {
            update_color_scheme(
                true,
                false,
                |scheme| log.borrow_mut().push(format!("set-color-scheme:{scheme}")),
                |_| {
                    log.borrow_mut().push("UNEXPECTED-code-editor".to_string());
                    0
                },
                |_| {
                    log.borrow_mut().push("UNEXPECTED-iframe".to_string());
                    0
                },
                |_, _| log.borrow_mut().push("UNEXPECTED-class".to_string()),
            );
        },
    );
    assert!(!sig1 && !sig2);
    assert_legs(
        &log,
        &[
            // Q0476 тело (mode «zap» затем «focus»).
            "get-element-by-id:zen-boost-zap",
            "send-query:ZenBoost:ZapModeEnabled:zap",
            "send-query:ZenBoost:ZapModeAny:zap",
            "set-attribute:301:enabled:true",
            "get-element-by-id:zen-boost-focus",
            "send-query:ZenBoost:ZapModeEnabled:focus",
            "send-query:ZenBoost:ZapModeAny:focus",
            "set-attribute:302:enabled:true",
            // Q0457 тело (code_editor_ready=false → одна нога).
            "set-color-scheme:dark",
        ],
    );
}

// Тест 9 — чистота ×1000 (проба P10): идентичный вход → идентичный вывод
// (сигнал + цепь ног — складка лога на каждый вызов).
#[test]
fn unit_purity_x1000() {
    let first = purity_x1000(|| {
        let log = new_leg_log();
        let signal = run_obs(999, "zap-list-update", None, &log);
        // Привязка ДО tail — временный Ref уничтожается до `log` (E0597
        // drop-order — B272 урок).
        let legs = log.borrow().to_vec();
        (signal, legs)
    });
    assert!(first.0, "the write arm must signal true");
    assert_eq!(first.1, vec!["on-zap-list-update".to_string()]);
}
