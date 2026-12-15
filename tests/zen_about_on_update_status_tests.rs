// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;

// Clean-room port of `onUpdateStatus(updateStatus, ...args)` (Q0415).
// Original `src/zen/about/zen-about.js:267-376`: #lastStatus set before the
// switch (:269); 15 STATUS cases (:271-370) each mapping onto #show(state,
// options) + a NO_UPDATER/default fall-through hiding the section (:371-374).
// STATUS constants are host values (:268 lazy.AppUpdater). The CHECKING case
// arms the #checkingDelay promise (kCheckingMinDisplayMs = 1500, :23/:278-280);
// NO_UPDATES_FOUND registers a .then guard reading the fire-time #lastStatus
// (:284-291). Consumers: the updater listener :190-191 (spread) and the
// restart paths :245/:257 (no args).
use rewritten_rust::zen::about::{
    on_update_status, UpdateAction, UpdateRow, UpdateStatusIds, UpdateTextArgs,
    CHECKING_MIN_DISPLAY_MS,
};

#[derive(Clone, Debug, PartialEq)]
struct RowCall {
    state: String,
    text_id: Option<String>,
    text_args: String,
    button_id: Option<String>,
    action: Option<String>,
    primary: bool,
}

struct Wiring {
    log: Rc<RefCell<Vec<String>>>,
    rows: Rc<RefCell<Vec<RowCall>>>,
    version_calls: Rc<Cell<usize>>,
    transfer_calls: Rc<RefCell<Vec<(i64, Option<i64>)>>>,
    delay_ms: Rc<Cell<Option<u64>>>,
    deferred: Rc<RefCell<Vec<Box<dyn FnOnce(Option<u32>)>>>>,
    hidden: Rc<RefCell<Vec<String>>>,
    last_status: Option<u32>,
}

fn host_ids() -> UpdateStatusIds {
    // Arbitrary host-side numbers: the port must compare against the
    // constants it is given, never hard-coded values (:268).
    UpdateStatusIds {
        never_checked: 31,
        checking: 32,
        no_updates_found: 33,
        download_and_install: 34,
        downloading: 35,
        staging: 36,
        ready_for_restart: 37,
        download_failed: 38,
        checking_failed: 39,
        internal_error: 40,
        manual_update: 41,
        unsupported_system: 42,
        update_disabled_by_policy: 43,
        other_instance_handling_updates: 44,
        no_updater: 45,
    }
}

fn describe_action(action: &UpdateAction) -> String {
    match action {
        UpdateAction::CheckForUpdates => "check".to_string(),
        UpdateAction::StartDownload => "download".to_string(),
        UpdateAction::OpenManualUpdateUrl => "manual-url".to_string(),
        UpdateAction::RestartToUpdate => "restart".to_string(),
        UpdateAction::OpenDetailsUrl(url) => {
            format!("details:{}", url.as_deref().unwrap_or("<null>"))
        }
    }
}

fn describe_args(args: &UpdateTextArgs) -> String {
    match args {
        UpdateTextArgs::None => "{}".to_string(),
        UpdateTextArgs::Version(value) => format!("version:{value}"),
        UpdateTextArgs::Transfer(value) => format!("transfer:{value}"),
    }
}

#[allow(clippy::too_many_arguments)]
fn run(
    status: u32,
    args: &[i64],
    ids: &UpdateStatusIds,
    preset_delay: Option<u64>,
    patch_size: Option<i64>,
    details_url: Option<String>,
    transfer_value: &str,
    version_value: &str,
) -> Wiring {
    let mut w = Wiring {
        log: Rc::new(RefCell::new(Vec::<String>::new())),
        rows: Rc::new(RefCell::new(Vec::<RowCall>::new())),
        version_calls: Rc::new(Cell::new(0)),
        transfer_calls: Rc::new(RefCell::new(Vec::new())),
        delay_ms: Rc::new(Cell::new(None)),
        deferred: Rc::new(RefCell::new(Vec::new())),
        hidden: Rc::new(RefCell::new(Vec::new())),
        last_status: None,
    };
    // Per-closure clones: Rc is not Copy (B069/B070/B075/B076 lessons).
    let (log, rows, version_calls, transfer_calls, delay_ms, deferred, hidden) = (
        w.log.clone(),
        w.rows.clone(),
        w.version_calls.clone(),
        w.transfer_calls.clone(),
        w.delay_ms.clone(),
        w.deferred.clone(),
        w.hidden.clone(),
    );
    let show_log = log.clone();
    let version_log = log.clone();
    let transfer_log = log.clone();
    let delay_log = log.clone();
    let resolve_log = log.clone();
    let hide_log = log.clone();
    let mut last_status: Option<u32> = None;
    let mut checking_delay: Option<u64> = preset_delay;
    on_update_status(
        status,
        *ids,
        args,
        &mut last_status,
        &mut checking_delay,
        patch_size,
        details_url,
        move || {
            version_calls.set(version_calls.get() + 1);
            version_log.borrow_mut().push("version".to_string());
            version_value.to_string()
        },
        move |progress: i64, max: Option<i64>| {
            transfer_calls.borrow_mut().push((progress, max));
            transfer_log
                .borrow_mut()
                .push(format!("transfer:{progress}:{max:?}"));
            transfer_value.to_string()
        },
        move |ms: u64| {
            delay_ms.set(Some(ms));
            delay_log.borrow_mut().push(format!("delay:{ms}"));
            ms
        },
        move |delay: &mut u64, callback: Box<dyn FnOnce(Option<u32>)>| {
            resolve_log.borrow_mut().push(format!("resolve:{delay}"));
            deferred.borrow_mut().push(callback);
        },
        move |state: &str, row: UpdateRow<'_>| {
            rows.borrow_mut().push(RowCall {
                state: state.to_string(),
                text_id: row.text_id.map(str::to_string),
                text_args: describe_args(&row.text_args),
                button_id: row.button_id.map(str::to_string),
                action: row.action.as_ref().map(describe_action),
                primary: row.primary,
            });
            show_log.borrow_mut().push(format!("show:{state}"));
        },
        move |id: &str| {
            hidden.borrow_mut().push(id.to_string());
            hide_log.borrow_mut().push(format!("hide:{id}"));
        },
    );
    w.last_status = last_status;
    w
}

