// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Integration-phase LAYER 2 tests — adapter family 5: the LIBRARY
// seams (src/host/library.rs + the family-4 DateFacts reuse for
// media_preview). The adapters SERVE recorded oracle facts (and the
// ambient-mutable observables) as the closures the ports take; these
// tests witness the wiring END-TO-END: adapter -> DONE port ->
// recorded/expected observable. Witness pins (the B-batch probes
// recorded in the port doc-comments — the mission canon): Q1490 pure
// delegation; Q1128 set-registration (ownerDocument key + the stack
// handle); Q1130/Q1131 the `?.` OPTIONAL-CHAIN no-op on a missing
// key; BE1-BE6 both total flips + ONE update + D1; Q1491 P4 (absent
// download UNCHANGED, the length guard clears ONLY on EMPTY, update
// UNCONDITIONAL); DA6/DA7/DA8/DA10 (the little-window early return,
// the loaded gate, the update LAST); Q1104 the opaque-handle format;
// Q1451 J1-J7 (filter truthiness J5, NO-seed None leg J4, single
// part ZERO seam calls J2, LEFT-to-right fold); Q1458 S2-S6 (the
// guard answers BEFORE any seam, the NaN double-negation leg, 0.5
// passes, convert EXACTLY ONCE); b379 R1-R12 (the day/week legs,
// the >= 7 gate on the ABSOLUTE value, the second round).

use rewritten_rust::host::library::{FormatFacts, StackAction, WidgetAmbient};
use rewritten_rust::host::library_sections::DateFacts;
use rewritten_rust::zen::library::media_preview::relative_date;
use rewritten_rust::zen::library::widget::{
    attach_library, detach_library, on_created, on_download_added, on_download_batch_ended,
    on_download_changed, on_download_removed, BatchEndState, DownloadAddedState,
    DownloadRemovedState, DownloadStack, LibraryElement, LibraryWidgetNode,
};
use rewritten_rust::zen::library::zen_library_utils::{
    download_string, join_download_status, speed_text, DownloadStringArgs, SpeedTextArgs,
    SpeedTextDownload,
};

const MS_DAY: i64 = 86_400_000;

// --- A. WIDGET AMBIENT ---------------------------------------------------

#[test]
fn on_download_changed_update_delegation() {
    // Q1490 (widget.rs:83): `this.update();` — PURE delegation, the
    // counter is the observable.
    let amb = WidgetAmbient::new();
    on_download_changed(&amb.update_seam());
    assert_eq!(amb.dispatches(), 1);
}

#[test]
fn on_created_set_registers_stack() {
    // Q1128 (widget.rs:106): `set(node.ownerDocument,
    // DownloadStack(node.identity))` — the registration WRITES the
    // live table (a later get HITS) AND records the action.
    let amb = WidgetAmbient::new();
    let node = LibraryWidgetNode {
        owner_document: 5,
        identity: 9,
    };
    on_created(&amb.set_seam(), node);
    assert_eq!(
        amb.actions(),
        vec![StackAction::Set {
            key: 5,
            stack: DownloadStack(9),
        }]
    );
    assert_eq!(
        amb.get_seam()(5),
        Some(DownloadStack(9)),
        "the live-table leg (a later get HITS)"
    );
}

#[test]
fn attach_library_dispatch_on_hit() {
    // Q1130 (widget.rs:123): `stacks.get(library.ownerDocument)?
    // .attachLibrary(library)` — the HIT leg dispatches (the
    // recorded call IS the observable; the member itself is
    // host-side beyond this layer).
    let amb = WidgetAmbient::new();
    amb.record_stack(5, DownloadStack(9));
    let library = LibraryElement {
        owner_document: 5,
        identity: 7,
    };
    attach_library(&amb.get_seam(), &amb.dispatch_seam(), library);
    assert_eq!(
        amb.actions(),
        vec![StackAction::Dispatch {
            stack: DownloadStack(9),
            library,
        }]
    );
}

