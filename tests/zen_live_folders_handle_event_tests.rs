// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
//! B401 tests — `handle_event` (Q1843, ZenLiveFoldersManager-триаж).
//! Original: src/zen/live-folders/ZenLiveFoldersManager.sys.mjs:114.
//! JS ground truth: probe b401_probe.js 43/43 (HE1–HE10).
//! NON-FLAT путь — `handle_event` коллидирует repo-wide (×5+):
//! канон `zen::live_folders::manager_ops::handle_event`.

use std::cell::Cell;

// Канон-путь (NON-FLAT — manager_ops публичный).
use rewritten_rust::zen::live_folders::manager_ops::handle_event;

fn counts() -> (Cell<usize>, Cell<usize>, Cell<usize>, Cell<usize>) {
    (Cell::new(0), Cell::new(0), Cell::new(0), Cell::new(0))
}

fn dispatch(counts: &(Cell<usize>, Cell<usize>, Cell<usize>, Cell<usize>), event_type: &str) {
    let (dismiss, removed, command, click) = counts;
    handle_event(
        event_type,
        || dismiss.set(dismiss.get() + 1),
        || removed.set(removed.get() + 1),
        || command.set(command.get() + 1),
        || click.set(click.get() + 1),
    );
}

#[test]
fn he1_tab_ungrouped_routes_to_on_tab_dismiss() {
    // JS :116-119 — case "TabUngrouped" — the or-pattern head.
    let c = counts();
    dispatch(&c, "TabUngrouped");
    assert_eq!(
        (c.0.get(), c.1.get(), c.2.get(), c.3.get()),
        (1, 0, 0, 0),
        "ровно один шов on_tab_dismiss"
    );
}

#[test]
fn he2_tab_close_shares_the_dismiss_branch() {
    // JS :117 — case "TabClose" — fall-through в тот же branch.
    let c = counts();
    dispatch(&c, "TabClose");
    assert_eq!(
        (c.0.get(), c.1.get(), c.2.get(), c.3.get()),
        (1, 0, 0, 0),
        "or-pattern: тот же on_tab_dismiss"
    );
}

#[test]
fn he3_tab_group_removed_routes_alone() {
    // JS :121-123 — case "TabGroupRemoved".
    let c = counts();
    dispatch(&c, "TabGroupRemoved");
    assert_eq!((c.0.get(), c.1.get(), c.2.get(), c.3.get()), (0, 1, 0, 0));
}

#[test]
fn he4_command_routes_to_on_command() {
    // JS :125-127 — case "command" (строчными).
    let c = counts();
    dispatch(&c, "command");
    assert_eq!((c.0.get(), c.1.get(), c.2.get(), c.3.get()), (0, 0, 1, 0));
}

#[test]
fn he5_click_routes_to_on_action_button_click() {
    // JS :129-131 — case "click".
    let c = counts();
    dispatch(&c, "click");
    assert_eq!((c.0.get(), c.1.get(), c.2.get(), c.3.get()), (0, 0, 0, 1));
}

#[test]
fn he6_unknown_type_is_silently_ignored() {
    // NO DEFAULT (JS :133) — неизвестный type: ВСЕ швы ×0 (HE6).
    let c = counts();
    dispatch(&c, "unknown-event");
    assert_eq!((c.0.get(), c.1.get(), c.2.get(), c.3.get()), (0, 0, 0, 0));
}

#[test]
fn he7_empty_type_is_silently_ignored() {
    // Пустой type — без case, тихий ignore (HE7).
    let c = counts();
    dispatch(&c, "");
    assert_eq!((c.0.get(), c.1.get(), c.2.get(), c.3.get()), (0, 0, 0, 0));
}

#[test]
fn he8_case_sensitivity() {
    // JS switch strict-equality — "COMMAND"/"Click" НЕ матчат
    // "command"/"click" (HE8).
    let c = counts();
    dispatch(&c, "COMMAND");
    dispatch(&c, "Click");
    dispatch(&c, "TabUngrouped ");
    dispatch(&c, "CLICK");
    assert_eq!(
        (c.0.get(), c.1.get(), c.2.get(), c.3.get()),
        (0, 0, 0, 0),
        "регистр чувствителен; пробельный хвост тоже не матчит"
    );
}

#[test]
fn he9_exactly_once_per_known_type() {
    // HE9: 4 разных типа — 4 шва ×1 каждый (no double-dispatch).
    let c = counts();
    dispatch(&c, "TabUngrouped");
    dispatch(&c, "command");
    dispatch(&c, "click");
    dispatch(&c, "TabGroupRemoved");
    assert_eq!(
        (c.0.get(), c.1.get(), c.2.get(), c.3.get()),
        (1, 1, 1, 1),
        "каждый шов ровно один раз"
    );
}

#[test]
fn he10_repeated_same_type_dispatches_every_time() {
    // Каждый вызов диспетчеризуется заново — ×3 "command" = ×3.
    let c = counts();
    dispatch(&c, "command");
    dispatch(&c, "command");
    dispatch(&c, "command");
    assert_eq!((c.0.get(), c.1.get(), c.2.get(), c.3.get()), (0, 0, 3, 0));
}
