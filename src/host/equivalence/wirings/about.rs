// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The ABOUT family wirings — INTEGRATION-130/131/132 (the
//! zen-about.js family — the nsZenAboutDialog class; slice 1: the
//! «version / build-info + URL getters» cluster: arch Q0397 +
//! isRollingVersion Q0398 + buildDate Q0399 + buildInfo Q0402 +
//! releaseNotesURL Q0404 + manualUpdateURL Q0405 + updateVersion
//! Q0411 — SEVEN DONE ports, the twenty trace cells; slice 2: the
//! updater lifecycle — destroy Q0396 + openLink Q0407 +
//! stopUpdateChecks Q0409 + update Q0410 + checkForUpdates Q0412 +
//! startDownload Q0413 — SIX DONE ports, the fourteen trace
//! cells; slice 3a: the DOM wiring — initVersion Q0400 +
//! addEventListener Q0401 + copyBuildInfo Q0403 + initLinks Q0406
//! — FOUR DONE ports, the sixteen trace cells). The family scout
//! (the entry carries it): the largest UNTRACED queue family after
//! the routing closure (21 DONE rows Q0396..Q0416 — one dedicated
//! test bin per port, the 165-witness pool); slice 3b-i (the
//! updater UI: initUpdater Q0408 + show Q0416 +
//! restartToUpdate Q0414 — THREE DONE ports, the fifteen
//! trace cells); slice 3b-ii (the status machine:
//! onUpdateStatus Q0415 — the twenty-two trace cells) CLOSES
//! the family (21/21 DONE rows).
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
//!   seams — the legs stay empty);
//! - check_for_updates / start_download (slice 2) ride check /
//!   allow_update_download (the OPTIONAL-CHAINING legs :221-223 /
//!   :225-227 — the ZERO-argument seams ride ONLY when the updater
//!   exists; the null updater short-circuits — no leg; the
//!   tail_seams.rs TailAction::Check/StartDownload precedent);
//! - stop_update_checks / destroy (slice 2) ride remove_listener +
//!   stop + clear_updater (the THREE-leg trio ONLY when the updater
//!   exists — the guard :197-199 short-circuits BEFORE the reads;
//!   the clear_updater leg models the null-assign :202; the
//!   listener identity rides host-side — the port seams take ZERO
//!   arguments, so the legs ride zero-arg); destroy adds
//!   clear_timeout (the :47 window.clearTimeout — ALWAYS, the timer
//!   handle internal);
//! - update (slice 2) rides get_update:{token} (the `?.`
//!   short-circuit :206 — the null updater NEVER reaches the
//!   property read — no leg; the "update-of:{token}" fixture
//!   convention mirrors the witness);
//! - open_link (slice 2) rides open_trusted_link_in:{url}:tab (the
//!   VERBATIM "tab" literal rides the leg — the falsy domain: the
//!   JS !url (null/undefined/"") converges with the port Option +
//!   is_empty; the empty/null answer with ZERO legs);
//! - init_version (slice 3a) rides is_rolling:{app_version} (the
//!   :84 read — ALWAYS) + build_date:{app_build_id} (the :85
//!   read — ONLY the rolling branch) + attrs:{element}:{l10n_id}
//!   (the TWO :88-97 rows — the VERBATIM id pin; the witness log
//!   format — the args pass-through rides the witness) +
//!   listener:{element} (the :99 registration — ALWAYS) +
//!   collapsed:{bool} + copy (the click-handler cells :100-101 —
//!   the fire_click fact);
//! - add_event_listener (slice 3a) — registration fires NOTHING
//!   (the witness pins the empty log); the handler rides
//!   prevent_default:{key} + copy_build_info (the :105-107
//!   activation — the keys "Enter" and " " are == EXACT, NOT
//!   includes; the near-miss key fires nothing — the SILENCE
//!   cell); the result carries the pushed record's event type (the
//!   VERBATIM "keydown" :104 — the wire surfaces it as the
//!   observed result, the registration itself riding no leg);
//! - copy_build_info (slice 3a) rides copy:{info} and the trio
//!   hint_hidden:false / clear_timer / arm:{ms} (the :125-131
//!   order — the COPIED_HINT_MS 1500 VERBATIM :24) + the parked
//!   callback hint_hidden:true (the fire_timer fact — the :130
//!   arrow runs exactly once — the witness pins the single run);
//! - init_links (slice 3a) rides the branch leg href_set:{url} (the
//!   :156-157 truthy) / release_notes_removed (the :159 empty) +
//!   click_listener_added (the :163 registration — ALWAYS, even
//!   with the empty url); the handler guards ride SILENT (closest
//!   None / button != 0 — the single :165-167 guard, the absent
//!   prevent/open legs pin them); the left click on a link rides
//!   prevent_default + open:{target}:{url} (the :168-169 order —
//!   the open_link delegation, "tab" VERBATIM);
//! - init_updater (slice 3b-i) rides section_hidden:true (the
//!   guard :181-184 — ONLY the !MOZ_UPDATER answer; the result
//!   null then) + click_listener_added (:185-187) +
//!   updater_created (:189) + listener_made (:190-191) +
//!   listener_added (:192) + check (:193) + action_fired:{n}
//!   (the click with an action — the ?.() at click time) +
//!   listener_fired (the update listener fires); the result
//!   carries "updater" (the created object) or null (the guard);
//! - show (slice 3b-i) rides section_hidden:false +
//!   section_state:{state} (ALWAYS — :389-390) +
//!   text_hidden:{bool} + text_l10n:{id}:{args} / text_cleared
//!   (:393-399) + button_hidden:{bool} + button_l10n:{id}
//!   (:401-406) + primary_toggled:{bool} (:407) +
//!   button_focused (:409 — ONLY primary); the result carries
//!   "action-set" when the #buttonAction slot (:402) took the
//!   action, null when the slot nulled;
//! - restart_to_update (slice 3b-i) rides
//!   show_restarting:{section}:{text_id} (:234) +
//!   notify_quit_requested:{contract}:{topic}:{reason} (the
//!   THREE literals VERBATIM :236-243) + safe_restart:{flag}
//!   (:249) + startup_quit:{flag} (the flags OR-ed — bitwise
//!   OR, NOT summed :254) + status:{n} (the READY_FOR_RESTART
//!   answer — :245/:257); the guard :231-233 answers BEFORE
//!   the show row (the silent cell);
//! - on_update_status (slice 3b-ii) rides the row composite
//!   show:{state}:text:{id}:args:{args}:button:{id}:action:
//!   {action}:primary:{bool} (the show-row shape — ONE leg per
//!   row call; the sentinels none/{} + the describe_action
//!   words check/download/manual-url/restart/details) + the
//!   version + transfer:{progress}:{max} + delay:{ms} +
//!   resolve:{delay} + hide:{id} legs; the result carries
//!   last:{status} (the :538 assignment BEFORE the switch).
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
//!   ignored (the unwrap_or_default fold);
//! - stop_update_checks: the guard answers BEFORE the reads (the
//!   zero-leg absent cell); the null-assign :202 rides as the
//!   third leg (the port seam triple);
//! - destroy: the delegation shape — the stop trio + clear_timeout;
//!   the clear_timeout leg rides ALWAYS (even with the absent
//!   updater — the :47 unconditional call; the witness pins it);
//! - open_link: the falsy-domain convergence (the JS !url guard
//!   corresponds to the port Option + is_empty; the whitespace url
//!   truthy/non-empty — the match rides the whitespace cell);
//! - update: the "update-of:{token}" fixture convention — the
//!   getter returns the property value, NOT the updater (the trace
//!   pins the distinction);
//! - add_event_listener (slice 3a): the activation keys are ==
//!   EXACT (NOT includes — the near-miss "Enter " fires nothing);
//! - init_links (slice 3a): the listener registers EVEN with the
//!   empty url (the branch and the registration are independent —
//!   the :154-170 shape);
//! - init_version (slice 3a): the rolling branch swaps BOTH the
//!   l10n id (the twilight suffix) AND the args isodate (the
//!   :83-87 carrier — the firefox row carries the SAME args, the
//!   isodate rides along too); the stable branch NEVER reads
//!   build_date;
//! - copy_build_info (slice 3a): the hint timer re-arms on EVERY
//!   copy (the :128 clear precedes the :129 arm — the stale timer
//!   dies; COPIED_HINT_MS rides VERBATIM);
//! - init_updater (slice 3b-i): the click handler reads the
//!   CURRENT #buttonAction at CLICK time (the ?.() :187 — a
//!   nullish action is a silent no-op; repeated clicks with the
//!   same action fire each time);
//! - show (slice 3b-i): the falsy textId domain — the JS !textId
//!   (null/undefined/"") converges with the port Option +
//!   is_empty; the button_action quirk — a buttonId present with
//!   a nullish action assigns undefined (JS), modelled as None
//!   (the :402 domain);
//! - restart_to_update (slice 3b-i): the quit flags are OR-ed,
//!   NOT summed (:254 — 1 | 3 = 3, not 4); the state guard
//!   :231-233 answers BEFORE everything (the silent cell);
//! - on_update_status (slice 3b-ii): lastStatus rides BEFORE the
//!   switch (:538); the deferred up-to-date guard reads the
//!   FIRE-time lastStatus (the JS .then — the port callback
//!   takes it); a null checkingDelay throws (the port panics —
//!   the traces preset the delay); the downloading empty-args
//!   fallback is progress 0 + selectedPatch?.size ?? -1 (the ??
//!   coalescing: None -> -1, NOT None); the unsupported
//!   detailsURL falsy domain ("" -> the button null, the action
//!   carries the URL eagerly); NO_UPDATER and default share the
//!   hide body (an unknown status hides too).
// ================================================================

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::about::{
    add_event_listener, arch, build_date, build_info, check_for_updates, copy_build_info, destroy,
    init_links, init_updater, init_version, is_rolling_version, manual_update_url,
    on_update_status, open_link, release_notes_url, restart_to_update, show, start_download,
    stop_update_checks, update, update_version, ShowOptions, UpdateAction, UpdateRow,
    UpdateStatusIds, UpdateTextArgs, VersionArgs, VersionKeyListener,
};
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

