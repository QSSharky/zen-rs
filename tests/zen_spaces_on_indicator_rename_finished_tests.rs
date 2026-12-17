// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async onIndicatorRenameFinished
// (newName)` — `src/zen/spaces/ZenSpace.mjs:386` (Q2540): the
// rename finisher — THE FIRST async port of the mission (the
// await linearization: host chains the Promise; the port
// linearizes at the save seam — P2e). Pins from probe
// b133_probe.js P2/P3/P4/P5/P6 (Node v24 host-language
// reimplementation; NOT original-code runs).
// Citation: ZenSpace.mjs:386 — the queue row Q2540 (exact line,
// no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::spaces::on_indicator_rename_finished;

/// Run the port; the record lands in `log`.
fn run(new_name: &str, uuid: &str, indicator: u64, log: &Rc<RefCell<Vec<String>>>) {
    let log_find = Rc::clone(log);
    let log_name = Rc::clone(log);
    let log_save = Rc::clone(log);
    let log_query = Rc::clone(log);
    let log_text = Rc::clone(log);
    let log_toast = Rc::clone(log);
    on_indicator_rename_finished(
        new_name.to_string(),
        uuid,
        indicator,
        move |uuid_arg| {
            log_find.borrow_mut().push(format!("find:{uuid_arg}"));
            42 // workspace handle (TOTAL by contract — the B126 precedent)
        },
        move |ws, name| {
            log_name.borrow_mut().push(format!("setName:{ws}:{name}"));
        },
        move |ws| {
            log_save.borrow_mut().push(format!("save:{ws}"));
        },
        move |ind, selector| {
            log_query
                .borrow_mut()
                .push(format!("querySelector:{ind}:{selector}"));
            77 // name-element handle (host-resolved)
        },
        move |el, name| {
            log_text
                .borrow_mut()
                .push(format!("textContent:{el}:{name}"));
        },
        move |toast| {
            log_toast.borrow_mut().push(format!("showToast:{toast}"));
        },
    );
}

fn log_of(log: &Rc<RefCell<Vec<String>>>) -> Vec<String> {
    log.borrow().clone()
}

/// Independent reference (ZenSpace.mjs:387-399): the guard +
/// the fixed order.
fn reference(new_name: &str, uuid: &str) -> Vec<String> {
    if new_name == "" {
        return Vec::new();
    }
    vec![
        format!("find:{uuid}"),
        format!("setName:42:{new_name}"),
        "save:42".to_string(),
        "querySelector:5:.zen-current-workspace-indicator-name".to_string(),
        format!("textContent:77:{new_name}"),
        "showToast:zen-workspace-renamed-toast".to_string(),
    ]
}

#[test]
fn unit_empty_guard_zero_effects() {
    // P2a: the STRICT === "" guard — ZERO effects after it.
    let log = Rc::new(RefCell::new(Vec::new()));
    run("", "ws-1", 5, &log);
    assert!(log_of(&log).is_empty());
}

#[test]
fn unit_whitespace_no_trim_full_path() {
    // P2b QUIRK: " " !== "" — NO trim, the FULL path fires.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(" ", "ws-1", 5, &log);
    let rec = log_of(&log);
    assert_eq!(rec.len(), 6);
    assert!(rec.iter().any(|e| e == "save:42"));
    assert!(rec.contains(&"showToast:zen-workspace-renamed-toast".to_string()));
}

#[test]
fn unit_full_sequence_order() {
    // P2c/P2d: the fixed order — find → setName → save →
    // querySelector → textContent → showToast.
    let log = Rc::new(RefCell::new(Vec::new()));
    run("New Name", "ws-1", 5, &log);
    assert_eq!(
        log_of(&log),
        vec![
            "find:ws-1",
            "setName:42:New Name",
            "save:42",
            "querySelector:5:.zen-current-workspace-indicator-name",
            "textContent:77:New Name",
            "showToast:zen-workspace-renamed-toast",
        ]
    );
}

#[test]
fn unit_literals_verbatim() {
    // P3a/P3b: the VERBATIM selector and the FIXED toast l10n id
    // (NOT newName).
    let log = Rc::new(RefCell::new(Vec::new()));
    run("My Workspace", "ws-9", 5, &log);
    let rec = log_of(&log);
    assert!(rec.contains(&"querySelector:5:.zen-current-workspace-indicator-name".to_string()));
    assert!(rec.contains(&"showToast:zen-workspace-renamed-toast".to_string()));
    // the toast id is FIXED — it never carries newName.
    assert!(!rec
        .iter()
        .any(|e| e.contains("My Workspace") && e.starts_with("showToast")));
}

#[test]
fn unit_await_ordering_save_before_dom() {
    // P2e: the AWAIT linearization — saveWorkspace BEFORE the DOM
    // continuation (query/textContent/toast run after the save
    // seam; the host chains the Promise — QUESTIONS open
    // question 28).
    let log = Rc::new(RefCell::new(Vec::new()));
    run("X", "ws-1", 5, &log);
    let rec = log_of(&log);
    let save_pos = rec.iter().position(|e| e == "save:42").expect("save");
    let query_pos = rec
        .iter()
        .position(|e| e.starts_with("querySelector"))
        .expect("query");
    let toast_pos = rec
        .iter()
        .position(|e| e.starts_with("showToast"))
        .expect("toast");
    assert!(save_pos < query_pos);
    assert!(query_pos < toast_pos);
}

#[test]
fn unit_hostile_name_travels_as_data() {
    // P5a: the hostile newName is DATA — it travels verbatim into
    // setName/textContent (no interpretation in-port).
    let hostile = "<script>alert(1)</script>";
    let log = Rc::new(RefCell::new(Vec::new()));
    run(hostile, "ws-1", 5, &log);
    let rec = log_of(&log);
    assert!(rec.contains(&format!("setName:42:{hostile}")));
    assert!(rec.contains(&format!("textContent:77:{hostile}")));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The guard × name matrix against the independent reference.
    for name in ["", " ", "New Name", "X", "<script>alert(1)</script>"] {
        for uuid in ["ws-1", "ws-2"] {
            let log = Rc::new(RefCell::new(Vec::new()));
            run(name, uuid, 5, &log);
            assert_eq!(
                log_of(&log),
                reference(name, uuid),
                "name={name:?} uuid={uuid}"
            );
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P4: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run("Same Name", "ws-1", 5, &log);
        assert_eq!(log_of(&log), reference("Same Name", "ws-1"), "i={i}");
    }
}

#[test]
fn family_link_q2539_q2525_async() {
    // P6b: the workspaceUuid VALUE — the B128 Q2539 getter port
    // (RAW passthrough this.id — host-chained param; the find
    // key travels verbatim). P6c: the indicator handle — the
    // field assigned at :161 by the nsZenWorkspace
    // connectedCallback (Q2525 — host param). The async
    // linearization: QUESTIONS open question 28 (the FIRST async
    // port — the save seam is the await point).
    let log = Rc::new(RefCell::new(Vec::new()));
    run("N", "ws-42", 5, &log);
    let rec = log_of(&log);
    // the find key IS the host-chained uuid value.
    assert_eq!(rec[0], "find:ws-42");
    // the indicator handle (5) reaches the query seam.
    assert!(rec[3].starts_with("querySelector:5:"));
    // the save seam carries the workspace handle from find.
    assert_eq!(rec[2], "save:42");
}