#[test]
fn attach_library_miss_optional_chain_noop() {
    // Q1130 the `?.` OPTIONAL-CHAIN: a missing key is a NO-OP (the
    // TRUE ambient behavior — undefined?.method() short-circuits);
    // ZERO dispatches, ZERO actions.
    let amb = WidgetAmbient::new();
    let library = LibraryElement {
        owner_document: 6,
        identity: 7,
    };
    attach_library(&amb.get_seam(), &amb.dispatch_seam(), library);
    assert!(amb.actions().is_empty(), "the miss leg is a NO-OP");
    assert_eq!(amb.get_seam()(6), None);
}

#[test]
fn detach_library_same_shape() {
    // Q1131 (widget.rs:137): the SAME shape as the attach leg (the
    // get-miss no-op + the get-hit dispatch — the action does NOT
    // distinguish attach from detach; the ORDER is the observable).
    let amb = WidgetAmbient::new();
    amb.record_stack(5, DownloadStack(9));
    let library = LibraryElement {
        owner_document: 5,
        identity: 7,
    };
    detach_library(&amb.get_seam(), &amb.dispatch_seam(), library);
    assert_eq!(amb.actions().len(), 1, "the hit leg dispatches");
    let library2 = LibraryElement {
        owner_document: 8,
        identity: 7,
    };
    detach_library(&amb.get_seam(), &amb.dispatch_seam(), library2);
    assert_eq!(amb.actions().len(), 1, "the miss leg stays a NO-OP");
}

#[test]
fn batch_ended_both_flips_update_once() {
    // BE1-BE6 (widget.rs:664): BOTH TOTAL flips (in_batch
    // true->false AND false->false; loaded false->true AND
    // true->true) + ONE update dispatch per call; D1/BE5 — the
    // incoming slot UNTOUCHED (Copy).
    let amb = WidgetAmbient::new();
    let incoming = BatchEndState {
        in_batch: true,
        loaded: false,
    };
    let out = on_download_batch_ended(incoming, &amb.update_seam());
    assert!(!out.in_batch && out.loaded, "both TOTAL flips");
    assert!(incoming.in_batch && !incoming.loaded, "D1 — untouched");
    assert_eq!(amb.dispatches(), 1, "BE6 — ONE update");
    let out2 = on_download_batch_ended(
        BatchEndState {
            in_batch: false,
            loaded: true,
        },
        &amb.update_seam(),
    );
    assert!(!out2.in_batch && out2.loaded, "idempotent legs");
    assert_eq!(amb.dispatches(), 2, "the update fires EVERY call");
}

#[test]
fn download_removed_update_unconditional_and_length_guard() {
    // Q1491 P4 (widget.rs:439): the splice removes EXACTLY ONE at
    // the found index; an ABSENT download leaves the list UNCHANGED;
    // the length guard clears #recentNewDownload ONLY when the list
    // becomes EMPTY; the update leg runs UNCONDITIONALLY.
    let amb = WidgetAmbient::new();
    let state = DownloadRemovedState {
        downloads: vec![7, 8],
        recent_new_download: true,
    };
    let out = on_download_removed(state, 7, &amb.update_seam());
    assert_eq!(out.downloads, vec![8], "the splice removes exactly one");
    assert!(out.recent_new_download, "a non-empty remainder leaves it");
    assert_eq!(amb.dispatches(), 1);
    let out2 = on_download_removed(out, 8, &amb.update_seam());
    assert!(out2.downloads.is_empty());
    assert!(!out2.recent_new_download, "the EMPTY list clears the flag");
    assert_eq!(amb.dispatches(), 2);
    let out3 = on_download_removed(out2, 99, &amb.update_seam());
    assert!(out3.downloads.is_empty(), "an ABSENT download: UNCHANGED");
    assert!(!out3.recent_new_download);
    assert_eq!(amb.dispatches(), 3, "the update leg UNCONDITIONAL");
}

#[test]
fn download_added_little_window_guard() {
    // DA early return (widget.rs:712): `if (isFromLittleWindow(download))
    // return;` — the state UNTOUCHED, ZERO update dispatches.
    let amb = WidgetAmbient::new();
    let state = DownloadAddedState {
        downloads: vec![1, 2],
        loaded: true,
        recent_new_download: false,
    };
    let out = on_download_added(state, 3, None, |id| id == 3, &amb.update_seam());
    assert_eq!(out.downloads, vec![1, 2], "the list UNCHANGED");
    assert!(!out.recent_new_download, "the flag UNTOUCHED");
    assert_eq!(amb.dispatches(), 0, "the early return skips the update");
}