fn fire_deferred(w: &Wiring, value: Option<u32>) -> usize {
    // Fire every registered continuation with the fire-time #lastStatus.
    let mut taken = Vec::new();
    std::mem::swap(&mut taken, &mut w.deferred.borrow_mut());
    let count = taken.len();
    for callback in taken {
        callback(value);
    }
    count
}

fn reference_row(
    status: u32,
    ids: &UpdateStatusIds,
    version: &str,
    transfer: &str,
    details_url: &Option<String>,
) -> Option<RowCall> {
    // Independent reference re-derived from the original literals
    // (:271-374) — not a copy of the port's structure.
    let row = |state: &str,
               text_id: Option<&str>,
               text_args: &str,
               button_id: Option<&str>,
               action: Option<String>,
               primary: bool| RowCall {
        state: state.to_string(),
        text_id: text_id.map(str::to_string),
        text_args: text_args.to_string(),
        button_id: button_id.map(str::to_string),
        action,
        primary,
    };
    if status == ids.never_checked {
        Some(row(
            "never-checked",
            None,
            "{}",
            Some("zen-about-update-check"),
            Some("check".to_string()),
            false,
        ))
    } else if status == ids.checking {
        Some(row(
            "checking",
            Some("zen-about-update-checking"),
            "{}",
            None,
            None,
            false,
        ))
    } else if status == ids.download_and_install {
        Some(row(
            "available",
            Some("zen-about-update-available"),
            &format!("version:{version}"),
            Some("zen-about-update-download"),
            Some("download".to_string()),
            true,
        ))
    } else if status == ids.downloading {
        Some(row(
            "downloading",
            Some("zen-about-update-downloading"),
            &format!("transfer:{transfer}"),
            None,
            None,
            false,
        ))
    } else if status == ids.staging {
        Some(row(
            "applying",
            Some("zen-about-update-applying"),
            "{}",
            None,
            None,
            false,
        ))
    } else if status == ids.ready_for_restart {
        Some(row(
            "ready",
            Some("zen-about-update-ready"),
            "{}",
            Some("zen-about-update-restart"),
            Some("restart".to_string()),
            true,
        ))
    } else if status == ids.download_failed {
        Some(row(
            "failed",
            Some("zen-about-update-download-failed"),
            "{}",
            Some("zen-about-update-download-manually"),
            Some("manual-url".to_string()),
            false,
        ))
    } else if status == ids.checking_failed {
        Some(row(
            "failed",
            Some("zen-about-update-checking-failed"),
            "{}",
            Some("zen-about-update-try-again"),
            Some("check".to_string()),
            false,
        ))
    } else if status == ids.internal_error {
        Some(row(
            "failed",
            Some("zen-about-update-internal-error"),
            "{}",
            Some("zen-about-update-download-manually"),
            Some("manual-url".to_string()),
            false,
        ))
    } else if status == ids.manual_update {
        Some(row(
            "available",
            Some("zen-about-update-manual"),
            "{}",
            Some("zen-about-update-download-manually"),
            Some("manual-url".to_string()),
            true,
        ))
    } else if status == ids.unsupported_system {
        let button = match details_url.as_deref() {
            Some(value) if !value.is_empty() => Some("zen-about-update-learn-more"),
            _ => None,
        };
        Some(row(
            "blocked",
            Some("zen-about-update-unsupported"),
            "{}",
            button,
            Some(describe_action(&UpdateAction::OpenDetailsUrl(
                details_url.clone(),
            ))),
            false,
        ))
    } else if status == ids.update_disabled_by_policy {
        Some(row(
            "blocked",
            Some("zen-about-update-policy-disabled"),
            "{}",
            None,
            None,
            false,
        ))
    } else if status == ids.other_instance_handling_updates {
        Some(row(
            "blocked",
            Some("zen-about-update-other-instance"),
            "{}",
            None,
            None,
            false,
        ))
    } else {
        // NO_UPDATER + default (:371-374): no row, the section hides.
        None
    }
}

