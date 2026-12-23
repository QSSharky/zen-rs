// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The ABOUT family wirings — INTEGRATION-130 (the zen-about.js
//! family — the nsZenAboutDialog class; slice 1: the «version /
//! build-info + URL getters» cluster: arch Q0397 + isRollingVersion
//! Q0398 + buildDate Q0399 + buildInfo Q0402 + releaseNotesURL
//! Q0404 + manualUpdateURL Q0405 + updateVersion Q0411 — SEVEN
//! DONE ports, the twenty trace cells). The family scout (the entry
//! carries it): the largest UNTRACED queue family after the routing
//! closure (21 DONE rows Q0396..Q0416 — one dedicated test bin per
//! port, the 165-witness pool); slices 2 (the updater lifecycle:
//! update / checkForUpdates / startDownload / stopUpdateChecks /
//! destroy / openLink) and 3 (the DOM-status cluster: initVersion /
//! initLinks / initUpdater / addEventListener / copyBuildInfo /
//! restartToUpdate / onUpdateStatus / show) ride the NEXT batches —
//! the family stays OPEN.
//!
//! The mirror: update_ops.rs carries ALL 21 ports; the lib.rs
//! ZenAbout stub (new / get_version / get_build_info) rides the
//! rewritten-rust inventory, NOT the queue rows — the stub
//! get_build_info placeholder diverges from the real buildInfo
//! getter (RECORDED, NOT fixed).
//!
//! The leg conventions (the b102-b129 house style — colon-joined,
//! flattened; EVERY seam call rides a leg, and the leg carries what
//! the port ACTUALLY passed — the VERBATIM literal pin):
//! - arch rides sysinfo_arch:{arch} (the Services.sysinfo.get("arch")
//!   read — :51, ALWAYS) + is64_bit:{bool} (the Services.appinfo.
//!   is64Bit read — :53, ONLY inside the family-list branch :52 —
//!   the wire reconstructs the VERBATIM control flow for the leg;
//!   the port reads the bool eagerly as a plain parameter — the
//!   host-supplied fact, the B071 precedent);
//! - update_version rides update_display_version:{version} (the
//!   displayVersion read — :214, ONLY when the update exists) +
//!   update_build_id:{build_id} (the buildID read — :216, ONLY when
//!   the version is rolling — the lazy-read shape);
//! - release_notes_url rides get_pref_type:{pref} +
//!   format_url_pref:{pref} (the app.releaseNotesURL.aboutDialog
//!   literal — :135/:137; the format leg ONLY when the pref type
//!   passes the INVALID guard :136);
//! - manual_update_url rides format_url_pref:{pref} (the
//!   app.update.url.manual literal — :147, ALWAYS; the catch path
//!   :148-150 folds to the empty string — the throws fact);
//! - is_rolling_version / build_date / build_info are PURE (no
//!   seams — the legs stay empty).
//!
//! The QUIRK class (recorded, NOT fixed):
//! - is_rolling_version: String.includes is CASE-SENSITIVE — "T"
//!   does NOT match (the witness pins "TT" — Latin 't' only);
//! - build_date: the UTF-16 slice domain — a short buildID yields
//!   EMPTY segments ("2026" -> "2026--"; "" -> "--"); the port
//!   clamps the UTF-16 units (the encode_utf16 mirror);
//! - arch: the family list is a case-sensitive exact match — "X86"
//!   passes through verbatim;
//! - build_info: the template literals do NOT escape — empty values
//!   leave the dangling separators ("  ()" / "Firefox " / "Build ID "
//!   / " ");
//! - update_version: the nullish guard answers BEFORE any property
//!   read; the buildID read stays lazy (rolling only);
//! - release_notes_url: NO try/catch (unlike manualUpdateURL — a
//!   throwing seam propagates; the asymmetry is the mirror record);
//! - manual_update_url: the catch payload `e` is UNUSED — E is
//!   ignored (the unwrap_or_default fold).
// ================================================================

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::about::{
    arch, build_date, build_info, is_rolling_version, manual_update_url, release_notes_url,
    update_version,
};
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

/// The string fact read (the panic form — the trace carries it).
fn f_str(call: &Value, key: &str) -> String {
    call.get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("the trace carries the string fact {key}"))
        .to_string()
}

fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .unwrap_or_else(|| panic!("the trace carries the bool fact {key}"))
}

/// The u64 read (the panic form — the trace carries it: the pref
/// type facts of the release-notes getter).
fn f_u64(call: &Value, key: &str) -> u64 {
    call[key]
        .as_u64()
        .unwrap_or_else(|| panic!("the trace carries the u64 fact {key}"))
}

/// The Option<String> read (null OR absent -> None — the update
/// carrier facts: the nullish guard answers BEFORE the display
/// reads, so the none cell carries no display facts).
fn f_opt_str(call: &Value, key: &str) -> Option<String> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_str()
                .unwrap_or_else(|| panic!("the trace carries the optional string {key}"))
                .to_string(),
        ),
    }
}

fn legs_empty() -> Vec<String> {
    Vec::new()
}

/// The Q0398 isRollingVersion wiring — the static twilight-version
/// classifier (the PURE body :65-67 — String.includes("t"), the
/// VERBATIM case-sensitive match at ANY position).
pub(in crate::host::equivalence) fn wire_about_is_rolling_version(spec: &TraceSpec) -> Verdict {
    let version = f_str(&spec.call, "version");
    let result = is_rolling_version(&version);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs_empty()),
    ]))
}