/// The updater-seam trio (removeListener + stop + the null-assign
/// — the port's UpdateCheckSeams shape); the alias keeps the wire's
/// updater binding OFF the clippy::type_complexity lint (the
/// selector_ops ListenerBox precedent).
type AboutUpdaterSeams<'a> = (&'a dyn Fn(), &'a dyn Fn(), &'a dyn Fn());

/// The trace-carried click event for the Q0406 link handler — the
/// href + button facts ride the call (the witness FakeEvent shape).
struct LinkClickEvent {
    href: Option<String>,
    button: i32,
}

/// The parked version-click handler slot (Q0400) — the
/// type_complexity hygiene (the selector_ops ListenerBox precedent).
type AboutClickSlot = Rc<RefCell<Option<Box<dyn FnMut() + 'static>>>>;

/// The parked copy-hint timer callback slot (Q0403).
type AboutTimerSlot = Rc<RefCell<Option<Box<dyn FnOnce() + 'static>>>>;

/// The parked link click-handler slot (Q0406).
type AboutLinkClickSlot = Rc<RefCell<Option<Box<dyn FnMut(&mut LinkClickEvent) + 'static>>>>;

/// The parked checking-delay continuation slot (Q0415) — the
/// type_complexity hygiene (the AboutClickSlot precedent).
type AboutDeferredSlot = Rc<RefCell<Option<Box<dyn FnOnce(Option<u32>) + 'static>>>>;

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