#[test]
fn unit_branch_matrix_vs_reference() {
    // Every status (plus one unknown) maps onto the reference row; the
    // side effects fire only in their own case (delay: CHECKING; resolve:
    // NO_UPDATES_FOUND; transfer: DOWNLOADING; version: DOWNLOAD_AND_INSTALL).
    let ids = host_ids();
    let statuses = [
        ids.never_checked,
        ids.checking,
        ids.no_updates_found,
        ids.download_and_install,
        ids.downloading,
        ids.staging,
        ids.ready_for_restart,
        ids.download_failed,
        ids.checking_failed,
        ids.internal_error,
        ids.manual_update,
        ids.unsupported_system,
        ids.update_disabled_by_policy,
        ids.other_instance_handling_updates,
        ids.no_updater,
        999,
    ];
    for status in statuses {
        let preset = if status == ids.no_updates_found {
            Some(1500)
        } else {
            None
        };
        let w = run(status, &[7, 9], &ids, preset, Some(42), None, "T", "V");
        assert_eq!(w.last_status, Some(status), "status {status}");
        let expected = reference_row(status, &ids, "V", "T", &None);
        let rows = w.rows.borrow();
        if status == ids.no_updates_found {
            // The row appears only at fire time (test 2 covers it).
            assert!(rows.is_empty(), "status {status}");
            assert!(w.hidden.borrow().is_empty());
        } else if let Some(row) = expected {
            assert_eq!(rows.len(), 1, "status {status}");
            assert_eq!(&rows[0], &row, "status {status}");
        } else {
            assert!(rows.is_empty(), "status {status}");
            assert_eq!(*w.hidden.borrow(), vec!["zen-about-update".to_string()]);
        }
        assert_eq!(
            w.delay_ms.get(),
            if status == ids.checking {
                Some(1500)
            } else {
                None
            }
        );
        assert_eq!(
            w.deferred.borrow().len(),
            if status == ids.no_updates_found { 1 } else { 0 }
        );
        assert_eq!(
            w.transfer_calls.borrow().len(),
            if status == ids.downloading { 1 } else { 0 }
        );
        assert_eq!(
            w.version_calls.get(),
            if status == ids.download_and_install {
                1
            } else {
                0
            }
        );
    }
}

#[test]
fn unit_checking_delay_and_deferred_guard() {
    // :277-282 CHECKING: the delay arms with the 1500 ms constant, then the
    // row. :283-292 NO_UPDATES_FOUND: the continuation fires LATER — the
    // guard compares the fire-time value; only a match shows up-to-date.
    let ids = host_ids();
    let checking = run(ids.checking, &[], &ids, None, None, None, "T", "V");
    assert_eq!(checking.delay_ms.get(), Some(CHECKING_MIN_DISPLAY_MS));
    assert_eq!(CHECKING_MIN_DISPLAY_MS, 1500);
    assert_eq!(checking.log.borrow()[0], "delay:1500");
    assert_eq!(checking.log.borrow()[1], "show:checking");
    // A null #checkingDelay throws in JS (:284 null.then) — modelled panic.
    let caught_bare = catch_unwind(AssertUnwindSafe(|| {
        let ids = host_ids();
        run(ids.no_updates_found, &[], &ids, None, None, None, "T", "V")
    }));
    assert!(caught_bare.is_err(), "null #checkingDelay must throw");
    // Registered continuation: rows stay empty until a fire.
    let w = run(
        ids.no_updates_found,
        &[],
        &ids,
        Some(1500),
        None,
        None,
        "T",
        "V",
    );
    assert_eq!(w.log.borrow()[0], "resolve:1500");
    assert!(w.rows.borrow().is_empty());
    assert_eq!(fire_deferred(&w, Some(12345)), 1);
    assert!(w.rows.borrow().is_empty(), "a stale value must not show");
    assert_eq!(fire_deferred(&w, None), 0);
    let w2 = run(
        ids.no_updates_found,
        &[],
        &ids,
        Some(7),
        None,
        None,
        "T",
        "V",
    );
    assert_eq!(w2.log.borrow()[0], "resolve:7");
    assert_eq!(fire_deferred(&w2, Some(ids.no_updates_found)), 1);
    let rows = w2.rows.borrow();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].state, "up-to-date");
    assert_eq!(
        rows[0].text_id.as_deref(),
        Some("zen-about-update-up-to-date")
    );
    assert_eq!(rows[0].text_args, "{}");
    assert!(rows[0].button_id.is_none());
    assert!(rows[0].action.is_none());
    assert!(!rows[0].primary);
}

