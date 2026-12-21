// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The WIDGET family wirings — ONE file per family (the
//! review-27 watch plan). The slice A (INTEGRATION-49): the
//! twelve ZenLibraryWidget.sys.mjs ports of widget.rs — the
//! accessor pair (Q1464 window + Q1465 footButtons; the FILE
//! markers say Q1115/Q1116 but the QUEUE canon says
//! Q1464/Q1465 — the recorded discrepancy class REUSED) + the
//! private-window reader (Q1461 isPrivate) + the downloads-list
//! wrapper getter (Q1466; the VERBATIM element id
//! «TabsToolbar-customization-target» rides the leg) + the XUL
//! fragment parse (Q1467) + the open-state fold (Q1478
//! opensWhenDone; the FILE marker says Q1417 but the QUEUE canon
//! says Q1478 — Q1417 is the media-preview «open» row) + the
//! status joiner (Q1499 joinStatus; the FILE marker says Q1437
//! but the QUEUE canon says Q1499 — Q1437 is the media-preview
//! «reveal» row; the seam is a FN POINTER — the carrier shape
//! forbids capture, the thread-scoped cells ride it) + the icon
//! formatter (Q1500 iconUrl; the VERBATIM «moz-icon://»
//! literals) + the file-name picker (Q1496 fileName) + the
//! badge picker (Q1485 badgeDownload; the findLast-then-at(-1)
//! fold) + the close scheduler (Q1469 scheduleClose; the
//! CLOSE_DELAY_MS constant 200 rides VERBATIM from :28) + the
//! batch-starting flip (Q1487; the FILE marker says Q1121).
//! The observable: the result projection + the `legs` sequence
//! where a seam fires (the library convention reused); the
//! PURE-shape ports carry the result alone. The widget units
//! are private #members behind the Lit element — the browser
//! probe cannot reach them; the slice rides the SAME hand-
//! fixture route (the expected side verified against the
//! ZenLibraryWidget.sys.mjs bodies and the port mirrors).

use crate::zen::library::widget;

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};

use serde_json::Value;

