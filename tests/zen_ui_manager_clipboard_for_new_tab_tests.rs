// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `clipboardForNewTab()` —
// `src/zen/common/modules/ZenUIManager.mjs:587` (Q0809 — the
// «new-tab clipboard» pair half of B225; the sibling
// `newTabButtonWantsClipboard()` (Q0810, :603) is covered by
// zen_ui_manager_new_tab_button_wants_clipboard_tests.rs).
// Citation: ZenUIManager.mjs:587 — the queue row Q0809 (own line,
// exact, no range). Pins from probe b225_probe.js C1-C9 (Node
// host-language reimplementation; NOT original-code runs). The
// seam-closing context: the DONE port offer_new_tab_paste_and_search
// (ZenSpace.mjs :665-688, Q2559) carries this function as its
// leg — the test witnesses the port in ISOLATION (the legs are the
// seams; the host wires them).
// Complexity 7 ≤ 20 — the floor-7 test set (the GOAL §3 rule);
// C1-C9 pins fold into 8 tests.
use rewritten_rust::zen::common::urlbar_delegates::clipboard_for_new_tab;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

// C1+C2: null/undefined -> '' (falsy гейт; strip НЕ вызван).
// Оба JS-falsy эквивалентны через None (порт-домен: хост мапит
// null/undefined в None); Some("") = пустая строка — C3 отдельно.
#[test]
fn t1_t2_falsy_guard_null_undefined() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let result = clipboard_for_new_tab(
        || None,
        move |s| {
            l.borrow_mut().push(format!("strip:{s}"));
            s.to_string()
        },
    );
    assert_eq!(result, "", "null/undefined clipboard -> empty string");
    assert!(log.borrow().is_empty(), "strip NOT called on falsy");
}

// C3: '' -> '' (пустая строка — единственный falsy среди строк;
// strip НЕ вызван).
#[test]
fn t3_empty_string_guard() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let result = clipboard_for_new_tab(
        || Some(String::new()),
        move |s| {
            l.borrow_mut().push(format!("strip:{s}"));
            s.to_string()
        },
    );
    assert_eq!(result, "", "empty string is falsy");
    assert!(log.borrow().is_empty(), "strip NOT called on empty");
}

// C4: '  hello  ' -> strip(identity) -> trim -> 'hello'; strip
// получает СЫРОЙ текст (порядок ног).
#[test]
fn t4_normal_trim() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let result = clipboard_for_new_tab(
        || Some("  hello  ".to_string()),
        move |s| {
            l.borrow_mut().push(format!("strip:{s}"));
            s.to_string()
        },
    );
    assert_eq!(result, "hello", "trim after strip");
    assert_eq!(log.borrow().join(","), "strip:  hello  ", "strip got RAW");
}

// C5: '0' ВЫЖИВАЕТ (не falsy — B413 T9 прецедент).
#[test]
fn t5_zero_string_survives() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let result = clipboard_for_new_tab(
        || Some("0".to_string()),
        move |s| {
            l.borrow_mut().push("strip".to_string());
            s.to_string()
        },
    );
    assert_eq!(result, "0", "zero string survives the guard");
    assert_eq!(log.borrow().join(","), "strip", "strip called");
}

// C6+C7: ДВУХНОГАЯ цепочка — strip ПЕРВЫЙ, trim ПОСЛЕ; strip-
// результат с пробелами снимается (цепочный порядок).
#[test]
fn t6_t7_leg_order_strip_then_trim() {
    let result = clipboard_for_new_tab(
        || Some("raw".to_string()),
        |_| "  padded  ".to_string(), // strip ДОБАВЛЯЕТ пробелы
    );
    assert_eq!(result, "padded", "trim removes the strip-added spaces");
    let result2 = clipboard_for_new_tab(
        || Some("  x  ".to_string()),
        |s| format!("  {s}  "), // strip оборачивает пробелами
    );
    assert_eq!(result2, "x", "trim AFTER strip wins");
}

// C8: PURE — два идентичных прогона равны (join-дисциплина).
#[test]
fn t8_pure() {
    let run = || {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        let r = clipboard_for_new_tab(
            || Some("  t  ".to_string()),
            move |s| {
                l.borrow_mut().push(format!("s:{s}"));
                s.to_string()
            },
        );
        let joined = log.borrow().join("|");
        (r, joined)
    };
    let (r1, l1) = run();
    let (r2, l2) = run();
    assert_eq!(r1, r2);
    assert_eq!(l1, l2);
    assert_eq!(r1, "t");
    assert_eq!(l1, "s:  t  ");
}

// C9 (Rust-сторона): trim-ДИВЕРГЕНЦИЯ B342/B413 класса — Rust
// .trim() снимает NEL U+0085 (JS НЕ снимает) и НЕ снимает ZWNBSP
// U+FEFF (JS снимает). Порт зеркалит Rust-множество; дивергенция
// ЗАФИКСИРОВАНА (прецедент B413 edge_trim_divergence_quirk).
#[test]
fn t9_trim_divergence_quirk() {
    // NEL U+0085: JS НЕ трогает, Rust .trim() снимает.
    let nel = clipboard_for_new_tab(|| Some("\u{0085}x\u{0085}".to_string()), |s| s.to_string());
    assert_eq!(nel, "x", "Rust .trim() STRIPS NEL (divergence)");
    // ZWNBSP U+FEFF: JS трогает, Rust .trim() НЕ снимает.
    let feff = clipboard_for_new_tab(|| Some("\u{FEFF}y\u{FEFF}".to_string()), |s| s.to_string());
    assert_eq!(feff, "\u{FEFF}y\u{FEFF}", "Rust .trim() KEEPS FEFF");
}