#[test]
fn contract_pinned_literals_and_order() {
    // Pinned: every literal verbatim — the states, textIds, buttonIds, the
    // hidden-section id; the order delay->show (CHECKING) and the eager
    // value seams before their rows; the action mapping table; the primary
    // flags; detailsURL truthiness ("" is falsy -> null buttonId, but the
    // action still carries the URL).
    let ids = host_ids();
    let never = run(ids.never_checked, &[], &ids, None, None, None, "T", "V");
    let rows = never.rows.borrow();
    assert_eq!(rows[0].text_id, None, ":272 has no textId");
    assert_eq!(rows[0].button_id.as_deref(), Some("zen-about-update-check"));
    let details_empty = run(
        ids.unsupported_system,
        &[],
        &ids,
        None,
        None,
        Some(String::new()),
        "T",
        "V",
    );
    let rows = details_empty.rows.borrow();
    assert_eq!(rows[0].button_id, None, "empty URL is falsy (:360)");
    assert_eq!(rows[0].action.as_deref(), Some("details:"));
    let details_none = run(
        ids.unsupported_system,
        &[],
        &ids,
        None,
        None,
        None,
        "T",
        "V",
    );
    assert_eq!(details_none.rows.borrow()[0].button_id, None);
    assert_eq!(
        details_none.rows.borrow()[0].action.as_deref(),
        Some("details:<null>")
    );
    let details_url = run(
        ids.unsupported_system,
        &[],
        &ids,
        None,
        None,
        Some("https://example.test/u".to_string()),
        "T",
        "V",
    );
    let rows = details_url.rows.borrow();
    assert_eq!(
        rows[0].button_id.as_deref(),
        Some("zen-about-update-learn-more")
    );
    assert_eq!(
        rows[0].action.as_deref(),
        Some("details:https://example.test/u")
    );
    // Order: the eager seams fire before their show rows.
    let downloading = run(ids.downloading, &[3, 5], &ids, None, None, None, "TB", "V");
    assert_eq!(
        *downloading.log.borrow(),
        vec![
            "transfer:3:Some(5)".to_string(),
            "show:downloading".to_string()
        ]
    );
    let manual = run(ids.manual_update, &[], &ids, None, None, None, "T", "V");
    assert_eq!(manual.rows.borrow()[0].primary, true, ":353");
    let ready = run(ids.ready_for_restart, &[], &ids, None, None, None, "T", "V");
    assert_eq!(ready.rows.borrow()[0].primary, true, ":324");
    let install = run(
        ids.download_and_install,
        &[],
        &ids,
        None,
        None,
        None,
        "T",
        "V",
    );
    assert_eq!(install.rows.borrow()[0].primary, true, ":299");
    let staging = run(ids.staging, &[], &ids, None, None, None, "T", "V");
    assert_eq!(staging.rows.borrow()[0].primary, false);
}

#[test]
fn edge_case_domain_vs_reference() {
    // Domain: DOWNLOADING arg shapes (empty -> 0/patch??-1; one arg -> max
    // None quirk; extremes), unknown statuses -> hidden section, and every
    // status vs the independent reference.
    let ids = host_ids();
    let patch_shapes: Vec<Option<i64>> = vec![None, Some(0), Some(-7), Some(i64::MAX)];
    let arg_shapes: Vec<Vec<i64>> = vec![
        vec![],
        vec![5],
        vec![5, 10],
        vec![0, 0],
        vec![i64::MIN, i64::MAX],
        vec![-1],
    ];
    for patch in &patch_shapes {
        for args in &arg_shapes {
            let w = run(ids.downloading, args, &ids, None, *patch, None, "T", "V");
            let expected_progress = if args.is_empty() { 0 } else { args[0] };
            let expected_max = if args.is_empty() {
                Some(patch.unwrap_or(-1))
            } else {
                args.get(1).copied()
            };
            assert_eq!(
                *w.transfer_calls.borrow(),
                vec![(expected_progress, expected_max)],
                "args {args:?} patch {patch:?}"
            );
            assert_eq!(w.rows.borrow()[0].text_args, "transfer:T");
        }
    }
    for status in [0u32, 30, 46, 999, u32::MAX] {
        let w = run(status, &[], &ids, None, None, None, "T", "V");
        assert!(w.rows.borrow().is_empty(), "status {status}");
        assert_eq!(*w.hidden.borrow(), vec!["zen-about-update".to_string()]);
        assert_eq!(w.last_status, Some(status));
    }
    for status in [
        ids.never_checked,
        ids.download_and_install,
        ids.downloading,
        ids.ready_for_restart,
        ids.manual_update,
        ids.unsupported_system,
    ] {
        let w = run(
            status,
            &[],
            &ids,
            None,
            Some(3),
            Some("u".to_string()),
            "T",
            "V",
        );
        let expected = reference_row(status, &ids, "V", "T", &Some("u".to_string()));
        let rows = w.rows.borrow();
        match expected {
            Some(row) => assert_eq!(rows.as_slice(), &[row]),
            None => assert!(rows.is_empty()),
        }
    }
}

