// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//! Общие примитивы для НОВЫХ тест-бинов (архи-ревизия C4, 2026-12-19).
//!
//! Старые бины не тронуты (стабильность baseline'ов); новые бины получают
//! модуль через генератор: scripts/new_test_bin.py --harness печатает
//!   #[path = "common/mod.rs"]
//!   mod harness;
//!   use harness::{assert_legs, new_leg_log, purity_twice, purity_x1000};
//!
//! Мотив: 676 обёрток legs/purity в 1064 бинах tests/ — доминирующий дубль;
//! примитивы покрывают две основные формы: порядок-свидетельство ног и
//! чистоту повторных вызовов.

#![forbid(unsafe_code)]

use std::cell::RefCell;

/// Порядок-свидетельство: лог ног (паттерн add -> callback -> delete).
/// Строки ног пушит вызывающая сторона (формат leg-specific).
pub fn new_leg_log() -> RefCell<Vec<String>> {
    RefCell::new(Vec::new())
}

/// Дословная проверка всей цепи ног: порядок и состав строк.
pub fn assert_legs(log: &RefCell<Vec<String>>, expected: &[&str]) {
    let got = log.borrow();
    assert_eq!(
        got.as_slice(),
        expected,
        "leg chain mismatch (order witness)"
    );
}

/// Чистота: два вызова — идентичный результат (доминирующая форма, 540+ бинов).
/// Возвращает первый результат. Грань FnMut: проходит и чистое замыкание,
/// и замыкание с мутабельным захватом.
pub fn purity_twice<T: PartialEq + std::fmt::Debug>(mut call: impl FnMut() -> T) -> T {
    let first = call();
    let second = call();
    assert_eq!(second, first, "purity: second call diverged from the first");
    first
}

/// Чистота: 1000 вызовов, все идентичны первому (форма purity_x1000, 124 бина).
/// Возвращает первый результат; при расхождении — индекс расходящегося вызова.
pub fn purity_x1000<T: PartialEq + std::fmt::Debug>(mut call: impl FnMut() -> T) -> T {
    let first = call();
    for i in 1..1000 {
        let current = call();
        assert_eq!(
            current, first,
            "purity x1000: call #{i} diverged from the first"
        );
    }
    first
}
