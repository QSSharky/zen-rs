// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Integration-phase LAYER 3 tests — the observer group 9 adapter
// (src/host/observer_log.rs): the Services.obs add/notify/remove
// log. The adapter SERVES recorded oracle facts as the seams the
// ports take (the shapes VERIFIED at the call sites — the
// INTEGRATION-6 lesson); these tests witness the wiring END-TO-END:
// adapter -> DONE port -> recorded/expected observable. Witness
// fixtures ride the probe/batch records (the trace-gap role — the
// layer-4 oracle comparison is the authority).

use rewritten_rust::host::observer_log::{ObserverAction, ObserverLog};
use rewritten_rust::zen::sessionstore::zen_window_sync::{init, uninit};

// --- A. THE MERGE PAIRS (the shapes per JS method) ----------------------------

#[test]
fn add_observer_subject_and_bare_merge() {
    // The MERGE by JS method: the (u64, &str) subject leg
    // (connected_callback Q1717) AND the (&str) capture-form leg
    // (init Q2097 / setup_observers / add_picker_observer Q0478 —
    // the JS `addObserver(this, topic)`) -> the SAME AddObserver
    // action; the subject rides Some vs None (the B224 bare
    // precedent).
    let log = ObserverLog::new();
    log.add_observer_seam()(5, "zen-space-gradient-update");
    log.add_observer_bare_seam()("quit-application-requested");
    assert_eq!(
        log.actions(),
        vec![
            ObserverAction::AddObserver {
                subject: Some(5),
                topic: "zen-space-gradient-update".to_owned(),
            },
            ObserverAction::AddObserver {
                subject: None,
                topic: "quit-application-requested".to_owned(),
            },
        ],
        "BOTH port shapes -> the SAME action, the subject legs differ"
    );
}

#[test]
fn notify_observers_option_and_bare_merge() {
    // The notify MERGE: the (Option<u64>, &str) leg (kill_other
    // Q0455 / notify Q0550 / update_boost / disable_all_pickers)
    // AND the (&str) capture-form leg (handle_dark_mode_change
    // Q2490 — the JS `notifyObservers(null, topic)`) -> the SAME
    // NotifyObservers action.
    let log = ObserverLog::new();
    log.notify_observers_option_seam()(None, "zen-boosts-update");
    log.notify_observers_bare_seam()("zen-theme-change");
    assert_eq!(
        log.actions(),
        vec![
            ObserverAction::NotifyObservers {
                subject: None,
                topic: "zen-boosts-update".to_owned(),
            },
            ObserverAction::NotifyObservers {
                subject: None,
                topic: "zen-theme-change".to_owned(),
            },
        ],
        "BOTH port shapes -> the SAME action (the JS null subject)"
    );
}

#[test]
fn remove_observer_subject_and_bare_merge() {
    // The remove MERGE: the (u64, &str) subject leg (uninit Q0453
    // — the self-handle rides ALL SIX topic legs probe H3,
    // did_destroy Q0662, disconnected_callback Q1718) AND the
    // (&str) capture-form leg (uninit Q2098 / on_unload Q1219 /
    // remove_picker_observer Q0479 — the B171 FINDINGS-recorded
    // alternative) -> the SAME RemoveObserver action.
    let log = ObserverLog::new();
    log.remove_observer_seam()(77, "selector-picker-picked");
    log.remove_observer_bare_seam()("quit-application-requested");
    assert_eq!(
        log.actions(),
        vec![
            ObserverAction::RemoveObserver {
                subject: Some(77),
                topic: "selector-picker-picked".to_owned(),
            },
            ObserverAction::RemoveObserver {
                subject: None,
                topic: "quit-application-requested".to_owned(),
            },
        ],
        "BOTH port shapes -> the SAME action, the subject legs differ"
    );
}

