// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::mods::export_themes;

type Log = Rc<RefCell<Vec<String>>>;

const EXPORT_ERROR: &str = "[ZenSettings:ZenMods]: Error while exporting mods:";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FailStep {
    None,
    GetModsJson,
    CreatePicker,
    InitPicker,
    DefaultString,
    DefaultExtension,
    AppendFilter,
    AppendFilters,
    OpenPicker,
    WriteUtf8,
}

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn get_element_handle(
    log: &Log,
    error_box: Option<String>,
    success_box: Option<String>,
) -> impl FnMut(&str) -> Option<String> {
    let l = log.clone();
    move |id: &str| {
        l.borrow_mut().push(format!("get:{id}"));
        if id == "zenThemeMarketplaceExportFailure" {
            error_box.clone()
        } else {
            success_box.clone()
        }
    }
}

fn set_box_hidden_handle(log: &Log) -> impl Fn(&String, bool) {
    let l = log.clone();
    move |tag: &String, hidden: bool| {
        l.borrow_mut().push(format!("hidden:{tag}:{hidden}"));
    }
}

fn get_mods_json_handle(
    log: &Log,
    outcome: Result<String, ()>,
) -> impl FnOnce(usize) -> Result<String, ()> {
    let l = log.clone();
    move |indent: usize| {
        l.borrow_mut().push(format!("get_mods_json:{indent}"));
        outcome
    }
}

fn create_picker_handle(
    log: &Log,
    outcome: Result<String, ()>,
) -> impl FnOnce(&str) -> Result<String, ()> {
    let l = log.clone();
    move |contract: &str| {
        l.borrow_mut().push(format!("create_picker:{contract}"));
        outcome
    }
}

fn init_picker_handle(
    log: &Log,
    outcome: Result<(), ()>,
) -> impl FnMut(&String, &str) -> Result<(), ()> {
    let l = log.clone();
    move |picker: &String, title: &str| {
        l.borrow_mut().push(format!("init_picker:{picker}:{title}"));
        outcome
    }
}

fn set_default_string_handle(
    log: &Log,
    outcome: Result<(), ()>,
) -> impl FnMut(&String, &str) -> Result<(), ()> {
    let l = log.clone();
    move |picker: &String, value: &str| {
        l.borrow_mut()
            .push(format!("default_string:{picker}:{value}"));
        outcome
    }
}

fn set_default_extension_handle(
    log: &Log,
    outcome: Result<(), ()>,
) -> impl FnMut(&String, &str) -> Result<(), ()> {
    let l = log.clone();
    move |picker: &String, value: &str| {
        l.borrow_mut()
            .push(format!("default_extension:{picker}:{value}"));
        outcome
    }
}

fn append_filter_handle(
    log: &Log,
    outcome: Result<(), ()>,
) -> impl FnMut(&String, &str, &str) -> Result<(), ()> {
    let l = log.clone();
    move |picker: &String, name: &str, glob: &str| {
        l.borrow_mut()
            .push(format!("append_filter:{picker}:{name}:{glob}"));
        outcome
    }
}

fn append_filters_handle(
    log: &Log,
    outcome: Result<(), ()>,
) -> impl FnMut(&String) -> Result<(), ()> {
    let l = log.clone();
    move |picker: &String| {
        l.borrow_mut().push(format!("append_filters:{picker}"));
        outcome
    }
}

fn open_picker_handle(
    log: &Log,
    outcome: Result<String, ()>,
) -> impl FnOnce(&String) -> Result<String, ()> {
    let l = log.clone();
    move |picker: &String| {
        l.borrow_mut().push(format!("open_picker:{picker}"));
        outcome
    }
}

fn picker_file_handle(log: &Log, file: Option<String>) -> impl FnOnce(&String) -> Option<String> {
    let l = log.clone();
    move |picker: &String| {
        l.borrow_mut().push(format!("picker_file:{picker}"));
        file
    }
}

fn write_utf8_handle(
    log: &Log,
    outcome: Result<(), ()>,
) -> impl FnMut(&String, &String, &str) -> Result<(), ()> {
    let l = log.clone();
    move |picker: &String, path: &String, json: &str| {
        l.borrow_mut()
            .push(format!("write_utf8:{picker}:{path}:{json}"));
        outcome
    }
}

fn error_handle(log: &Log) -> impl FnMut(&str) {
    let l = log.clone();
    move |message: &str| {
        l.borrow_mut().push(format!("error:{message}"));
    }
}