#[test]
fn no_state_deterministic() {
    // The method keeps no state of its own: 50 independent runs per status
    // give identical rows and side-effect counts every time.
    let ids = host_ids();
    for _ in 0..50 {
        let a = run(ids.never_checked, &[], &ids, None, None, None, "T", "V");
        let b = run(ids.ready_for_restart, &[], &ids, None, None, None, "T", "V");
        let c = run(999, &[], &ids, None, None, None, "T", "V");
        assert_eq!(a.rows.borrow().len(), 1);
        assert_eq!(b.rows.borrow().len(), 1);
        assert_eq!(c.rows.borrow().len(), 0);
        assert_eq!(c.hidden.borrow().len(), 1);
        assert_eq!(a.last_status, Some(ids.never_checked));
        assert_eq!(b.last_status, Some(ids.ready_for_restart));
    }
}

#[test]
fn behavioral_family_witness() {
    // Action mapping witness (:274/:298/:323/:331/:338/:345/:352/:361):
    // CheckForUpdates <-> check_for_updates family; StartDownload <->
    // start_download; OpenManualUpdateUrl <-> manual_update_url (B072,
    // lazy — inside the action) + open_link; RestartToUpdate <->
    // restart_to_update (B075 — the :323 cycle resolved); OpenDetailsUrl
    // carries the eager :357 URL. The deferred row shows only at fire time.
    let ids = host_ids();
    let mapping = [
        (ids.never_checked, "check"),
        (ids.download_and_install, "download"),
        (ids.ready_for_restart, "restart"),
        (ids.download_failed, "manual-url"),
        (ids.checking_failed, "check"),
        (ids.internal_error, "manual-url"),
        (ids.manual_update, "manual-url"),
    ];
    for (status, expected) in mapping {
        let w = run(status, &[], &ids, None, None, None, "T", "V");
        assert_eq!(w.rows.borrow()[0].action.as_deref(), Some(expected));
    }
    let details = run(
        ids.unsupported_system,
        &[],
        &ids,
        None,
        None,
        Some("https://d.test".to_string()),
        "T",
        "V",
    );
    assert_eq!(
        details.rows.borrow()[0].action.as_deref(),
        Some("details:https://d.test")
    );
    // Eager vs lazy: version/transfer are evaluated during the call; the
    // up-to-date row appears only when the continuation fires.
    let w = run(
        ids.no_updates_found,
        &[],
        &ids,
        Some(1500),
        None,
        None,
        "T",
        "V",
    );
    assert!(w.rows.borrow().is_empty());
    fire_deferred(&w, Some(ids.no_updates_found));
    assert_eq!(w.rows.borrow().len(), 1);
    // The manualUpdateURL action stays opaque — the host evaluates the
    // getter at fire time (the port never calls a URL seam here).
    let manual = run(ids.manual_update, &[], &ids, None, None, None, "T", "V");
    assert!(manual.log.borrow().iter().all(|entry| entry != "version"));
}

#[test]
fn adversarial_panics_and_duplicates() {
    // A null #checkingDelay propagates (TypeError :284); duplicate STATUS
    // constants resolve by case order (:271 before :283, :302 before :316);
    // a throwing seam propagates — the original has no try/catch (:267-376).
    let caught_null = catch_unwind(AssertUnwindSafe(|| {
        let ids = host_ids();
        run(ids.no_updates_found, &[], &ids, None, None, None, "T", "V")
    }));
    assert!(caught_null.is_err(), "null #checkingDelay must throw");
    let mut dup = host_ids();
    dup.no_updates_found = dup.never_checked;
    let w = run(dup.never_checked, &[], &dup, None, None, None, "T", "V");
    assert_eq!(
        w.rows.borrow()[0].state,
        "never-checked",
        "the earlier case wins (:271 before :283)"
    );
    let mut dup2 = host_ids();
    dup2.staging = dup2.downloading;
    let w2 = run(dup2.downloading, &[1, 2], &dup2, None, None, None, "T", "V");
    assert_eq!(w2.rows.borrow()[0].state, "downloading", ":302 before :316");
    let throwing_transfer = |_: i64, _: Option<i64>| -> String {
        panic!("getTransferTotal threw");
    };
    let caught = catch_unwind(AssertUnwindSafe(move || {
        let ids = host_ids();
        let mut last: Option<u32> = None;
        let mut delay: Option<u64> = None;
        on_update_status(
            ids.downloading,
            ids,
            &[1, 2],
            &mut last,
            &mut delay,
            None,
            None,
            || String::new(),
            throwing_transfer,
            |ms: u64| ms,
            |_, _| {},
            |_, _| {},
            |_| {},
        );
    }));
    assert!(caught.is_err());
    let throwing_version = || -> String {
        panic!("updateVersion threw");
    };
    let caught2 = catch_unwind(AssertUnwindSafe(move || {
        let ids = host_ids();
        let mut last: Option<u32> = None;
        let mut delay: Option<u64> = None;
        on_update_status(
            ids.download_and_install,
            ids,
            &[],
            &mut last,
            &mut delay,
            None,
            None,
            throwing_version,
            |_, _| String::new(),
            |ms: u64| ms,
            |_, _| {},
            |_, _| {},
            |_| {},
        );
    }));
    assert!(caught2.is_err());
}