#[test]
fn notify_observers_option_subject_rides() {
    // The Option-subject domain: the subject rides AS GIVEN —
    // Some(handle) when the port carries one, None = the JS null.
    let log = ObserverLog::new();
    log.notify_observers_option_seam()(Some(9), "zen-boosts-disable-zap");
    log.notify_observers_option_seam()(None, "zen-boosts-disable-picker");
    assert_eq!(
        log.actions(),
        vec![
            ObserverAction::NotifyObservers {
                subject: Some(9),
                topic: "zen-boosts-disable-zap".to_owned(),
            },
            ObserverAction::NotifyObservers {
                subject: None,
                topic: "zen-boosts-disable-picker".to_owned(),
            },
        ],
        "the subject rides AS GIVEN"
    );
}

// --- B. THE LOG LIFECYCLE ------------------------------------------------------

#[test]
fn log_clear_resets() {
    // The reset leg (the next run starts empty).
    let log = ObserverLog::new();
    log.add_observer_bare_seam()("t");
    log.notify_observers_bare_seam()("t");
    log.remove_observer_seam()(1, "t");
    assert_eq!(log.actions().len(), 3);
    log.clear();
    assert!(log.actions().is_empty(), "the clear resets the log");
}

// --- C. THE END-TO-END COMPOSITION --------------------------------------------

#[test]
fn init_uninit_end_to_end() {
    // The END-TO-END composition (sessionstore/zen_window_sync.rs
    // :117/:146 — init Q2097 + uninit Q2098, BOTH DONE): the
    // BARE add/remove seams ride the SAME ObserverLog; the
    // observable = the GUARD legs + the OBSERVING topic sequence
    // VERBATIM («browser-window-before-show»,
    // «sessionstore-windows-restored» — the same list in the same
    // order on both legs, the probe P2 witness). FOUR legs: the
    // fresh init, the re-init GUARD, the uninit, the uninit GUARD.
    let log = ObserverLog::new();
    let mut initialized = false;

    // LEG 1 — the fresh init: the flag flips + the TWO-topic loop.
    init(&mut initialized, log.add_observer_bare_seam());
    assert!(initialized, "the flag flips TRUE");
    assert_eq!(
        log.actions(),
        vec![
            ObserverAction::AddObserver {
                subject: None,
                topic: "browser-window-before-show".to_owned(),
            },
            ObserverAction::AddObserver {
                subject: None,
                topic: "sessionstore-windows-restored".to_owned(),
            },
        ],
        "the OBSERVING topics VERBATIM in the source order"
    );

    // LEG 2 — the re-init GUARD: the flag is TRUE -> the loop is
    // SKIPPED (the JS `if (this.#initialized) return;`).
    init(&mut initialized, log.add_observer_bare_seam());
    assert_eq!(log.actions().len(), 2, "the GUARD — NO second loop");

    // LEG 3 — the uninit: the flag clears + the SAME two topics
    // come off (the JS `removeObserver(this, topic)` capture-form).
    uninit(&mut initialized, log.remove_observer_bare_seam());
    assert!(!initialized, "the flag clears FALSE");
    assert_eq!(
        log.actions(),
        vec![
            ObserverAction::AddObserver {
                subject: None,
                topic: "browser-window-before-show".to_owned(),
            },
            ObserverAction::AddObserver {
                subject: None,
                topic: "sessionstore-windows-restored".to_owned(),
            },
            ObserverAction::RemoveObserver {
                subject: None,
                topic: "browser-window-before-show".to_owned(),
            },
            ObserverAction::RemoveObserver {
                subject: None,
                topic: "sessionstore-windows-restored".to_owned(),
            },
        ],
        "the removes in the SAME topic order after the adds"
    );

    // LEG 4 — the uninit GUARD: the flag is FALSE -> no legs
    // (the JS `if (!this.#initialized) return;`).
    uninit(&mut initialized, log.remove_observer_bare_seam());
    assert_eq!(log.actions().len(), 4, "the GUARD — NO second loop");
}