fn reference_export_themes(
    log: &mut Vec<String>,
    fail: FailStep,
    result_ok: bool,
    file: Option<&str>,
) {
    // Independent test reference for the observed contract
    // `_exportThemes()` (zen-settings.js:259-306): failure-box lookup
    // FIRST, success-box SECOND, reversed hidden reset, then the try
    // body: mods serialization (indent 2), filepicker creation with
    // the verbatim contract id, init/defaultString/defaultExtension/
    // appendFilter/appendFilters, the awaited open result compared
    // against returnOK/returnReplace AND the file truthiness (guard);
    // on pass: writeUTF8 then success box shown. Any step failure
    // routes to the catch: error message + error box shown.
    log.push("get:zenThemeMarketplaceExportFailure".to_string());
    log.push("get:zenThemeMarketplaceExportSuccess".to_string());
    log.push("hidden:success-box:true".to_string());
    log.push("hidden:error-box:true".to_string());
    let caught = |log: &mut Vec<String>| {
        log.push(format!("error:{EXPORT_ERROR}"));
        log.push("hidden:error-box:false".to_string());
    };
    log.push("get_mods_json:2".to_string());
    if fail == FailStep::GetModsJson {
        caught(log);
        return;
    }
    log.push("create_picker:@mozilla.org/filepicker;1".to_string());
    if fail == FailStep::CreatePicker {
        caught(log);
        return;
    }
    log.push("init_picker:file-picker:Export Zen Mods".to_string());
    if fail == FailStep::InitPicker {
        caught(log);
        return;
    }
    log.push("default_string:file-picker:zen-mods-export".to_string());
    if fail == FailStep::DefaultString {
        caught(log);
        return;
    }
    log.push("default_extension:file-picker:json".to_string());
    if fail == FailStep::DefaultExtension {
        caught(log);
        return;
    }
    log.push("append_filter:file-picker:JSON Files:*.json".to_string());
    if fail == FailStep::AppendFilter {
        caught(log);
        return;
    }
    log.push("append_filters:file-picker".to_string());
    if fail == FailStep::AppendFilters {
        caught(log);
        return;
    }
    log.push("open_picker:file-picker".to_string());
    if fail == FailStep::OpenPicker {
        caught(log);
        return;
    }
    if result_ok {
        log.push("picker_file:file-picker".to_string());
        if file.is_some() {
            log.push("write_utf8:file-picker:chosen-path:{mods}".to_string());
            if fail == FailStep::WriteUtf8 {
                caught(log);
                return;
            }
            log.push("hidden:success-box:false".to_string());
        }
    }
}

fn run_domain_case(
    log: &Log,
    fail: FailStep,
    result_token: &str,
    return_ok_token: &str,
    return_replace_token: &str,
    file: Option<String>,
) {
    let mods_outcome = if fail == FailStep::GetModsJson {
        Err(())
    } else {
        Ok("{mods}".to_string())
    };
    let picker_outcome = if fail == FailStep::CreatePicker {
        Err(())
    } else {
        Ok("file-picker".to_string())
    };
    let open_outcome = if fail == FailStep::OpenPicker {
        Err(())
    } else {
        Ok(result_token.to_string())
    };
    let write_outcome = if fail == FailStep::WriteUtf8 {
        Err(())
    } else {
        Ok(())
    };
    let simple = |step: FailStep| if fail == step { Err(()) } else { Ok(()) };
    export_themes(
        get_element_handle(
            log,
            Some("error-box".to_string()),
            Some("success-box".to_string()),
        ),
        set_box_hidden_handle(log),
        get_mods_json_handle(log, mods_outcome),
        create_picker_handle(log, picker_outcome),
        init_picker_handle(log, simple(FailStep::InitPicker)),
        set_default_string_handle(log, simple(FailStep::DefaultString)),
        set_default_extension_handle(log, simple(FailStep::DefaultExtension)),
        append_filter_handle(log, simple(FailStep::AppendFilter)),
        append_filters_handle(log, simple(FailStep::AppendFilters)),
        open_picker_handle(log, open_outcome),
        picker_file_handle(log, file),
        write_utf8_handle(log, write_outcome),
        error_handle(log),
        return_ok_token.to_string(),
        return_replace_token.to_string(),
    );
}

#[test]
fn unit_happy_path_write_and_success() {
    // Observed contract (zen-settings.js:259-306, Q0014): the happy
    // path — boxes reset, picker configured, open result equals
    // returnOK, fp.file truthy: writeUTF8 of the serialized mods,
    // then the success box shown (:296-297). The XPCOM constants
    // (modeSave/filterAll/returnOK/returnReplace) and the Ci/Cc
    // globals are host-side opaque tokens.
    let log = new_log();
    run_domain_case(
        &log,
        FailStep::None,
        "returnOK",
        "returnOK",
        "returnReplace",
        Some("chosen-path".to_string()),
    );
    let mut expected = Vec::new();
    reference_export_themes(&mut expected, FailStep::None, true, Some("chosen-path"));
    assert_eq!(log.borrow().as_slice(), expected.as_slice());
}