// ---------------------------------------------------------------------------
// RETRO (P4, GOAL §3 step 3): per-branch unit tests — one `branch_<case>` per
// `match update_status` arm (:539-756, 14 named arms + default). The matrix
// test above checks every status inside one loop; these isolate each arm for
// failure-localisation and explicit per-branch coverage (size 110 > 20).
// Each asserts the row against the independent `reference_row` plus the side
// effects that belong to that arm alone.
// ---------------------------------------------------------------------------

#[test]
fn branch_never_checked() {
    let ids = host_ids();
    let w = run(
        ids.never_checked,
        &[7, 9],
        &ids,
        None,
        Some(42),
        None,
        "T",
        "V",
    );
    assert_eq!(w.last_status, Some(ids.never_checked));
    let rows = w.rows.borrow();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        &rows[0],
        &reference_row(ids.never_checked, &ids, "V", "T", &None).expect("branch row")
    );
    assert_eq!(rows[0].state, "never-checked");
    assert_eq!(rows[0].text_id, None, "button-only row, text hidden");
    assert_eq!(rows[0].button_id.as_deref(), Some("zen-about-update-check"));
    assert_eq!(w.delay_ms.get(), None);
    assert_eq!(w.deferred.borrow().len(), 0);
    assert_eq!(w.transfer_calls.borrow().len(), 0);
    assert_eq!(w.version_calls.get(), 0);
    assert!(w.hidden.borrow().is_empty());
}

#[test]
fn branch_checking() {
    let ids = host_ids();
    let w = run(ids.checking, &[7, 9], &ids, None, Some(42), None, "T", "V");
    assert_eq!(w.last_status, Some(ids.checking));
    let rows = w.rows.borrow();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        &rows[0],
        &reference_row(ids.checking, &ids, "V", "T", &None).expect("branch row")
    );
    assert_eq!(rows[0].state, "checking");
    assert_eq!(rows[0].button_id, None, "text-only row, no button");
    assert_eq!(
        w.delay_ms.get(),
        Some(CHECKING_MIN_DISPLAY_MS),
        "the minimum-display delay fires first (:284)"
    );
    assert_eq!(w.deferred.borrow().len(), 0);
    assert_eq!(w.transfer_calls.borrow().len(), 0);
    assert_eq!(w.version_calls.get(), 0);
}

#[test]
fn branch_no_updates_found_defers_row() {
    let ids = host_ids();
    // A non-null #checkingDelay is required (:284 reads it); the row appears
    // only when the deferred continuation fires (covered by the delay test).
    let w = run(
        ids.no_updates_found,
        &[7, 9],
        &ids,
        Some(1500),
        Some(42),
        None,
        "T",
        "V",
    );
    assert_eq!(w.last_status, Some(ids.no_updates_found));
    assert!(
        w.rows.borrow().is_empty(),
        "the row is deferred, not shown now"
    );
    assert_eq!(w.deferred.borrow().len(), 1, "one continuation registered");
    assert_eq!(w.delay_ms.get(), None, "make_delay is NOT called here");
    assert_eq!(w.transfer_calls.borrow().len(), 0);
    assert_eq!(w.version_calls.get(), 0);
    assert!(w.hidden.borrow().is_empty());
}

#[test]
fn branch_download_and_install_evaluates_version() {
    let ids = host_ids();
    let w = run(
        ids.download_and_install,
        &[7, 9],
        &ids,
        None,
        Some(42),
        None,
        "T",
        "V",
    );
    assert_eq!(w.last_status, Some(ids.download_and_install));
    let rows = w.rows.borrow();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        &rows[0],
        &reference_row(ids.download_and_install, &ids, "V", "T", &None).expect("branch row")
    );
    assert_eq!(rows[0].state, "available");
    assert_eq!(rows[0].text_args, "version:V", "version arg at show time");
    assert_eq!(
        rows[0].button_id.as_deref(),
        Some("zen-about-update-download")
    );
    assert_eq!(rows[0].primary, true);
    assert_eq!(w.version_calls.get(), 1, "getUpdateVersion called once");
    assert_eq!(w.delay_ms.get(), None);
    assert_eq!(w.deferred.borrow().len(), 0);
    assert_eq!(w.transfer_calls.borrow().len(), 0);
}

