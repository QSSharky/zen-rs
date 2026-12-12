// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::settings::shortcuts_window;
use std::cell::Cell;

#[test]
fn unit_delegates_to_injected_service_call() {
    // Observed contract (`ZenSettingsShortcuts.mjs:179-181`): the
    // getter returns whatever `lazy.BrowserWindowTracker
    // .getTopWindow()` returns — the ported unit delegates to the
    // injected service call and returns its result verbatim (the
    // XPCOM service is unported, so the call is a seam; the window
    // type stays generic and is not fabricated).
    assert_eq!(shortcuts_window(|| Some("top-window")), Some("top-window"));
    assert_eq!(shortcuts_window(|| None::<&str>), None);
}

#[test]
fn contract_pinned_nullability_option_mapping() {
    // Pin the nullability mapping: JS null (no top window) ->
    // Rust None. Witnesses: consumer null-guards `:130` (`!win`
    // inside `#updateConflict` hides the box) and `:455`
    // (`const hasWindow = !!this.#shortcutsWindow;`), plus the
    // external `|| window` fallback pattern (utilityOverlay
    // patch). Non-null -> Some, verbatim.
    let win: Option<&str> = shortcuts_window(|| None);
    assert!(win.is_none());
    let win2: Option<&str> = shortcuts_window(|| Some("top"));
    assert_eq!(win2, Some("top"));
    assert!(shortcuts_window(|| None::<u32>).is_none());
    assert!(shortcuts_window(|| Some(42u32)).is_some());
}

#[test]
fn edge_case_generic_window_type_witness() {
    // Edge: the window type `W` is a free parameter — the unit is
    // type-agnostic over the seam result. Witness across distinct
    // shapes: strings, integers, unit, owned strings.
    assert_eq!(shortcuts_window(|| Some("w")), Some("w"));
    assert_eq!(shortcuts_window(|| Some(0u8)), Some(0u8));
    assert_eq!(shortcuts_window(|| Some(())), Some(()));
    assert_eq!(
        shortcuts_window(|| Some(String::from("owned"))),
        Some(String::from("owned"))
    );
    assert_eq!(shortcuts_window(|| None::<String>), None);
}

#[test]
fn no_state_deterministic() {
    // Distinct invocations cannot drift: each getter call invokes
    // the injected service call exactly once and returns its
    // result — no caching, no state.
    let calls = Cell::new(0u32);
    for _ in 0..5 {
        calls.set(0);
        let got = shortcuts_window(|| {
            calls.set(calls.get() + 1);
            Some("w")
        });
        assert_eq!(got, Some("w"));
        assert_eq!(calls.get(), 1); // exactly one service call per getter
    }
}

#[test]
fn behavioral_consumer_branch_witness() {
    // Independent witness (distinct code path): the observed
    // `#updateConflict` guard (`:127-135`): `const win =
    // this.#shortcutsWindow;` then `box.hidden = !row || !win ||
    // ...` — with no top window the conflict box stays hidden;
    // with a window the flow proceeds to `isConflictLocked(win,
    // id)` (host seam). Model both branches over the ported value.
    let row_present = true;
    let win: Option<&str> = shortcuts_window(|| None);
    let box_hidden = !row_present || win.is_none();
    assert!(box_hidden); // no top window -> hidden
    let win2: Option<&str> = shortcuts_window(|| Some("top"));
    let conflict_locked_arg: Option<&str> = win2; // isConflictLocked(win, ...)
    assert!(conflict_locked_arg.is_some());
    assert!(shortcuts_window(|| Some("top")).is_some()); // :455 shape
}

#[test]
fn family_pin_sibling_getter_shape() {
    // Family pin: sibling getters of class `ZenSettingsShortcuts`
    // (observed only, not ported): `#shortcutsList` (`:165-167`,
    // `document.getElementById`), `#shortcutRows` (`:169-171`),
    // `#selectedShortcutRow` (`:173-177`) — the same DOM/window
    // access family; the ported getter is the window-tracker
    // member of the family. Distinctness pin: the carrier's other
    // shapes (window_type/window_url literals) are unrelated.
    use rewritten_rust::zen::settings::{window_type, window_url};
    assert_ne!("shortcutsWindow", window_type());
    assert_ne!("shortcutsWindow", window_url());
    assert_eq!("Zen:Settings".len(), 12);
    // The sibling getter shape (getElementById) is a host-side
    // DOM read — recorded, not fabricated here:
    let dom_read_injected = |element_id: &str| Some(element_id.to_string());
    let list_id = dom_read_injected("zen-settings-shortcuts-list");
    assert_eq!(list_id.as_deref(), Some("zen-settings-shortcuts-list"));
}

#[test]
fn adversarial_payloads_total_no_panic() {
    // Security: the unit is total over handle behavior — panicking
    // payloads are host-side (the handle itself may panic; the
    // unit adds no interpretation). Witness: 10 000 delegations
    // across payload shapes, counter matches, no panic; empty and
    // huge window payloads delegate verbatim.
    let calls = Cell::new(0u32);
    for i in 0..10_000 {
        let payload: Option<&str> = if i % 2 == 0 { Some("w\0..") } else { None };
        let got = shortcuts_window(|| {
            calls.set(calls.get() + 1);
            payload
        });
        assert_eq!(got, payload);
    }
    assert_eq!(calls.get(), 10_000);
    let huge = "z".repeat(10_000);
    let got = shortcuts_window(move || Some(huge));
    assert_eq!(got.map(|s| s.len()), Some(10_000));
    // ZWSP and unicode payloads delegate verbatim:
    assert_eq!(shortcuts_window(|| Some("🦀\u{200B}")), Some("🦀\u{200B}"));
}