#[test]
fn download_added_loaded_gate_and_order() {
    // DA6/DA7/DA8/DA10: the list op (insert_before -> position leg;
    // None/0 -> push leg), the `#loaded` gate writes
    // #recentNewDownload ONLY when loaded, the update runs LAST
    // (UNCONDITIONALLY).
    let amb = WidgetAmbient::new();
    let state = DownloadAddedState {
        downloads: vec![1, 2],
        loaded: true,
        recent_new_download: false,
    };
    let out = on_download_added(state, 3, None, |id| id == 99, &amb.update_seam());
    assert_eq!(out.downloads, vec![1, 2, 3], "the push leg");
    assert!(out.recent_new_download, "the loaded gate writes");
    assert_eq!(amb.dispatches(), 1, "the update runs");
    let out2 = on_download_added(
        DownloadAddedState {
            downloads: vec![1, 2],
            loaded: false,
            recent_new_download: false,
        },
        3,
        Some(2),
        |id| id == 99,
        &amb.update_seam(),
    );
    assert_eq!(
        out2.downloads,
        vec![1, 3, 2],
        "the insert_before position leg"
    );
    assert!(!out2.recent_new_download, "DA7 — the false gate leaves it");
    assert_eq!(amb.dispatches(), 2, "DA8 — the update UNCONDITIONAL");
    let out3 = on_download_added(
        DownloadAddedState {
            downloads: vec![1],
            loaded: false,
            recent_new_download: false,
        },
        5,
        Some(0),
        |id| id == 99,
        &amb.update_seam(),
    );
    assert_eq!(
        out3.downloads,
        vec![1, 5],
        "the Some(0) handle -> the push leg"
    );
}

// --- B. FORMAT FACTS -----------------------------------------------------

#[test]
fn download_string_format_facts() {
    // Q1104 (zen_library_utils.rs:46): the opaque handle rides as
    // its u64 (the port reads NO members); unknown -> "" (RECORDED).
    let mut facts = FormatFacts::new();
    facts.record_format_value("dl-status", Some(3), "Status text");
    facts.record_format_value("dl-x", None, "plain");
    let seam = facts.format_value_sync_seam();
    assert_eq!(
        download_string(&seam, "dl-status", Some(DownloadStringArgs(3))),
        "Status text"
    );
    assert_eq!(download_string(&seam, "dl-x", None), "plain");
    assert_eq!(
        download_string(&seam, "dl-unknown", None),
        "",
        "the miss leg"
    );
}

#[test]
fn join_download_status_separator_fold() {
    // Q1451 J-pins: the filter truthiness ("" drops — J3; the
    // whitespace SURVIVES — J5, no trim); the NO-seed reduce (the
    // all-empty -> None leg — J4); the single surviving part rides
    // AS-IS (ZERO seam calls — J2); the LEFT-to-right fold (J1).
    let mut facts = FormatFacts::new();
    facts.record_format_download_string("downloads-status-separator", "a", "b", "a-b");
    let seam = facts.format_download_string_seam();
    assert_eq!(
        join_download_status(&["a", "", "b"], &seam),
        Some("a-b".to_string()),
        "the filter drops the empty; the fold rides the separator"
    );
    assert_eq!(
        join_download_status(&["x"], &seam),
        Some("x".to_string()),
        "J2 — the single part rides AS-IS"
    );
    assert_eq!(
        join_download_status(&["", ""], &seam),
        None,
        "J4 — the NO-seed leg models the TypeError"
    );
    assert_eq!(
        join_download_status(&[" ", ""], &seam),
        Some(" ".to_string()),
        "J5 — the whitespace SURVIVES"
    );
    let miss = join_download_status(&["p", "q"], &seam);
    assert_eq!(
        miss,
        Some(String::new()),
        "the unrecorded separator -> '' (RECORDED)"
    );
}