#[test]
fn branch_downloading_evaluates_transfer() {
    let ids = host_ids();
    let w = run(
        ids.downloading,
        &[7, 9],
        &ids,
        None,
        Some(42),
        None,
        "T",
        "V",
    );
    assert_eq!(w.last_status, Some(ids.downloading));
    let rows = w.rows.borrow();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        &rows[0],
        &reference_row(ids.downloading, &ids, "V", "T", &None).expect("branch row")
    );
    assert_eq!(rows[0].state, "downloading");
    assert_eq!(rows[0].text_args, "transfer:T");
    assert_eq!(rows[0].button_id, None);
    assert_eq!(
        w.transfer_calls.borrow().len(),
        1,
        "getTransferTotal called once"
    );
    assert_eq!(
        w.transfer_calls.borrow()[0],
        (7, Some(9)),
        "rest-args progress/max"
    );
    assert_eq!(w.delay_ms.get(), None);
    assert_eq!(w.deferred.borrow().len(), 0);
    assert_eq!(w.version_calls.get(), 0);
}

#[test]
fn branch_staging() {
    let ids = host_ids();
    let w = run(ids.staging, &[7, 9], &ids, None, Some(42), None, "T", "V");
    assert_eq!(w.last_status, Some(ids.staging));
    let rows = w.rows.borrow();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        &rows[0],
        &reference_row(ids.staging, &ids, "V", "T", &None).expect("branch row")
    );
    assert_eq!(rows[0].state, "applying");
    assert_eq!(rows[0].button_id, None);
    assert_eq!(w.delay_ms.get(), None);
    assert_eq!(w.deferred.borrow().len(), 0);
    assert_eq!(w.transfer_calls.borrow().len(), 0);
    assert_eq!(w.version_calls.get(), 0);
}

#[test]
fn branch_ready_for_restart() {
    let ids = host_ids();
    let w = run(
        ids.ready_for_restart,
        &[7, 9],
        &ids,
        None,
        Some(42),
        None,
        "T",
        "V",
    );
    assert_eq!(w.last_status, Some(ids.ready_for_restart));
    let rows = w.rows.borrow();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        &rows[0],
        &reference_row(ids.ready_for_restart, &ids, "V", "T", &None).expect("branch row")
    );
    assert_eq!(rows[0].state, "ready");
    assert_eq!(
        rows[0].button_id.as_deref(),
        Some("zen-about-update-restart")
    );
    assert_eq!(rows[0].primary, true);
    assert_eq!(w.delay_ms.get(), None);
    assert_eq!(w.deferred.borrow().len(), 0);
    assert_eq!(w.transfer_calls.borrow().len(), 0);
    assert_eq!(w.version_calls.get(), 0);
}

#[test]
fn branch_download_failed() {
    let ids = host_ids();
    let w = run(
        ids.download_failed,
        &[7, 9],
        &ids,
        None,
        Some(42),
        None,
        "T",
        "V",
    );
    assert_eq!(w.last_status, Some(ids.download_failed));
    let rows = w.rows.borrow();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        &rows[0],
        &reference_row(ids.download_failed, &ids, "V", "T", &None).expect("branch row")
    );
    assert_eq!(rows[0].state, "failed");
    assert_eq!(
        rows[0].text_id.as_deref(),
        Some("zen-about-update-download-failed")
    );
    assert_eq!(
        rows[0].button_id.as_deref(),
        Some("zen-about-update-download-manually")
    );
    assert_eq!(w.delay_ms.get(), None);
    assert_eq!(w.deferred.borrow().len(), 0);
    assert_eq!(w.transfer_calls.borrow().len(), 0);
    assert_eq!(w.version_calls.get(), 0);
}

#[test]
fn branch_checking_failed() {
    let ids = host_ids();
    let w = run(
        ids.checking_failed,
        &[7, 9],
        &ids,
        None,
        Some(42),
        None,
        "T",
        "V",
    );
    assert_eq!(w.last_status, Some(ids.checking_failed));
    let rows = w.rows.borrow();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        &rows[0],
        &reference_row(ids.checking_failed, &ids, "V", "T", &None).expect("branch row")
    );
    assert_eq!(rows[0].state, "failed");
    assert_eq!(
        rows[0].text_id.as_deref(),
        Some("zen-about-update-checking-failed")
    );
    assert_eq!(
        rows[0].button_id.as_deref(),
        Some("zen-about-update-try-again")
    );
    assert_eq!(w.delay_ms.get(), None);
    assert_eq!(w.deferred.borrow().len(), 0);
    assert_eq!(w.transfer_calls.borrow().len(), 0);
    assert_eq!(w.version_calls.get(), 0);
}

#[test]
fn branch_internal_error() {
    let ids = host_ids();
    let w = run(
        ids.internal_error,
        &[7, 9],
        &ids,
        None,
        Some(42),
        None,
        "T",
        "V",
    );
    assert_eq!(w.last_status, Some(ids.internal_error));
    let rows = w.rows.borrow();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        &rows[0],
        &reference_row(ids.internal_error, &ids, "V", "T", &None).expect("branch row")
    );
    assert_eq!(rows[0].state, "failed");
    assert_eq!(
        rows[0].text_id.as_deref(),
        Some("zen-about-update-internal-error")
    );
    assert_eq!(
        rows[0].button_id.as_deref(),
        Some("zen-about-update-download-manually")
    );
    assert_eq!(w.delay_ms.get(), None);
    assert_eq!(w.deferred.borrow().len(), 0);
    assert_eq!(w.transfer_calls.borrow().len(), 0);
    assert_eq!(w.version_calls.get(), 0);
}