/// The pure-result observable tail (the ZERO-SEAM ports: the
/// accessors, the folds, the formatters — the result alone, no
/// seam observable; the library family-local copy REUSED).
fn pure_verdict(spec: &TraceSpec, actual: Value) -> Verdict {
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

thread_local! {
    /// The recorded joinDownloadStatus answer (the fn-pointer
    /// carrier shape forbids capture — the thread-scoped cells
    /// ride it; cargo-test threads isolate the state, the
    /// set-then-call sequence is same-thread — the b45 precedent
    /// REUSED).
    static JOIN_ANSWER: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    /// The ambient leg log (the RefCell precedent — thread-scoped).
    static JOIN_LOG: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The recorded fn-pointer seam — logs the parts sequence (the
/// leg string witnesses the join separator class «a|b») + reads
/// the thread answer.
fn recorded_join_status(parts: &[&str]) -> String {
    JOIN_LOG.with(|log| {
        log.borrow_mut()
            .push(format!("join_download_status:{}", parts.join("|")))
    });
    JOIN_ANSWER.with(|answer| answer.borrow().clone())
}

/// The Q1464 window wiring (the FILE marker says Q1115 but the
/// QUEUE canon says Q1464 — the recorded discrepancy class): the
/// accessor folds the button carrier's documentGlobal member —
/// the newtype projects as the bare number. PURE.
pub(in crate::host::equivalence) fn wire_widget_window(spec: &TraceSpec) -> Verdict {
    let document_global: u64 = serde_json::from_value(spec.call["document_global"].clone())
        .expect("the widget_window traces carry the document_global operand");
    let button = widget::LibraryButton {
        document_global: widget::LibraryWindow(document_global),
    };
    let result = widget::window(button);
    pure_verdict(spec, serde_json::json!(result.0))
}

/// The Q1465 footButtons wiring (the FILE marker says Q1116 but
/// the QUEUE canon says Q1465 — the recorded discrepancy class):
/// the accessor folds the list carrier's parentElement member —
/// the newtype projects as the bare number. PURE.
pub(in crate::host::equivalence) fn wire_widget_foot_buttons(spec: &TraceSpec) -> Verdict {
    let parent_element: u64 = serde_json::from_value(spec.call["parent_element"].clone())
        .expect("the widget_foot_buttons traces carry the parent_element operand");
    let list = widget::LibraryList {
        parent_element: widget::FootButtons(parent_element),
    };
    let result = widget::foot_buttons(list);
    pure_verdict(spec, serde_json::json!(result.0))
}

/// The Q1461 isPrivate wiring: the lazy-module + window
/// resolution is host-side (the seam IS the resolved bool — the
/// B201 check_permit_unload shape); the port forwards. The
/// zero-arg seam rides the bare leg name.
pub(in crate::host::equivalence) fn wire_widget_is_private(spec: &TraceSpec) -> Verdict {
    let answer: bool = serde_json::from_value(spec.call["is_window_private"].clone())
        .expect("the widget_is_private traces carry the is_window_private fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = widget::is_private(|| {
        legs.borrow_mut().push(String::from("is_window_private"));
        answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1466 downloadsListWrapper wiring: the document
/// resolution is host-side; the VERBATIM element id
/// «TabsToolbar-customization-target» rides the leg string (the
/// witness class — the id reaches the seam); the miss result
/// forwards as null.
pub(in crate::host::equivalence) fn wire_widget_downloads_list_wrapper(
    spec: &TraceSpec,
) -> Verdict {
    let element_answer: Option<u64> = match &spec.call["element_answer"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the widget_downloads_list_wrapper traces carry the element answer"),
        ),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = widget::downloads_list_wrapper(|element_id| {
        legs.borrow_mut()
            .push(format!("get_element_by_id:{element_id}"));
        element_answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::to_value(result).expect("the option u64 projects to JSON"),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1467 parse wiring: the MozXULElement resolution is
/// host-side; the leg witnesses the markup argument (the
/// empty-markup domain rides the bare separator — the honest
/// rest-spread witness).
pub(in crate::host::equivalence) fn wire_widget_parse(spec: &TraceSpec) -> Verdict {
    let markup: String = serde_json::from_value(spec.call["markup"].clone())
        .expect("the widget_parse traces carry the markup operand");
    let parse_answer: u64 = serde_json::from_value(spec.call["parse_answer"].clone())
        .expect("the widget_parse traces carry the parse_answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = widget::parse(&markup, |parsed_markup| {
        legs.borrow_mut()
            .push(format!("parse_xul_to_fragment:{parsed_markup}"));
        parse_answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1478 opensWhenDone wiring (the FILE marker says Q1417
/// but the QUEUE canon says Q1478 — Q1417 is the media-preview
/// «open» row; the recorded discrepancy class): the fold
/// `!stopped && !!launchWhenSucceeded` — the double negation on
/// the launch member rides the bool field (the JS truthiness
/// fold models as the bool domain). PURE.
pub(in crate::host::equivalence) fn wire_widget_opens_when_done(spec: &TraceSpec) -> Verdict {
    let stopped: bool = serde_json::from_value(spec.call["stopped"].clone())
        .expect("the widget_opens_when_done traces carry the stopped member");
    let launch_when_succeeded: bool =
        serde_json::from_value(spec.call["launch_when_succeeded"].clone())
            .expect("the widget_opens_when_done traces carry the launch member");
    let result = widget::opens_when_done(widget::DownloadOpenState {
        stopped,
        launch_when_succeeded,
    });
    pure_verdict(spec, serde_json::json!(result))
}

/// The Q1499 joinStatus wiring (the FILE marker says Q1437 but
/// the QUEUE canon says Q1499 — Q1437 is the media-preview
/// «reveal» row; the recorded discrepancy class): the rest-spread
/// parts ride the seam — the leg witnesses the parts sequence
/// (the «a|b» separator class); the answer is RECORDED (the
/// fn-pointer carrier — the thread-scoped cells, the b45
/// precedent REUSED).
pub(in crate::host::equivalence) fn wire_widget_join_status(spec: &TraceSpec) -> Verdict {
    let answer: String = serde_json::from_value(spec.call["join_answer"].clone())
        .expect("the widget_join_status traces carry the join_answer fact");
    let parts_raw: Vec<String> = serde_json::from_value(spec.call["parts"].clone())
        .expect("the widget_join_status traces carry the parts array");
    JOIN_ANSWER.with(|cell| cell.borrow_mut().clone_from(&answer));
    JOIN_LOG.with(|log| log.borrow_mut().clear());
    let parts: Vec<&str> = parts_raw.iter().map(String::as_str).collect();
    let utils = widget::LazyLibraryUtils {
        join_download_status: recorded_join_status,
    };
    let result = widget::join_status(utils, &parts);
    let observed = JOIN_LOG.with(|log| log.borrow().clone());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1500 iconUrl wiring: the VERBATIM literals
/// «moz-icon://.unknown?size=32» (the empty-path branch) and
/// «&state=normal» (the succeeded suffix) ride the format
/// string — the empty path is the falsy branch (the JS
/// truthiness fold models as the empty-string test). PURE.
pub(in crate::host::equivalence) fn wire_widget_icon_url(spec: &TraceSpec) -> Verdict {
    let target_path: String = serde_json::from_value(spec.call["target_path"].clone())
        .expect("the widget_icon_url traces carry the target_path operand");
    let succeeded: bool = serde_json::from_value(spec.call["succeeded"].clone())
        .expect("the widget_icon_url traces carry the succeeded operand");
    let result = widget::icon_url(&target_path, succeeded);
    pure_verdict(spec, serde_json::json!(result))
}

/// The Q1496 fileName wiring: the PathUtils.filename resolution
/// is host-side (the seam answers the basename); the EMPTY path
/// branch skips the seam entirely (the falsy-branch fold) and
/// the source url rides as the answer.
pub(in crate::host::equivalence) fn wire_widget_file_name(spec: &TraceSpec) -> Verdict {
    let target_path: String = serde_json::from_value(spec.call["target_path"].clone())
        .expect("the widget_file_name traces carry the target_path operand");
    let source_url: String = serde_json::from_value(spec.call["source_url"].clone())
        .expect("the widget_file_name traces carry the source_url operand");
    let filename_answer: String = serde_json::from_value(spec.call["filename_answer"].clone())
        .expect("the widget_file_name traces carry the filename_answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = widget::file_name(
        |path| {
            legs.borrow_mut().push(format!("filename:{path}"));
            filename_answer.clone()
        },
        &target_path,
        &source_url,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1485 badgeDownload wiring: the findLast-then-at(-1) fold
/// — the REVERSE walk (the rev order witnesses the findLast
/// semantics: the LAST pending handle wins) stopping at the
/// first hit; the miss falls back to the LAST handle (at(-1));
/// the EMPTY handles ride the None (at(-1) on empty yields
/// undefined — the coalescing answers null).
pub(in crate::host::equivalence) fn wire_widget_badge_download(spec: &TraceSpec) -> Verdict {
    let handles: Vec<u64> = serde_json::from_value(spec.call["handles"].clone())
        .expect("the widget_badge_download traces carry the handles array");
    let pending_handles: Vec<u64> = serde_json::from_value(spec.call["pending_handles"].clone())
        .expect("the widget_badge_download traces carry the pending_handles array");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = widget::badge_download(&handles, |handle| {
        legs.borrow_mut().push(format!("is_pending:{handle}"));
        pending_handles.contains(&handle)
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::to_value(result).expect("the option u64 projects to JSON"),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1469 scheduleClose wiring: the clear-then-set order
/// (the original :158-166 — clearTimeout BEFORE setTimeout) and
/// the CLOSE_DELAY_MS constant 200 rides VERBATIM (the :28
/// constant — the leg string witnesses the delay argument). The
/// UNIT port answers null (the B177 D2 discipline — JS void).
pub(in crate::host::equivalence) fn wire_widget_schedule_close(spec: &TraceSpec) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    widget::schedule_close(
        || {
            legs.borrow_mut().push(String::from("clear_timeout"));
        },
        |delay| {
            legs.borrow_mut().push(format!("set_timeout:{delay}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1487 onDownloadBatchStarting wiring (the FILE marker
/// says Q1121 but the QUEUE canon says Q1487 — the recorded
/// discrepancy class): the batch flag flips to true (the WRITE
/// — the idempotent repeat rides the same answer). The result
/// projects as the state object. PURE.
pub(in crate::host::equivalence) fn wire_widget_on_download_batch_starting(
    spec: &TraceSpec,
) -> Verdict {
    let in_batch: bool = serde_json::from_value(spec.call["in_batch"].clone())
        .expect("the widget_on_download_batch_starting traces carry the in_batch operand");
    let result = widget::on_download_batch_starting(widget::DownloadBatchState { in_batch });
    pure_verdict(spec, serde_json::json!({"in_batch": result.in_batch}))
}

// --- The slice B (INTEGRATION-50): the ACTION tail ---

/// The Q1504 onCreated wiring (the FILE marker says Q1128 but
/// the QUEUE canon says Q1504 — the recorded discrepancy class):
/// the stacks.set of the node's ownerDocument + the new ZenLibrary
/// DownloadStack(node) — the seam witnesses the (document, stack)
/// pair. The UNIT port answers null (the B177 D2 discipline).
pub(in crate::host::equivalence) fn wire_widget_on_created(spec: &TraceSpec) -> Verdict {
    let owner_document: u64 = serde_json::from_value(spec.call["owner_document"].clone())
        .expect("the widget_on_created traces carry the owner_document operand");
    let identity: u64 = serde_json::from_value(spec.call["identity"].clone())
        .expect("the widget_on_created traces carry the identity operand");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    widget::on_created(
        &|document, stack| {
            legs.borrow_mut()
                .push(format!("set:{document}|{}", stack.0));
        },
        widget::LibraryWidgetNode {
            owner_document,
            identity,
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1505 onDestroyed wiring (the marker block :203 says
/// Q1486/Q1505 — the QUEUE canon says Q1505): the stacks.get
/// OPTIONAL leg skips the destroy when the stack is absent, and
/// the stacks.delete is UNCONDITIONAL (the map entry goes away
/// whether or not a stack existed — the original's `?.` + the
/// separate delete). The UNIT port answers null.
pub(in crate::host::equivalence) fn wire_widget_on_destroyed(spec: &TraceSpec) -> Verdict {
    let document: u64 = serde_json::from_value(spec.call["document"].clone())
        .expect("the widget_on_destroyed traces carry the document operand");
    let stack_answer: Option<u64> = match &spec.call["stack_answer"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the widget_on_destroyed traces carry the stack answer"),
        ),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    widget::on_destroyed(
        document,
        |doc| {
            legs.borrow_mut().push(format!("stacks_get:{doc}"));
            stack_answer
        },
        |stack| {
            legs.borrow_mut().push(format!("destroy:{stack}"));
        },
        |doc| {
            legs.borrow_mut().push(format!("stacks_delete:{doc}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1506 attachLibrary wiring (the FILE marker says Q1130
/// but the QUEUE canon says Q1506 — the recorded discrepancy
/// class): the stacks.get OPTIONAL leg — the dispatch fires
/// only when the stack EXISTS (the original's `?.`). The small
/// class-method canons (js:542 — the QUEUE Q1493 row) are the
/// DEFERRED twin (the :203 note — the canon occupied). The UNIT
/// port answers null.
pub(in crate::host::equivalence) fn wire_widget_attach_library(spec: &TraceSpec) -> Verdict {
    let owner_document: u64 = serde_json::from_value(spec.call["owner_document"].clone())
        .expect("the widget_attach_library traces carry the owner_document operand");
    let identity: u64 = serde_json::from_value(spec.call["identity"].clone())
        .expect("the widget_attach_library traces carry the identity operand");
    let stack_answer: Option<u64> = match &spec.call["stack_answer"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the widget_attach_library traces carry the stack answer"),
        ),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    widget::attach_library(
        &|doc| {
            legs.borrow_mut().push(format!("get:{doc}"));
            stack_answer.map(widget::DownloadStack)
        },
        &|stack, library| {
            legs.borrow_mut()
                .push(format!("dispatch:{}|{}", stack.0, library.identity));
        },
        widget::LibraryElement {
            owner_document,
            identity,
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1507 detachLibrary wiring (the FILE marker says Q1131
/// but the QUEUE canon says Q1507 — the recorded discrepancy
/// class): the SAME optional shape as attach (the original's
/// `?.` — the dispatch fires only when the stack EXISTS). The
/// UNIT port answers null.
pub(in crate::host::equivalence) fn wire_widget_detach_library(spec: &TraceSpec) -> Verdict {
    let owner_document: u64 = serde_json::from_value(spec.call["owner_document"].clone())
        .expect("the widget_detach_library traces carry the owner_document operand");
    let identity: u64 = serde_json::from_value(spec.call["identity"].clone())
        .expect("the widget_detach_library traces carry the identity operand");
    let stack_answer: Option<u64> = match &spec.call["stack_answer"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the widget_detach_library traces carry the stack answer"),
        ),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    widget::detach_library(
        &|doc| {
            legs.borrow_mut().push(format!("get:{doc}"));
            stack_answer.map(widget::DownloadStack)
        },
        &|stack, library| {
            legs.borrow_mut()
                .push(format!("dispatch:{}|{}", stack.0, library.identity));
        },
        widget::LibraryElement {
            owner_document,
            identity,
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1490 onDownloadChanged wiring (the FILE marker says
/// Q1124 but the QUEUE canon says Q1490 — the recorded
/// discrepancy class): the bare update() leg — the view refresh
/// with no arguments. The UNIT port answers null (the B177 D2
/// discipline).
pub(in crate::host::equivalence) fn wire_widget_on_download_changed(spec: &TraceSpec) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    widget::on_download_changed(&|| {
        legs.borrow_mut().push(String::from("update"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1491 onDownloadRemoved wiring (the B208 marker block
/// matches): the indexOf-remove (the MISS leaves the list
/// untouched), the EMPTY-after fold (the last removal clears the
/// recent-new flag) and the trailing update() — the result
/// projects as the written state.
pub(in crate::host::equivalence) fn wire_widget_on_download_removed(spec: &TraceSpec) -> Verdict {
    let downloads: Vec<u64> = serde_json::from_value(spec.call["downloads"].clone())
        .expect("the widget_on_download_removed traces carry the downloads array");
    let download: u64 = serde_json::from_value(spec.call["download"].clone())
        .expect("the widget_on_download_removed traces carry the download operand");
    let recent_new_download: bool =
        serde_json::from_value(spec.call["recent_new_download"].clone())
            .expect("the widget_on_download_removed traces carry the recent member");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = widget::on_download_removed(
        widget::DownloadRemovedState {
            downloads,
            recent_new_download,
        },
        download,
        &|| {
            legs.borrow_mut().push(String::from("update"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::json!({
                "downloads": result.downloads,
                "recent_new_download": result.recent_new_download,
            }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1489 onDownloadAdded wiring: the little-window GUARD
/// returns the state untouched (the guard seam fires — the
/// answer rides the trace); the insertBefore truthiness models
/// as the Some(handle) non-zero branch (the falsy domain — None
/// or 0 — rides the push); the indexOf-INSERT splices at the hit
/// position; the loaded flag pulls the recent-new write.
pub(in crate::host::equivalence) fn wire_widget_on_download_added(spec: &TraceSpec) -> Verdict {
    let downloads: Vec<u64> = serde_json::from_value(spec.call["downloads"].clone())
        .expect("the widget_on_download_added traces carry the downloads array");
    let download: u64 = serde_json::from_value(spec.call["download"].clone())
        .expect("the widget_on_download_added traces carry the download operand");
    let insert_before: Option<u64> = match &spec.call["insert_before"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the widget_on_download_added traces carry the insert_before operand"),
        ),
    };
    let loaded: bool = serde_json::from_value(spec.call["loaded"].clone())
        .expect("the widget_on_download_added traces carry the loaded operand");
    let recent_new_download: bool =
        serde_json::from_value(spec.call["recent_new_download"].clone())
            .expect("the widget_on_download_added traces carry the recent member");
    let little_window: bool = serde_json::from_value(spec.call["little_window"].clone())
        .expect("the widget_on_download_added traces carry the little_window fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = widget::on_download_added(
        widget::DownloadAddedState {
            downloads,
            loaded,
            recent_new_download,
        },
        download,
        insert_before,
        |_| little_window,
        &|| {
            legs.borrow_mut().push(String::from("update"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::json!({
                "downloads": result.downloads,
                "recent_new_download": result.recent_new_download,
            }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1486 updateBadgeShowing wiring (the :203 marker block
/// matches): the toggleAttribute leg witnesses the VERBATIM
/// hyphenated attribute «zen-library-badge» + the || chain
/// answer (the pending OR the recent-new member). The UNIT port
/// answers null.
pub(in crate::host::equivalence) fn wire_widget_update_badge_showing(spec: &TraceSpec) -> Verdict {
    let is_pending: bool = serde_json::from_value(spec.call["is_pending"].clone())
        .expect("the widget_update_badge_showing traces carry the is_pending operand");
    let recent_new_download: bool =
        serde_json::from_value(spec.call["recent_new_download"].clone())
            .expect("the widget_update_badge_showing traces carry the recent member");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    widget::update_badge_showing(
        |attribute, showing| {
            legs.borrow_mut()
                .push(format!("toggle_attribute:{attribute}|{showing}"));
        },
        is_pending,
        recent_new_download,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1479 toggleOpenWhenDone wiring: the NEGATION of the
/// read value rides BOTH writes (the readback of the just-
/// written launchWhenSucceeded — the SAME bool) and the
/// update_list leg fires LAST. The UNIT port answers null. The
/// downloads-section twin (js:419-423 — the QUEUE Q1563 row)
/// rides its OWN key (downloads_toggle_open_when_done).
pub(in crate::host::equivalence) fn wire_widget_toggle_open_when_done(spec: &TraceSpec) -> Verdict {
    let launch_when_succeeded: bool =
        serde_json::from_value(spec.call["launch_when_succeeded"].clone())
            .expect("the widget_toggle_open_when_done traces carry the launch member");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    widget::toggle_open_when_done(
        || {
            legs.borrow_mut()
                .push(String::from("read_launch_when_succeeded"));
            launch_when_succeeded
        },
        |toggled| {
            legs.borrow_mut()
                .push(format!("write_launch_when_succeeded:{toggled}"));
        },
        |launched| {
            legs.borrow_mut()
                .push(format!("write_launched_from_panel:{launched}"));
        },
        || {
            legs.borrow_mut().push(String::from("update_list"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1497 previewUrl wiring (the B208 marker block matches):
/// the NOT-succeeded OR the empty path rides the null (the
/// falsy-path fold); the thumbnail guard skips the URI leg; the
/// hit answers the recorded toFileURI. The legs witness the
/// path arguments.
pub(in crate::host::equivalence) fn wire_widget_preview_url(spec: &TraceSpec) -> Verdict {
    let succeeded: bool = serde_json::from_value(spec.call["succeeded"].clone())
        .expect("the widget_preview_url traces carry the succeeded operand");
    let target_path: String = serde_json::from_value(spec.call["target_path"].clone())
        .expect("the widget_preview_url traces carry the target_path operand");
    let can_draw_answer: bool = serde_json::from_value(spec.call["can_draw_answer"].clone())
        .expect("the widget_preview_url traces carry the can_draw_answer fact");
    let to_file_uri_answer: String =
        serde_json::from_value(spec.call["to_file_uri_answer"].clone())
            .expect("the widget_preview_url traces carry the to_file_uri_answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = widget::preview_url(
        succeeded,
        &target_path,
        |path| {
            legs.borrow_mut().push(format!("can_draw_thumbnail:{path}"));
            can_draw_answer
        },
        |path| {
            legs.borrow_mut().push(format!("to_file_uri:{path}"));
            to_file_uri_answer.clone()
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::to_value(result).expect("the option String projects to JSON"),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1460 isFromLittleWindow wiring (the doc marker matches):
/// the WEAKSET-HIT short-circuit answers true (the add leg does
/// NOT fire); the context chain — the absent context skips the
/// chrome-window hops (the falsy fold); the little-window hit
/// adds to the weakset (the add leg witnesses it) and answers
/// true. The context_id rides the unwrap_or(0) of the optional
/// source member (the JS `?? 0` fold).
pub(in crate::host::equivalence) fn wire_widget_is_from_little_window(spec: &TraceSpec) -> Verdict {
    let download: u64 = serde_json::from_value(spec.call["download"].clone())
        .expect("the widget_is_from_little_window traces carry the download operand");
    let source_browsing_context_id: Option<u64> = match &spec.call["source_browsing_context_id"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the widget_is_from_little_window traces carry the context id member"),
        ),
    };
    let weakset_has_answer: bool = serde_json::from_value(spec.call["weakset_has_answer"].clone())
        .expect("the widget_is_from_little_window traces carry the weakset answer");
    let context_answer: Option<u64> = match &spec.call["context_answer"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the widget_is_from_little_window traces carry the context answer"),
        ),
    };
    let top_chrome_window_answer: Option<u64> = match &spec.call["top_chrome_window_answer"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the widget_is_from_little_window traces carry the chrome-window answer"),
        ),
    };
    let little_window_flag_answer: bool =
        serde_json::from_value(spec.call["little_window_flag_answer"].clone())
            .expect("the widget_is_from_little_window traces carry the flag answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = widget::is_from_little_window(
        download,
        source_browsing_context_id,
        |handle| {
            legs.borrow_mut().push(format!("weakset_has:{handle}"));
            weakset_has_answer
        },
        |context_id| {
            legs.borrow_mut().push(format!("context_get:{context_id}"));
            context_answer
        },
        |context| {
            legs.borrow_mut()
                .push(format!("top_chrome_window:{context}"));
            top_chrome_window_answer
        },
        |window| {
            legs.borrow_mut()
                .push(format!("little_window_flag:{window}"));
            little_window_flag_answer
        },
        |handle| {
            legs.borrow_mut().push(format!("weakset_add:{handle}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1477 cancelDownload wiring (the B208 note records the
/// DEFERRED queue position — the promise-chain seam model, the
/// B193 threshold, THREE defensible designs; the port chose ONE
/// and the wiring mirrors the port): the ZERO-or-STOPPED guard
/// returns without legs (the falsy-download domain models as the
/// zero handle); the full chain fires FIVE legs in the original
/// order (cancel, catch-noop, remove-partial, catch-console,
/// finally-target-refresh) — the seam answers ride the trace
/// facts. The UNIT port answers null.
pub(in crate::host::equivalence) fn wire_widget_cancel_download(spec: &TraceSpec) -> Verdict {
    let download: u64 = serde_json::from_value(spec.call["download"].clone())
        .expect("the widget_cancel_download traces carry the download operand");
    let stopped: bool = serde_json::from_value(spec.call["stopped"].clone())
        .expect("the widget_cancel_download traces carry the stopped operand");
    let cancel_answer: u64 = serde_json::from_value(spec.call["cancel_answer"].clone())
        .expect("the widget_cancel_download traces carry the cancel_answer fact");
    let remove_partial_answer: u64 =
        serde_json::from_value(spec.call["remove_partial_answer"].clone())
            .expect("the widget_cancel_download traces carry the remove_partial_answer fact");
    let catch_console_answer: u64 =
        serde_json::from_value(spec.call["catch_console_answer"].clone())
            .expect("the widget_cancel_download traces carry the catch_console_answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    widget::cancel_download(
        download,
        stopped,
        |handle| {
            legs.borrow_mut().push(format!("cancel:{handle}"));
            cancel_answer
        },
        |cancelled| {
            legs.borrow_mut().push(format!("catch_noop:{cancelled}"));
        },
        |handle| {
            legs.borrow_mut().push(format!("remove_partial:{handle}"));
            remove_partial_answer
        },
        |removed| {
            legs.borrow_mut().push(format!("catch_console:{removed}"));
            catch_console_answer
        },
        |caught| {
            legs.borrow_mut()
                .push(format!("finally_target_refresh:{caught}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The onDownloadBatchEnded wiring (the :203 NOTE records the
/// Q1488 attribution oddity — the canon occupied by the
/// downloads-section twin (js:150-154 — the QUEUE Q1538 row);
/// the widget port mirrors the js:488-492 body): the batch flag
/// clears, the loaded flag sets and the update() leg fires —
/// the result projects as the written state.
pub(in crate::host::equivalence) fn wire_widget_on_download_batch_ended(
    spec: &TraceSpec,
) -> Verdict {
    let in_batch: bool = serde_json::from_value(spec.call["in_batch"].clone())
        .expect("the widget_on_download_batch_ended traces carry the in_batch operand");
    let loaded: bool = serde_json::from_value(spec.call["loaded"].clone())
        .expect("the widget_on_download_batch_ended traces carry the loaded operand");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result =
        widget::on_download_batch_ended(widget::BatchEndState { in_batch, loaded }, &|| {
            legs.borrow_mut().push(String::from("update"));
        });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::json!({
                "in_batch": result.in_batch,
                "loaded": result.loaded,
            }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