#[test]
fn unit_guard_short_circuit_rejects() {
    // Guard shape (:291-295): (result === returnOK || result ===
    // returnReplace) && fp.file — a non-matching result short-circuits
    // BEFORE the file access (no picker_file call, no write, no
    // success, and NO catch); a matching result with a falsy file
    // still skips the write silently.
    let log_other = new_log();
    run_domain_case(
        &log_other,
        FailStep::None,
        "other",
        "returnOK",
        "returnReplace",
        Some("chosen-path".to_string()),
    );
    let entries = log_other.borrow();
    assert!(!entries.iter().any(|e| e.starts_with("picker_file")));
    assert!(!entries.iter().any(|e| e.starts_with("write_utf8")));
    assert!(!entries.iter().any(|e| e.starts_with("error")));
    assert_eq!(entries.len(), 12);
    let log_nofile = new_log();
    run_domain_case(
        &log_nofile,
        FailStep::None,
        "returnReplace",
        "returnOK",
        "returnReplace",
        None,
    );
    let mut expected = Vec::new();
    reference_export_themes(&mut expected, FailStep::None, true, None);
    assert_eq!(log_nofile.borrow().as_slice(), expected.as_slice());
}

#[test]
fn unit_catch_error_box_on_write_failure() {
    // Catch wiring (:299-305): a failure inside the try body routes
    // to the error message + error box shown; a writeUTF8 failure
    // skips the success write (:297 never runs).
    let log = new_log();
    run_domain_case(
        &log,
        FailStep::WriteUtf8,
        "returnOK",
        "returnOK",
        "returnReplace",
        Some("chosen-path".to_string()),
    );
    let mut expected = Vec::new();
    reference_export_themes(
        &mut expected,
        FailStep::WriteUtf8,
        true,
        Some("chosen-path"),
    );
    assert_eq!(log.borrow().as_slice(), expected.as_slice());
    let entries = log.borrow();
    assert!(!entries.iter().any(|e| e == "hidden:success-box:false"));
}

#[test]
fn contract_pinned_literals_and_order() {
    // Pin the verbatim strings the unit owns: the two box ids (failure
    // FIRST :260-262, success SECOND :263-265), the reversed hidden
    // reset, the serialize indent 2 (:272), the contract id
    // "@mozilla.org/filepicker;1" (:275), the picker title "Export Zen
    // Mods" (:279), defaultString "zen-mods-export" (:282),
    // defaultExtension "json" (:283), the filter pair "JSON Files"/
    // "*.json" (:284), and the catch message (:301).
    let log = new_log();
    run_domain_case(
        &log,
        FailStep::None,
        "returnOK",
        "returnOK",
        "returnReplace",
        Some("chosen-path".to_string()),
    );
    let entries = log.borrow();
    assert_eq!(entries[0], "get:zenThemeMarketplaceExportFailure");
    assert_eq!(entries[1], "get:zenThemeMarketplaceExportSuccess");
    assert_eq!(entries[2], "hidden:success-box:true");
    assert_eq!(entries[3], "hidden:error-box:true");
    assert_eq!(entries[4], "get_mods_json:2");
    assert_eq!(entries[5], "create_picker:@mozilla.org/filepicker;1");
    assert_eq!(entries[6], "init_picker:file-picker:Export Zen Mods");
    assert_eq!(entries[7], "default_string:file-picker:zen-mods-export");
    assert_eq!(entries[8], "default_extension:file-picker:json");
    assert_eq!(entries[9], "append_filter:file-picker:JSON Files:*.json");
    assert_eq!(entries[10], "append_filters:file-picker");
    assert_eq!(entries[11], "open_picker:file-picker");
    assert_eq!(entries[12], "picker_file:file-picker");
    assert_eq!(entries[13], "write_utf8:file-picker:chosen-path:{mods}");
    assert_eq!(entries[14], "hidden:success-box:false");
}