#[test]
fn speed_text_guard_and_format() {
    // Q1458 S-pins: the guard answers BEFORE any seam runs (S2-S4 —
    // stopped/zero/NaN -> "" with ZERO convert + ZERO format calls);
    // the NaN double-negation leg (S5 — `!(speed > 0)` rides NaN
    // THROUGH the guard); the smallest positive 0.5 passes (S6); the
    // convert runs EXACTLY ONCE (S1b); the key "library-downloads-
    // speed" rides the port VERBATIM.
    let mut facts = FormatFacts::new();
    facts.record_speed_format("library-downloads-speed", Some((1024, 2)), "1 KB/s");
    let seam = facts.speed_format_value_seam();
    let stopped = SpeedTextDownload {
        stopped: true,
        speed: 100.0,
    };
    assert_eq!(
        speed_text(
            stopped,
            |s| SpeedTextArgs {
                rate: s as u64,
                unit: 0
            },
            &seam
        ),
        ""
    );
    let nan_speed = SpeedTextDownload {
        stopped: false,
        speed: f64::NAN,
    };
    assert_eq!(
        speed_text(
            nan_speed,
            |s| SpeedTextArgs {
                rate: s as u64,
                unit: 0
            },
            &seam
        ),
        "",
        "S5 — the NaN leg"
    );
    let zero = SpeedTextDownload {
        stopped: false,
        speed: 0.0,
    };
    assert_eq!(
        speed_text(
            zero,
            |s| SpeedTextArgs {
                rate: s as u64,
                unit: 0
            },
            &seam
        ),
        ""
    );
    let fast = SpeedTextDownload {
        stopped: false,
        speed: 1024.0,
    };
    assert_eq!(
        speed_text(
            fast,
            |s| SpeedTextArgs {
                rate: s as u64,
                unit: 2
            },
            &seam
        ),
        "1 KB/s",
        "the convert-once + the verbatim key"
    );
    let slow = SpeedTextDownload {
        stopped: false,
        speed: 0.5,
    };
    assert_eq!(
        speed_text(
            slow,
            |s| SpeedTextArgs {
                rate: s as u64,
                unit: 9
            },
            &seam
        ),
        "",
        "S6 — 0.5 PASSES the guard; the unrecorded pair -> '' (RECORDED)"
    );
}

// --- C. MEDIA PREVIEW (the family-4 DateFacts reuse) -----------------------

#[test]
fn relative_date_day_leg() {
    // b379 R-pins (media_preview.rs:186): days = js_round((modified
    // - now) / MS_PER_DAY); |days| < 7 -> the DAY leg — the seam
    // gets the NEGATIVE day count and the VERBATIM "day" unit; the
    // port returns the seam output AS-IS (NO upper-casing — the
    // format_day F-leg DIFFERENTIAL).
    let mut facts = DateFacts::new();
    facts.record_relative_day_format(-3.0, "day", "three days ago");
    let now = 1_000_000_000_000;
    let modified = now - 3 * MS_DAY;
    let out = relative_date(modified, now, &facts.relative_day_format_seam());
    assert_eq!(out, "three days ago");
}

#[test]
fn relative_date_week_legs() {
    // R7/R10/R11: the >= 7 gate on the ABSOLUTE value (FUTURE dates
    // beyond a week take the week leg too — R7); the week leg
    // rounds a SECOND time (Math.round(days/7): -10 -> -1 — R10;
    // the +8 future -> 1).
    let mut facts = DateFacts::new();
    facts.record_relative_day_format(-1.0, "week", "one week ago");
    facts.record_relative_day_format(1.0, "week", "in a week");
    let now = 1_000_000_000_000;
    let past = relative_date(now - 10 * MS_DAY, now, &facts.relative_day_format_seam());
    assert_eq!(past, "one week ago", "R10 — -10 days -> -1 week");
    let future = relative_date(now + 8 * MS_DAY, now, &facts.relative_day_format_seam());
    assert_eq!(future, "in a week", "R7 — the +8 future week leg");
    // The boundary: |days| == 7 takes the week leg (>= 7).
    let edge = relative_date(now - 7 * MS_DAY, now, &facts.relative_day_format_seam());
    assert_eq!(edge, "one week ago", "the >= 7 gate on the ABSOLUTE value");
}