#[test]
fn branch_manual_update() {
    let ids = host_ids();
    let w = run(
        ids.manual_update,
        &[7, 9],
        &ids,
        None,
        Some(42),
        None,
        "T",
        "V",
    );
    assert_eq!(w.last_status, Some(ids.manual_update));
    let rows = w.rows.borrow();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        &rows[0],
        &reference_row(ids.manual_update, &ids, "V", "T", &None).expect("branch row")
    );
    assert_eq!(rows[0].state, "available");
    assert_eq!(rows[0].text_id.as_deref(), Some("zen-about-update-manual"));
    assert_eq!(rows[0].primary, true);
    assert_eq!(w.delay_ms.get(), None);
    assert_eq!(w.deferred.borrow().len(), 0);
    assert_eq!(w.transfer_calls.borrow().len(), 0);
    assert_eq!(w.version_calls.get(), 0);
}

#[test]
fn branch_unsupported_system_without_details() {
    let ids = host_ids();
    // details_url = None -> no learn-more button; the action still carries it.
    let w = run(
        ids.unsupported_system,
        &[7, 9],
        &ids,
        None,
        Some(42),
        None,
        "T",
        "V",
    );
    assert_eq!(w.last_status, Some(ids.unsupported_system));
    let rows = w.rows.borrow();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        &rows[0],
        &reference_row(ids.unsupported_system, &ids, "V", "T", &None).expect("branch row")
    );
    assert_eq!(rows[0].state, "blocked");
    assert_eq!(
        rows[0].button_id, None,
        "no learn-more without a details URL"
    );
    assert_eq!(rows[0].action.as_deref(), Some("details:<null>"));
    assert_eq!(w.delay_ms.get(), None);
    assert_eq!(w.deferred.borrow().len(), 0);
    assert_eq!(w.transfer_calls.borrow().len(), 0);
    assert_eq!(w.version_calls.get(), 0);
}

#[test]
fn branch_update_disabled_by_policy() {
    let ids = host_ids();
    let w = run(
        ids.update_disabled_by_policy,
        &[7, 9],
        &ids,
        None,
        Some(42),
        None,
        "T",
        "V",
    );
    assert_eq!(w.last_status, Some(ids.update_disabled_by_policy));
    let rows = w.rows.borrow();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        &rows[0],
        &reference_row(ids.update_disabled_by_policy, &ids, "V", "T", &None).expect("branch row")
    );
    assert_eq!(rows[0].state, "blocked");
    assert_eq!(
        rows[0].text_id.as_deref(),
        Some("zen-about-update-policy-disabled")
    );
    assert_eq!(rows[0].button_id, None);
    assert_eq!(w.delay_ms.get(), None);
    assert_eq!(w.deferred.borrow().len(), 0);
    assert_eq!(w.transfer_calls.borrow().len(), 0);
    assert_eq!(w.version_calls.get(), 0);
}

#[test]
fn branch_other_instance_handling_updates() {
    let ids = host_ids();
    let w = run(
        ids.other_instance_handling_updates,
        &[7, 9],
        &ids,
        None,
        Some(42),
        None,
        "T",
        "V",
    );
    assert_eq!(w.last_status, Some(ids.other_instance_handling_updates));
    let rows = w.rows.borrow();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        &rows[0],
        &reference_row(ids.other_instance_handling_updates, &ids, "V", "T", &None)
            .expect("branch row")
    );
    assert_eq!(rows[0].state, "blocked");
    assert_eq!(
        rows[0].text_id.as_deref(),
        Some("zen-about-update-other-instance")
    );
    assert_eq!(rows[0].button_id, None);
    assert_eq!(w.delay_ms.get(), None);
    assert_eq!(w.deferred.borrow().len(), 0);
    assert_eq!(w.transfer_calls.borrow().len(), 0);
    assert_eq!(w.version_calls.get(), 0);
}

#[test]
fn branch_default_hides_section() {
    let ids = host_ids();
    // NO_UPDATER falls through to default; any unknown status lands here too
    // (:371-374): no row, the whole update section hides.
    for status in [ids.no_updater, 999] {
        let w = run(status, &[7, 9], &ids, None, Some(42), None, "T", "V");
        assert_eq!(w.last_status, Some(status));
        assert!(w.rows.borrow().is_empty(), "status {status}: no row");
        assert_eq!(*w.hidden.borrow(), vec!["zen-about-update".to_string()]);
        assert_eq!(w.delay_ms.get(), None);
        assert_eq!(w.deferred.borrow().len(), 0);
        assert_eq!(w.transfer_calls.borrow().len(), 0);
        assert_eq!(w.version_calls.get(), 0);
    }
}