/// The Q0399 buildDate wiring — the static build-date formatter (the
/// PURE body :73-75 — the UTF-16 slice domain: the four/six/two-unit
/// segments; a short buildID yields EMPTY segments — the clamped
/// port mirror; the double-dash shape rides the trace).
pub(in crate::host::equivalence) fn wire_about_build_date(spec: &TraceSpec) -> Verdict {
    let build_id = f_str(&spec.call, "build_id");
    let result = build_date(&build_id);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs_empty()),
    ]))
}

/// The Q0397 arch wiring — the private architecture getter (the
/// TWO-READ body :50-56: the sysinfo_arch read ALWAYS (:51); the
/// is64Bit read ONLY inside the family-list branch (:52-53 — the
/// case-sensitive exact match; the port reads the bool eagerly as a
/// plain parameter — the wire reconstructs the VERBATIM :52 control
/// flow for the leg; the B071 host-fact precedent).
pub(in crate::host::equivalence) fn wire_about_arch(spec: &TraceSpec) -> Verdict {
    let sysinfo_arch = f_str(&spec.call, "sysinfo_arch");
    let is_64_bit = f_bool(&spec.call, "is_64_bit");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = arch(
        {
            let l = legs.clone();
            let a = sysinfo_arch.clone();
            move || {
                l.borrow_mut().push(format!("sysinfo_arch:{a}"));
                a
            }
        },
        is_64_bit,
    );
    if ["x86", "x86-64"].contains(&sysinfo_arch.as_str()) {
        legs.borrow_mut().push(format!("is64_bit:{is_64_bit}"));
    }
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0402 buildInfo wiring — the plain-text build summary getter
/// (the PURE body :115-122 — the FOUR template lines joined with
/// "\n"; the values pass through unescaped — the JS template
/// literals do not escape either; the host resolves the seven
/// Services reads into the flat parameters).
pub(in crate::host::equivalence) fn wire_about_build_info(spec: &TraceSpec) -> Verdict {
    let result = build_info(
        &f_str(&spec.call, "app_name"),
        &f_str(&spec.call, "version_display"),
        &f_str(&spec.call, "firefox_version"),
        &f_str(&spec.call, "arch"),
        &f_str(&spec.call, "app_build_id"),
        &f_str(&spec.call, "sysinfo_name"),
        &f_str(&spec.call, "sysinfo_version"),
    );
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs_empty()),
    ]))
}

/// The Q0411 updateVersion wiring — the private update-version
/// getter (the NULLISH guard :211-213 — no update -> "" BEFORE any
/// property read, so the none cell carries no display facts; the
/// displayVersion read :214; the buildID read :216 ONLY when the
/// version is rolling — the lazy-read shape the witness pins; the
/// append shape " ({date})" :216; the B carrier rides the house
/// "updater-token" String).
pub(in crate::host::equivalence) fn wire_about_update_version(spec: &TraceSpec) -> Verdict {
    let update = match &spec.call["update"] {
        Value::Null => None,
        _ => Some("updater-token".to_string()),
    };
    let display_version = f_opt_str(&spec.call, "display_version").unwrap_or_default();
    let build_id = f_opt_str(&spec.call, "build_id").unwrap_or_default();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = update_version(
        update,
        {
            let l = legs.clone();
            let d = display_version.clone();
            move |_u: &String| {
                l.borrow_mut().push(format!("update_display_version:{d}"));
                d
            }
        },
        {
            let l = legs.clone();
            let b = build_id.clone();
            move |_u: &String| {
                l.borrow_mut().push(format!("update_build_id:{b}"));
                b
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0404 releaseNotesURL wiring — the release-notes URL getter
/// (the TWO-READ body :134-143: the getPrefType read ALWAYS (:136,
/// the app.releaseNotesURL.aboutDialog literal :135 — the
/// PREF_INVALID host value rides the fact, NOT hardcoded: the
/// witness pins invalid=7 matching 7, not 8); the formatURLPref
/// read ONLY when the pref type passes the guard; the
/// "about:blank" exact-match filter :138; NO try/catch — a throwing
/// seam propagates (unlike manualUpdateURL — the asymmetry is the
/// mirror record)).
pub(in crate::host::equivalence) fn wire_about_release_notes_url(spec: &TraceSpec) -> Verdict {
    let pref_type = f_u64(&spec.call, "pref_type") as u32;
    let pref_invalid = f_u64(&spec.call, "pref_invalid") as u32;
    let url = f_str(&spec.call, "url");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = release_notes_url(
        {
            let l = legs.clone();
            move |pref: &str| {
                l.borrow_mut().push(format!("get_pref_type:{pref}"));
                pref_type
            }
        },
        pref_invalid,
        {
            let l = legs.clone();
            let u = url.clone();
            move |pref: &str| {
                l.borrow_mut().push(format!("format_url_pref:{pref}"));
                u
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0405 manualUpdateURL wiring — the manual-update URL getter
/// (the TRY/CATCH body :145-151: the formatURLPref read ALWAYS (the
/// app.update.url.manual literal :147); the catch path folds to the
/// empty string (:148-150) — the trace carries the throws fact; the
/// catch payload `e` is UNUSED — E is ignored).
pub(in crate::host::equivalence) fn wire_about_manual_update_url(spec: &TraceSpec) -> Verdict {
    let url = f_str(&spec.call, "url");
    let throws = f_bool(&spec.call, "throws");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = manual_update_url({
        let l = legs.clone();
        let u = url.clone();
        move |pref: &str| {
            l.borrow_mut().push(format!("format_url_pref:{pref}"));
            if throws {
                Err("the trace carries the throwing seam".to_string())
            } else {
                Ok(u)
            }
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