/// The Q0412 checkForUpdates wiring — the check trigger (the
/// OPTIONAL-CHAINING leg :221-223 — the ZERO-argument check seam
/// rides ONLY when the updater exists; the null updater
/// short-circuits — no leg; the tail_seams.rs TailAction::Check
/// precedent).
pub(in crate::host::equivalence) fn wire_about_check_for_updates(spec: &TraceSpec) -> Verdict {
    let present = !spec.call["updater"].is_null();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let checker = {
        let l = legs.clone();
        move || l.borrow_mut().push("check".to_string())
    };
    check_for_updates(if present { Some(&checker) } else { None });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0413 startDownload wiring — the download trigger (the
/// OPTIONAL-CHAINING leg :225-227 — the ZERO-argument
/// allow_update_download seam (the JS allowUpdateDownload
/// VERBATIM) rides ONLY when the updater exists; the null updater
/// short-circuits — no leg; the tail_seams.rs TailAction::
/// StartDownload precedent).
pub(in crate::host::equivalence) fn wire_about_start_download(spec: &TraceSpec) -> Verdict {
    let present = !spec.call["updater"].is_null();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let allow = {
        let l = legs.clone();
        move || l.borrow_mut().push("allow_update_download".to_string())
    };
    start_download(if present { Some(&allow) } else { None });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0410 update wiring — the update-getter (the `?.`
/// short-circuit :206 — the null updater NEVER reaches the
/// property read — no leg; the get_update seam models the property
/// read; the "update-of:{token}" fixture convention mirrors the
/// witness — the getter returns the property value, NOT the
/// updater; the B carrier rides the house "updater-token" String).
pub(in crate::host::equivalence) fn wire_about_update(spec: &TraceSpec) -> Verdict {
    let updater = match &spec.call["updater"] {
        Value::Null => None,
        _ => Some("updater-token".to_string()),
    };
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = update(updater, {
        let l = legs.clone();
        move |u: &String| {
            l.borrow_mut().push(format!("get_update:{u}"));
            format!("update-of:{u}")
        }
    });
    let observed = legs.borrow().clone();
    let result_json = match &result {
        Some(v) => Value::from(v.as_str()),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0409 stopUpdateChecks wiring — the updater teardown (the
/// GUARD :197-199 answers BEFORE the reads — the zero-leg absent
/// cell; the THREE-leg trio ONLY when the updater exists:
/// remove_listener + stop + clear_updater — the clear_updater leg
/// models the null-assign :202; the listener identity rides
/// host-side — the port seams take ZERO arguments, so the legs
/// ride zero-arg).
pub(in crate::host::equivalence) fn wire_about_stop_update_checks(spec: &TraceSpec) -> Verdict {
    let present = !spec.call["updater"].is_null();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let remove_listener = {
        let l = legs.clone();
        move || l.borrow_mut().push("remove_listener".to_string())
    };
    let stop = {
        let l = legs.clone();
        move || l.borrow_mut().push("stop".to_string())
    };
    let clear_updater = {
        let l = legs.clone();
        move || l.borrow_mut().push("clear_updater".to_string())
    };
    let updater: Option<AboutUpdaterSeams<'_>> = if present {
        Some((&remove_listener, &stop, &clear_updater))
    } else {
        None
    };
    stop_update_checks(updater);
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0396 destroy wiring — the dialog teardown (the DELEGATION
/// shape :45-48 — the stop trio (ONLY when the updater exists —
/// the Q0409 guard) + clear_timeout (the :47 window.clearTimeout —
/// ALWAYS, the timer handle internal — zero-arg; the absent
/// updater still clears the timer — the witness pins it)).
pub(in crate::host::equivalence) fn wire_about_destroy(spec: &TraceSpec) -> Verdict {
    let present = !spec.call["updater"].is_null();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let remove_listener = {
        let l = legs.clone();
        move || l.borrow_mut().push("remove_listener".to_string())
    };
    let stop = {
        let l = legs.clone();
        move || l.borrow_mut().push("stop".to_string())
    };
    let clear_updater = {
        let l = legs.clone();
        move || l.borrow_mut().push("clear_updater".to_string())
    };
    let clear_copied_timer = {
        let l = legs.clone();
        move || l.borrow_mut().push("clear_timeout".to_string())
    };
    let updater: Option<AboutUpdaterSeams<'_>> = if present {
        Some((&remove_listener, &stop, &clear_updater))
    } else {
        None
    };
    destroy(updater, clear_copied_timer);
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0407 openLink wiring — the trusted-link opener (the
/// falsy-domain convergence: the JS !url (null/undefined/"")
/// converges with the port Option + is_empty — the empty/null
/// answer with ZERO legs; the VERBATIM "tab" literal rides the
/// leg; the whitespace url — truthy in JS AND non-empty in the
/// port — the match rides the whitespace cell).
pub(in crate::host::equivalence) fn wire_about_open_link(spec: &TraceSpec) -> Verdict {
    let url = f_opt_str(&spec.call, "url");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    open_link(url.as_deref(), {
        let l = legs.clone();
        move |value: &str, target: &str| {
            l.borrow_mut()
                .push(format!("open_trusted_link_in:{value}:{target}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0400 initVersion wiring — the version-row initialiser (the
/// :84 is_rolling read ALWAYS; the :85 build_date read ONLY the
/// rolling branch — the twilight id + the isodate carrier :83-87;
/// the TWO attrs rows :88-97 — the element ids VERBATIM (the
/// witness log format — the args pass-through rides the witness);
/// the :99 click listener — ALWAYS; the click handler :100-101 —
/// the collapsed read + the copy; the fire_click fact runs it).
pub(in crate::host::equivalence) fn wire_about_init_version(spec: &TraceSpec) -> Verdict {
    let version_display = f_str(&spec.call, "version_display");
    let firefox_version = f_str(&spec.call, "firefox_version");
    let arch_value = f_str(&spec.call, "arch");
    let app_version = f_str(&spec.call, "app_version");
    let app_build_id = f_str(&spec.call, "app_build_id");
    let rolling = f_bool(&spec.call, "rolling");
    let build_date_value = if rolling {
        f_str(&spec.call, "build_date_value")
    } else {
        String::new()
    };
    let fire_click = f_bool(&spec.call, "fire_click");
    let collapsed = if fire_click {
        f_bool(&spec.call, "collapsed")
    } else {
        false
    };
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let slot: AboutClickSlot = Rc::new(RefCell::new(None));
    init_version(
        &version_display,
        &firefox_version,
        &arch_value,
        &app_version,
        &app_build_id,
        {
            let l = legs.clone();
            move |version: &str| {
                l.borrow_mut().push(format!("is_rolling:{version}"));
                rolling
            }
        },
        {
            let l = legs.clone();
            let value = build_date_value.clone();
            move |build_id: &str| {
                l.borrow_mut().push(format!("build_date:{build_id}"));
                value.clone()
            }
        },
        {
            let l = legs.clone();
            move |element_id: &str, l10n_id: &str, _args: &VersionArgs| {
                l.borrow_mut().push(format!("attrs:{element_id}:{l10n_id}"));
            }
        },
        {
            let l = legs.clone();
            let s = slot.clone();
            move |element_id: &str, handler: Box<dyn FnMut() + 'static>| {
                l.borrow_mut().push(format!("listener:{element_id}"));
                *s.borrow_mut() = Some(handler);
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push(format!("collapsed:{collapsed}"));
                collapsed
            }
        },
        {
            let l = legs.clone();
            move || l.borrow_mut().push("copy".to_string())
        },
    );
    if fire_click {
        if let Some(handler) = slot.borrow_mut().as_mut() {
            handler();
        }
    }
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0401 addEventListener wiring — the version keydown
/// registration (the :104-109 listener — registration fires
/// NOTHING; the :105 activation keys "Enter" and " " are ==
/// EXACT, NOT includes; the :106-107 order prevent_default THEN
/// copy_build_info; the result carries the pushed record's event
/// type — the VERBATIM "keydown" :104).
pub(in crate::host::equivalence) fn wire_about_add_event_listener(spec: &TraceSpec) -> Verdict {
    let event_type = f_str(&spec.call, "event_type");
    let key = f_opt_str(&spec.call, "key");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let mut listeners: Vec<VersionKeyListener<String>> = Vec::new();
    add_event_listener(
        &mut listeners,
        event_type,
        |event: &String| event.clone(),
        {
            let l = legs.clone();
            move |event: &mut String| l.borrow_mut().push(format!("prevent_default:{event}"))
        },
        {
            let l = legs.clone();
            move || l.borrow_mut().push("copy_build_info".to_string())
        },
    );
    if let Some(key) = key {
        let mut event = key;
        for listener in listeners.iter_mut() {
            (listener.handler)(&mut event);
        }
    }
    let observed = legs.borrow().clone();
    let result = match listeners.last() {
        Some(record) => Value::from(record.event_type.as_str()),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0403 copyBuildInfo wiring — the copy-and-hint sequence
/// (the :125-131 order: copy_string THEN set_hint_hidden(false)
/// THEN clear_copied_timer THEN arm_timeout — the COPIED_HINT_MS
/// 1500 VERBATIM :24; the parked callback :130 hides the hint —
/// the fire_timer fact runs it exactly once — the witness pins
/// the single run).
pub(in crate::host::equivalence) fn wire_about_copy_build_info(spec: &TraceSpec) -> Verdict {
    let build_info = f_str(&spec.call, "build_info");
    let fire_timer = f_bool(&spec.call, "fire_timer");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let slot: AboutTimerSlot = Rc::new(RefCell::new(None));
    copy_build_info(
        &build_info,
        true,
        {
            let l = legs.clone();
            move |info: &str| l.borrow_mut().push(format!("copy:{info}"))
        },
        {
            let l = legs.clone();
            move |hint: &mut bool, hidden: bool| {
                l.borrow_mut().push(format!("hint_hidden:{hidden}"));
                *hint = hidden;
            }
        },
        {
            let l = legs.clone();
            move || l.borrow_mut().push("clear_timer".to_string())
        },
        {
            let l = legs.clone();
            let s = slot.clone();
            move |ms: u64, callback: Box<dyn FnOnce() + 'static>| {
                l.borrow_mut().push(format!("arm:{ms}"));
                *s.borrow_mut() = Some(callback);
            }
        },
    );
    if fire_timer {
        let callback = slot.borrow_mut().take().expect("the armed callback");
        callback();
    }
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0406 initLinks wiring — the release-notes href + the
/// content click delegation (the :156-159 branch — the empty url
/// removes, the truthy sets the href; the :163 listener — ALWAYS;
/// the handler guards :164-167 ride SILENT — closest None /
/// button != 0; the left click on a link :168-169 —
/// prevent_default THEN the open_link delegation, "tab" VERBATIM).
pub(in crate::host::equivalence) fn wire_about_init_links(spec: &TraceSpec) -> Verdict {
    let url = f_str(&spec.call, "release_notes_url");
    let fire_click = f_bool(&spec.call, "fire_click");
    let click_href = f_opt_str(&spec.call, "click_href");
    let click_button = if fire_click {
        f_u64(&spec.call, "click_button") as i32
    } else {
        0
    };
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let slot: AboutLinkClickSlot = Rc::new(RefCell::new(None));
    init_links(
        &url,
        &mut (),
        {
            let l = legs.clone();
            move |_: &mut (), value: &str| l.borrow_mut().push(format!("href_set:{value}"))
        },
        {
            let l = legs.clone();
            move |_: &mut ()| l.borrow_mut().push("release_notes_removed".to_string())
        },
        &mut (),
        {
            let l = legs.clone();
            let s = slot.clone();
            move |_: &mut (), handler: Box<dyn FnMut(&mut LinkClickEvent) + 'static>| {
                l.borrow_mut().push("click_listener_added".to_string());
                *s.borrow_mut() = Some(handler);
            }
        },
        |event: &LinkClickEvent| event.href.clone(),
        |event: &LinkClickEvent| event.button,
        {
            let l = legs.clone();
            move |_: &mut LinkClickEvent| l.borrow_mut().push("prevent_default".to_string())
        },
        {
            let l = legs.clone();
            move |value: &str, target: &str| l.borrow_mut().push(format!("open:{target}:{value}"))
        },
    );
    if fire_click {
        if let Some(handler) = slot.borrow_mut().as_mut() {
            handler(&mut LinkClickEvent {
                href: click_href,
                button: click_button,
            });
        }
    }
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0408 initUpdater wiring — the updater initialiser (the
/// guard :181-184 — !MOZ_UPDATER hides the section and the
/// answer is None; the click listener :185-187 — the ?.() on
/// the CURRENT #buttonAction at click time; the creation
/// :189-193 — created, listener made, added, check; the
/// result carries "updater" (the created object) or null (the
/// guard answer)).
pub(in crate::host::equivalence) fn wire_about_init_updater(spec: &TraceSpec) -> Verdict {
    let moz_updater = f_bool(&spec.call, "moz_updater");
    let action_mode = spec.call["action_mode"].as_u64();
    let fire_click = f_bool(&spec.call, "fire_click");
    let fire_listener = f_bool(&spec.call, "fire_listener");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let click_slot: AboutClickSlot = Rc::new(RefCell::new(None));
    let listener_slot: AboutClickSlot = Rc::new(RefCell::new(None));
    let updater = init_updater(
        moz_updater,
        &mut (),
        {
            let l = legs.clone();
            move |_: &mut (), hidden: bool| l.borrow_mut().push(format!("section_hidden:{hidden}"))
        },
        &mut (),
        {
            let l = legs.clone();
            let slot = click_slot.clone();
            move |_: &mut (), handler: Box<dyn FnMut() + 'static>| {
                l.borrow_mut().push("click_listener_added".to_string());
                *slot.borrow_mut() = Some(handler);
            }
        },
        {
            let l = legs.clone();
            move || match action_mode {
                None => None,
                Some(n) => {
                    let inner = l.clone();
                    Some(Box::new(move || {
                        inner.borrow_mut().push(format!("action_fired:{n}"))
                    }))
                }
            }
        },
        {
            let l = legs.clone();
            move || l.borrow_mut().push("updater_created".to_string())
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("listener_made".to_string());
                let inner = l.clone();
                Box::new(move || inner.borrow_mut().push("listener_fired".to_string()))
            }
        },
        {
            let l = legs.clone();
            let slot = listener_slot.clone();
            move |_: &mut (), handler: Box<dyn FnMut() + 'static>| {
                l.borrow_mut().push("listener_added".to_string());
                *slot.borrow_mut() = Some(handler);
            }
        },
        {
            let l = legs.clone();
            move |_: &mut ()| l.borrow_mut().push("check".to_string())
        },
    );
    if fire_click {
        if let Some(click) = click_slot.borrow_mut().as_mut() {
            click();
        }
    }
    if fire_listener {
        if let Some(listener) = listener_slot.borrow_mut().as_mut() {
            listener();
        }
    }
    let observed = legs.borrow().clone();
    let result = if updater.is_some() {
        Value::from("updater")
    } else {
        Value::Null
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0416 show wiring — the update-row painter (the section
/// ALWAYS unhidden + dataset.state :389-390; the text :393-399
/// — hidden = !textId, the l10n set or the element cleared; the
/// #buttonAction slot :402 — buttonId ? action : null; the
/// button :403-406; the primary toggle :407 + the focus :409 —
/// ONLY primary; the result carries "action-set" when the slot
/// took the action, null when the slot nulled).
pub(in crate::host::equivalence) fn wire_about_show(spec: &TraceSpec) -> Verdict {
    let state = f_str(&spec.call, "state");
    let text_id = f_opt_str(&spec.call, "text_id");
    let text_args = f_str(&spec.call, "text_args");
    let button_id = f_opt_str(&spec.call, "button_id");
    let has_action = f_bool(&spec.call, "has_action");
    let primary = f_bool(&spec.call, "primary");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let mut button_action: Option<Box<dyn FnMut() + 'static>> = None;
    show(
        &state,
        ShowOptions {
            text_id: text_id.as_deref(),
            text_args: &text_args,
            button_id: button_id.as_deref(),
            action: if has_action {
                let l = legs.clone();
                Some(Box::new(move || {
                    l.borrow_mut().push("action_body".to_string())
                }))
            } else {
                None
            },
            primary,
        },
        &mut (),
        {
            let l = legs.clone();
            move |_: &mut (), hidden: bool| l.borrow_mut().push(format!("section_hidden:{hidden}"))
        },
        {
            let l = legs.clone();
            move |_: &mut (), value: &str| l.borrow_mut().push(format!("section_state:{value}"))
        },
        &mut (),
        {
            let l = legs.clone();
            move |_: &mut (), hidden: bool| l.borrow_mut().push(format!("text_hidden:{hidden}"))
        },
        {
            let l = legs.clone();
            move |_: &mut (), id: &str, args: &String| {
                l.borrow_mut().push(format!("text_l10n:{id}:{args}"))
            }
        },
        {
            let l = legs.clone();
            move |_: &mut ()| l.borrow_mut().push("text_cleared".to_string())
        },
        &mut (),
        &mut button_action,
        {
            let l = legs.clone();
            move |_: &mut (), hidden: bool| l.borrow_mut().push(format!("button_hidden:{hidden}"))
        },
        {
            let l = legs.clone();
            move |_: &mut (), id: &str| l.borrow_mut().push(format!("button_l10n:{id}"))
        },
        {
            let l = legs.clone();
            move |_: &mut (), flag: bool| l.borrow_mut().push(format!("primary_toggled:{flag}"))
        },
        {
            let l = legs.clone();
            move |_: &mut ()| l.borrow_mut().push("button_focused".to_string())
        },
    );
    let observed = legs.borrow().clone();
    let result = if button_action.is_some() {
        Value::from("action-set")
    } else {
        Value::Null
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0414 restartToUpdate wiring — the restart flow (the
/// state guard :231-233 — anything but STATE_PENDING answers
/// BEFORE the show row; the restarting row :234 (the family
/// show B070); the cancelQuit carrier :236-243 — the THREE
/// literals VERBATIM; .data set -> READY_FOR_RESTART and stop
/// :244-247; the safe mode :248-251; the quit flags OR-ed
/// :252-258 — a failed quit -> READY_FOR_RESTART).
pub(in crate::host::equivalence) fn wire_about_restart_to_update(spec: &TraceSpec) -> Verdict {
    let aus_current_state = f_u64(&spec.call, "aus_current_state") as u32;
    let state_pending = f_u64(&spec.call, "state_pending") as u32;
    let cancel_data = f_bool(&spec.call, "cancel_data");
    let in_safe_mode = f_bool(&spec.call, "in_safe_mode");
    let quit_result = f_bool(&spec.call, "quit_result");
    let e_attempt_quit = f_u64(&spec.call, "e_attempt_quit") as u32;
    let e_restart = f_u64(&spec.call, "e_restart") as u32;
    let ready_for_restart_status = f_u64(&spec.call, "ready_for_restart_status") as u32;
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    restart_to_update(
        aus_current_state,
        state_pending,
        {
            let l = legs.clone();
            move |section: &str, text_id: &str| {
                l.borrow_mut()
                    .push(format!("show_restarting:{section}:{text_id}"))
            }
        },
        {
            let l = legs.clone();
            move |contract: &str, topic: &str, reason: &str| {
                l.borrow_mut()
                    .push(format!("notify_quit_requested:{contract}:{topic}:{reason}"));
                cancel_data
            }
        },
        in_safe_mode,
        e_attempt_quit,
        e_restart,
        {
            let l = legs.clone();
            move |flag: u32| l.borrow_mut().push(format!("safe_restart:{flag}"))
        },
        {
            let l = legs.clone();
            move |flag: u32| {
                l.borrow_mut().push(format!("startup_quit:{flag}"));
                quit_result
            }
        },
        ready_for_restart_status,
        {
            let l = legs.clone();
            move |status: u32| l.borrow_mut().push(format!("status:{status}"))
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0415 onUpdateStatus wiring — the status machine (the
/// lastStatus assignment :538 rides BEFORE the switch; the
/// fifteen branches :271-374; the NO_UPDATER/default shared hide
/// body; the result carries last:{status}). The STATUS ids ride
/// as the host fixture values 31-45 (the witness host_ids
/// precedent — the port compares against the constants it is
/// given, never hard-coded numbers).
pub(in crate::host::equivalence) fn wire_about_on_update_status(spec: &TraceSpec) -> Verdict {
    let status = f_u64(&spec.call, "status") as u32;
    let args: Vec<i64> = match spec.call["args"].as_array() {
        Some(items) => items.iter().filter_map(|value| value.as_i64()).collect(),
        None => Vec::new(),
    };
    let preset_delay = spec.call["preset_delay_ms"].as_u64();
    let patch_size = spec.call["selected_patch_size"].as_i64();
    let details_url = f_opt_str(&spec.call, "details_url");
    let version_value = f_str(&spec.call, "version_value");
    let transfer_value = f_str(&spec.call, "transfer_value");
    let fire_deferred = f_bool(&spec.call, "fire_deferred");
    let fire_value = spec.call["fire_value"].as_u64().map(|value| value as u32);
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let deferred: AboutDeferredSlot = Rc::new(RefCell::new(None));
    let ids = UpdateStatusIds {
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
    };
    let mut last_status: Option<u32> = None;
    let mut checking_delay: Option<u64> = preset_delay;
    on_update_status(
        status,
        ids,
        &args,
        &mut last_status,
        &mut checking_delay,
        patch_size,
        details_url,
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("version".to_string());
                version_value.clone()
            }
        },
        {
            let l = legs.clone();
            move |progress: i64, max: Option<i64>| {
                let max_desc = match max {
                    Some(value) => value.to_string(),
                    None => "none".to_string(),
                };
                l.borrow_mut()
                    .push(format!("transfer:{progress}:{max_desc}"));
                transfer_value.clone()
            }
        },
        {
            let l = legs.clone();
            move |ms: u64| {
                l.borrow_mut().push(format!("delay:{ms}"));
                ms
            }
        },
        {
            let l = legs.clone();
            let d = deferred.clone();
            move |delay: &mut u64, callback: Box<dyn FnOnce(Option<u32>) + 'static>| {
                l.borrow_mut().push(format!("resolve:{delay}"));
                *d.borrow_mut() = Some(callback);
            }
        },
        {
            let l = legs.clone();
            move |state: &str, row: UpdateRow<'_>| {
                let args_desc = match &row.text_args {
                    UpdateTextArgs::None => "{}".to_string(),
                    UpdateTextArgs::Version(value) => format!("version:{value}"),
                    UpdateTextArgs::Transfer(value) => format!("transfer:{value}"),
                };
                let action_desc = match &row.action {
                    None => "none".to_string(),
                    Some(UpdateAction::CheckForUpdates) => "check".to_string(),
                    Some(UpdateAction::StartDownload) => "download".to_string(),
                    Some(UpdateAction::OpenManualUpdateUrl) => "manual-url".to_string(),
                    Some(UpdateAction::RestartToUpdate) => "restart".to_string(),
                    Some(UpdateAction::OpenDetailsUrl(url)) => {
                        format!("details:{}", url.as_deref().unwrap_or("none"))
                    }
                };
                l.borrow_mut().push(format!(
                    "show:{state}:text:{}:args:{args_desc}:button:{}:action:{action_desc}:primary:{}",
                    row.text_id.unwrap_or("none"),
                    row.button_id.unwrap_or("none"),
                    row.primary
                ));
            }
        },
        {
            let l = legs.clone();
            move |id: &str| l.borrow_mut().push(format!("hide:{id}"))
        },
    );
    if fire_deferred {
        if let Some(callback) = deferred.borrow_mut().take() {
            callback(fire_value);
        }
    }
    let observed = legs.borrow().clone();
    let result = Value::from(format!("last:{status}"));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