#[test]
fn edge_case_domain_vs_reference() {
    // Witness domain: fail step (10 positions, including none) x
    // guard result (returnOK/returnReplace/other) x file presence
    // (Some/None) = 60 combinations compared against the independent
    // reference model (catch routes, short-circuit and silent-skip
    // all re-derived).
    for fail in [
        FailStep::None,
        FailStep::GetModsJson,
        FailStep::CreatePicker,
        FailStep::InitPicker,
        FailStep::DefaultString,
        FailStep::DefaultExtension,
        FailStep::AppendFilter,
        FailStep::AppendFilters,
        FailStep::OpenPicker,
        FailStep::WriteUtf8,
    ] {
        for result_token in ["returnOK", "returnReplace", "other"] {
            for file in [Some("chosen-path".to_string()), None] {
                let log = new_log();
                run_domain_case(
                    &log,
                    fail,
                    result_token,
                    "returnOK",
                    "returnReplace",
                    file.clone(),
                );
                let mut expected = Vec::new();
                reference_export_themes(
                    &mut expected,
                    fail,
                    result_token != "other",
                    file.as_deref(),
                );
                assert_eq!(
                    log.borrow().as_slice(),
                    expected.as_slice(),
                    "domain ({fail:?}, {result_token}, file={})",
                    file.is_some()
                );
            }
        }
    }
}

#[test]
fn no_state_deterministic() {
    // No hidden state: two calls produce two identical happy-path
    // sequences; each call creates its own picker token through the
    // same host mechanism (no memoization, no carry-over).
    let log = new_log();
    run_domain_case(
        &log,
        FailStep::None,
        "returnOK",
        "returnOK",
        "returnReplace",
        Some("chosen-path".to_string()),
    );
    run_domain_case(
        &log,
        FailStep::None,
        "returnOK",
        "returnOK",
        "returnReplace",
        Some("chosen-path".to_string()),
    );
    let mut one = Vec::new();
    reference_export_themes(&mut one, FailStep::None, true, Some("chosen-path"));
    let mut two = one.clone();
    two.extend_from_slice(&one);
    assert_eq!(log.borrow().as_slice(), two.as_slice());
}

#[test]
fn adversarial_payloads_verbatim_no_panic() {
    // Security: adversarial tokens (serialized mods, file path) are
    // DATA recorded verbatim through the seams — the unit performs no
    // parsing, escaping or normalization; the literals never vary; no
    // panic on any token.
    let payloads = [
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "; rm -rf /",
        "\" OR 1=1 --",
        "../../etc/passwd",
        "\u{0}nul\u{0}",
        "\u{200B}zwsp",
    ];
    for payload in payloads {
        let log = new_log();
        let json_outcome = Ok(payload.to_string());
        let file = Some(payload.to_string());
        export_themes(
            get_element_handle(
                &log,
                Some("error-box".to_string()),
                Some("success-box".to_string()),
            ),
            set_box_hidden_handle(&log),
            get_mods_json_handle(&log, json_outcome),
            create_picker_handle(&log, Ok("file-picker".to_string())),
            init_picker_handle(&log, Ok(())),
            set_default_string_handle(&log, Ok(())),
            set_default_extension_handle(&log, Ok(())),
            append_filter_handle(&log, Ok(())),
            append_filters_handle(&log, Ok(())),
            open_picker_handle(&log, Ok("returnOK".to_string())),
            picker_file_handle(&log, file.clone()),
            write_utf8_handle(&log, Ok(())),
            error_handle(&log),
            "returnOK".to_string(),
            "returnReplace".to_string(),
        );
        let entries = log.borrow();
        assert_eq!(
            entries[13],
            format!("write_utf8:file-picker:{payload}:{payload}"),
            "path and json tokens verbatim"
        );
    }
}

// ---- P4 RETRO browser/components: per-branch tests for _exportThemes ----
// Host: marketplace.rs :256 (Q0014, zen-settings.js:259-306). Branches:
// the guard `(result === returnOK || result === returnReplace) &&
// fp.file` — both `||` arms write, a non-matching result short-circuits
// BEFORE the file access, a matching result with a falsy file skips the
// write silently (no catch); the per-step catch routing; and the
// defensive Option guards on the two boxes (JS `null.hidden` would throw
// — :267-268 sit OUTSIDE the try).

// Branch: the SECOND `||` arm — result === returnReplace writes + shows
// the success box (:291-298).
#[test]
fn branch_return_replace_writes() {
    let log = new_log();
    run_domain_case(
        &log,
        FailStep::None,
        "returnReplace",
        "returnOK",
        "returnReplace",
        Some("chosen-path".to_string()),
    );
    let mut expected = Vec::new();
    reference_export_themes(&mut expected, FailStep::None, true, Some("chosen-path"));
    assert_eq!(log.borrow().as_slice(), expected.as_slice());
}

// Branch: a non-matching result short-circuits BEFORE the file access —
// no picker_file call, no write, no success, and NO catch (:291-295).
#[test]
fn branch_result_other_short_circuits_before_file() {
    let log = new_log();
    run_domain_case(
        &log,
        FailStep::None,
        "other",
        "returnOK",
        "returnReplace",
        Some("chosen-path".to_string()),
    );
    let entries = log.borrow();
    assert_eq!(entries.len(), 12, "skeleton through open_picker only");
    assert!(
        !entries.iter().any(|e| e.starts_with("picker_file")
            || e.starts_with("write_utf8")
            || e.starts_with("error")
            || e == "hidden:success-box:false"),
        "non-matching result stops before the file guard"
    );
}

// Branch: matching result but fp.file falsy — the write is skipped
// SILENTLY (no error box, no catch) (:294-298).
#[test]
fn branch_no_file_silent_skip() {
    let log = new_log();
    run_domain_case(
        &log,
        FailStep::None,
        "returnOK",
        "returnOK",
        "returnReplace",
        None,
    );
    let mut expected = Vec::new();
    reference_export_themes(&mut expected, FailStep::None, true, None);
    let entries = log.borrow();
    assert_eq!(entries.as_slice(), expected.as_slice());
    assert!(
        !entries.iter().any(|e| e.starts_with("write_utf8")
            || e.starts_with("error")
            || e == "hidden:success-box:false"),
        "no file -> silent skip"
    );
}

// Branch: a writeUTF8 failure routes to the catch — error message +
// error box shown; the success write (:297) never runs.
#[test]
fn branch_write_err_no_success_write() {
    let log = new_log();
    run_domain_case(
        &log,
        FailStep::WriteUtf8,
        "returnOK",
        "returnOK",
        "returnReplace",
        Some("chosen-path".to_string()),
    );
    let entries = log.borrow();
    assert_eq!(entries.len(), 16);
    assert_eq!(entries[14], format!("error:{EXPORT_ERROR}"));
    assert_eq!(entries[15], "hidden:error-box:false");
    assert!(
        !entries.iter().any(|e| e == "hidden:success-box:false"),
        "success never shown on write failure"
    );
}

// Branch: EVERY per-step failure routes to the same catch tail — the
// error message + error box shown, success never shown.
#[test]
fn branch_catch_each_step_error_box() {
    for fail in [
        FailStep::GetModsJson,
        FailStep::CreatePicker,
        FailStep::InitPicker,
        FailStep::DefaultString,
        FailStep::DefaultExtension,
        FailStep::AppendFilter,
        FailStep::AppendFilters,
        FailStep::OpenPicker,
        FailStep::WriteUtf8,
    ] {
        let log = new_log();
        run_domain_case(
            &log,
            fail,
            "returnOK",
            "returnOK",
            "returnReplace",
            Some("chosen-path".to_string()),
        );
        let entries = log.borrow();
        assert_eq!(
            entries[entries.len() - 2],
            format!("error:{EXPORT_ERROR}"),
            "catch error for {fail:?}"
        );
        assert_eq!(
            entries[entries.len() - 1],
            "hidden:error-box:false",
            "catch tail for {fail:?}"
        );
        assert!(
            !entries.iter().any(|e| e == "hidden:success-box:false"),
            "no success for {fail:?}"
        );
    }
}

// Branch (defensive divergence, pinned): both boxes missing -> the port
// skips every hidden write silently; JS `successBox.hidden = true`
// (:267, outside the try) would throw a TypeError on null. The export
// body itself runs unchanged (the write still happens).
#[test]
fn branch_missing_boxes_skip_hidden_writes() {
    let log = new_log();
    export_themes(
        get_element_handle(&log, None, None),
        set_box_hidden_handle(&log),
        get_mods_json_handle(&log, Ok("{mods}".to_string())),
        create_picker_handle(&log, Ok("file-picker".to_string())),
        init_picker_handle(&log, Ok(())),
        set_default_string_handle(&log, Ok(())),
        set_default_extension_handle(&log, Ok(())),
        append_filter_handle(&log, Ok(())),
        append_filters_handle(&log, Ok(())),
        open_picker_handle(&log, Ok("returnOK".to_string())),
        picker_file_handle(&log, Some("chosen-path".to_string())),
        write_utf8_handle(&log, Ok(())),
        error_handle(&log),
        "returnOK".to_string(),
        "returnReplace".to_string(),
    );
    let entries = log.borrow();
    assert!(
        !entries.iter().any(|e| e.starts_with("hidden:")),
        "no hidden writes without boxes"
    );
    assert_eq!(entries.len(), 12, "2 gets + 10 body steps");
    assert!(entries.contains(&"write_utf8:file-picker:chosen-path:{mods}".to_string()));
    assert!(!entries.iter().any(|e| e.starts_with("error")));
}
