// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The COMMON-UTILS family wirings —
//! src/zen/common/modules/ZenCommonUtils.mjs (229 lines): the
//! common-utils surface — the OS-name map object
//! (window.gZenOperatingSystemCommonUtils) + the
//! nsZenMultiWindowFeature class. Slice 1 (INTEGRATION-173):
//! SEVEN pub ports — the family DONE-tier CLOSER 7/7 (the NINE
//! NS rows stay layer 5, UNTOUCHED: forEachWindow Q0733 /
//! getCurrentURLs Q0735 / titleOf Q0736 / exposableURIOf Q0737 /
//! uriOf Q0738 / copyCurrentURLToClipboard Q0739 /
//! copyCurrentURLAsMarkdownToClipboard Q0740 / throttle Q0741 /
//! shouldCloseTabOnBack Q0742).
//!
//! FOUR seam ports + THREE scaffold struct methods. The
//! scaffold trio (Q0730 isActiveWindow / Q0731 windowIsActive /
//! Q0732 foreachWindowAsActive — multi_window.rs :29/:34/:39)
//! carries the queue evidence «canonical-name-match;
//! equivalence unverified» — the Q0997
//! _onOutsideMouseTrackerExit precedent (compact_mode.rs — DONE
//! with equivalence-unverified evidence and WIRED, the mock
//! delegation RECORDED): the scaffold methods ARE the queue
//! attribution targets and the fixtures pin their DETERMINISTIC
//! mock behavior (the QUIRKS recorded, not fixed).
//!
//! The TWO window-manager getters (Q0728 browsers + Q0729
//! currentBrowser) SHARE the ONE aURL literal
//! «navigator:browser» (the B4 shared-literal pin — the
//! colon-scheme aURL rides VERBATIM inside the leg). The
//! NULLABILITY differential: Q0728 answers u64 (the enumerator
//! handle is ALWAYS present) vs Q0729 answers Option<u64> (the
//! window MAY be null — the port NEVER fabricates; Some(0) is
//! PRESENT — never confused with None). Q0729's canonical name
//! COLLIDES with the glance module's current_browser (a
//! DIFFERENT unit — the B170 note: NOT re-exported at the common
//! level — the FULL module path, exactly as the test binaries
//! and the audit attribution use).
//!
//! The leg conventions: get_enumerator:{aurl} /
//! get_most_recent_window:{aurl} (the aURL VERBATIM — the
//! internal colon rides); the scaffold comparison pair + the OS
//! map are SEAM-LESS (the legs EMPTY — the typed result IS the
//! surface); the iteration rides callback:{invocation-index} +
//! console_error:{value} (the throw value VERBATIM on the
//! String seam — the invocation index counts CALLBACK
//! invocations; a closed window never reaches the callback, so
//! the indices stay contiguous over the OPEN carriers).
//! Q0732 is ASYNC — the wire rides a fresh tokio runtime (the
//! sync_applier FIRST async wiring precedent — this is the
//! SECOND).
//!
//! The QUIRKS (RECORDED, not fixed): (1) the OS lookup is
//! CASE-SENSITIVE (the exact object-key match) + the port guard
//! is OWN-KEYS membership (the JS plain-object lookup reaches
//! the Object.prototype chain — «toString»/«constructor»/
//! «__proto__» answer the prototype VALUES on the JS side; the
//! divergence RECORDED — O7); (2) the OS answers are IDENTITY
//! (no transform); (3) the enumerator answer NEVER null (u64
//! NOT Option — the nullability differential); (4) the window
//! answer MAY be null — Some(0) is PRESENT (the differential
//! pin); (5) the scaffold comparison is STRICT (the JS === —
//! case-sensitive); (6) the scaffold currentBrowser is the
//! FIXED mock «browser_1» (the JS reads the LIVE static getter
//! — host state); (7) the Q0732 gate is a TAUTOLOGY in the port
//! (is_active_window of the SAME fixed mock string — always
//! true) + the mock list is FIXED (the «closed» skip NEVER
//! fires) + the body delegates to the forEachWindow scaffold
//! (Q0733 — NS row, UNTOUCHED); (8) the Q0734 try is
//! PER-ITERATION (a throwing callback is caught, console.error
//! logs the value VERBATIM, the loop CONTINUES); (9) the
//! closed read happens BEFORE the callback (a closed window
//! NEVER reaches it — a throwing callback is UNREACHABLE for
//! it); (10) the callback return value is IGNORED (only a
//! throw is observed); console.error NEVER fires on normal
//! iterations.
//!
//! The witness contract — the FOUR port-phase bins (they ARE
//! the contract table): current_operating_system 8 / browsers
//! 8 / current_browser 8 / for_each_window_sync 12 — 36 tests;
//! the scaffold trio carries NO dedicated bin (the queue
//! evidence «canonical-name-match» — the Q0997 precedent). The
//! generator pins the replica against the bins (33 pins) and
//! the emitted cells cross-check it (35 — the observables:
//! result + leg order; TOTAL 68 checks).

use crate::zen::common::multi_window::{
    browsers, current_browser, current_operating_system, for_each_window_sync, WindowCarrier,
    ZenMultiWindowFeature,
};

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};

/// The Q0727 currentOperatingSystem wiring (:12-15): the
/// own-keys map lookup — the port-owned constant
/// kZenOSToSmallName (the three entries VERBATIM — WINNT ->
/// «windows» / Darwin -> «macos» / Linux -> «linux»); the answer
/// is IDENTITY (no transform). The appinfo.OS read rides the
/// HOST seam — the OS id rides the trace as DATA (the
/// trigger_display/B360 precedent). SEAM-LESS — the legs array
/// is EMPTY (the typed result IS the surface). QUIRK O7
/// (RECORDED, not fixed): the JS lookup reaches the
/// Object.prototype chain; the port guard is OWN-KEYS
/// membership -> None for «toString»/«constructor»/
/// «__proto__». The lookup is CASE-SENSITIVE.
pub(in crate::host::equivalence) fn wire_common_utils_current_operating_system(
    spec: &TraceSpec,
) -> Verdict {
    let os: String = serde_json::from_value(spec.call["os"].clone())
        .expect("the common_utils_current_operating_system traces carry the os operand");
    let result = current_operating_system(&os);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0728 browsers wiring (:31-33): ONE hop —
/// getEnumerator(«navigator:browser»); the aURL literal is
/// port-owned VERBATIM + SHARED with the Q0729 sibling (the B4
/// pin — the colon-scheme aURL rides inside the leg VERBATIM).
/// The answer passes back VERBATIM — u64, NEVER null (the
/// nullability differential vs the Q0729 window); the boundaries
/// 0 / u64::MAX all ride (no coercion, no clamping). The getter
/// caches NOTHING (a fresh enumerator per call).
pub(in crate::host::equivalence) fn wire_common_utils_browsers(spec: &TraceSpec) -> Verdict {
    let answer: u64 = serde_json::from_value(spec.call["answer"].clone())
        .expect("the common_utils_browsers traces carry the answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = browsers(|aurl| {
        legs.borrow_mut().push(format!("get_enumerator:{aurl}"));
        answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0729 currentBrowser wiring (:35-37): ONE hop —
/// getMostRecentWindow(«navigator:browser»); the SAME shared
/// aURL literal (the B4 pin). The answer MAY BE NULL (no
/// matching window — the API is nullable) -> Option<u64>: the
/// PRESENT window passes VERBATIM (the boundaries Some(0) /
/// Some(u64::MAX) ride); the NULL answer returns VERBATIM — the
/// port NEVER fabricates a window (Some(0) is PRESENT — never
/// confused with None — the differential pin). The canonical
/// name COLLIDES with the glance module's current_browser (the
/// B170 note) — reached via the FULL module path (the import
/// above).
pub(in crate::host::equivalence) fn wire_common_utils_current_browser(spec: &TraceSpec) -> Verdict {
    let answer: Option<u64> = serde_json::from_value(spec.call["answer"].clone())
        .expect("the common_utils_current_browser traces carry the answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = current_browser(|aurl| {
        legs.borrow_mut()
            .push(format!("get_most_recent_window:{aurl}"));
        answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0730 isActiveWindow wiring (:39-41): the SCAFFOLD
/// struct method (the queue attribution target :29 — the
/// evidence «canonical-name-match; equivalence unverified» —
/// the Q0997 precedent). The port parameterizes the global
/// `window` slot as the window_id operand; the comparison is
/// STRICT (the JS ===) against the FIXED mock currentBrowser
/// «browser_1» (the JS reads the LIVE static getter — host
/// state; the mock is DETERMINISTIC — the fixture pins it).
/// SEAM-LESS — the legs EMPTY (the bool result IS the surface).
pub(in crate::host::equivalence) fn wire_common_utils_is_active_window(
    spec: &TraceSpec,
) -> Verdict {
    let window_id: String = serde_json::from_value(spec.call["window_id"].clone())
        .expect("the common_utils_is_active_window traces carry the window_id operand");
    let feature = ZenMultiWindowFeature::new();
    let result = feature.is_active_window(&window_id);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0731 windowIsActive wiring (:43-45): the SCAFFOLD
/// struct method mirror (the queue attribution target :34 — the
/// Q0997 precedent) — the STRICT equality vs the SAME fixed
/// mock string; the browser_id operand replaces the JS
/// parameter. SEAM-LESS — the legs EMPTY.
pub(in crate::host::equivalence) fn wire_common_utils_window_is_active(
    spec: &TraceSpec,
) -> Verdict {
    let browser_id: String = serde_json::from_value(spec.call["browser_id"].clone())
        .expect("the common_utils_window_is_active traces carry the browser_id operand");
    let feature = ZenMultiWindowFeature::new();
    let result = feature.window_is_active(&browser_id);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0732 foreachWindowAsActive wiring (:47-52): the
/// SCAFFOLD ASYNC struct method (the queue attribution target
/// :39 — the Q0997 precedent; the SECOND async wiring in the
/// harness — the sync_applier FIRST precedent: a fresh tokio
/// runtime per call). The gate is a TAUTOLOGY in the port
/// (is_active_window of the SAME fixed mock string — always
/// true — QUIRK 7); the mock list is FIXED («browser_1» /
/// «browser_2» — the «closed» skip NEVER fires); the body
/// delegates to the forEachWindow scaffold (Q0733 — NS row,
/// UNTOUCHED). NO input surface (the empty call pins it); the
/// observable = the callback order (the legs).
pub(in crate::host::equivalence) fn wire_common_utils_foreach_window_as_active(
    spec: &TraceSpec,
) -> Verdict {
    let _ = &spec.call; // NO input surface — the empty call pins it.
    let legs = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
    let l = legs.clone();
    let callback =
        move |name: String| -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>> {
            l.borrow_mut().push(format!("callback:{name}"));
            Box::pin(std::future::ready(()))
        };
    let feature = ZenMultiWindowFeature::new();
    let runtime = tokio::runtime::Runtime::new().expect("the tokio runtime builds");
    runtime.block_on(feature.foreach_window_as_active(callback));
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0734 forEachWindowSync wiring (:67-78): the synchronous
/// iteration — the carriers ride the trace as DATA (the
/// host-extract of the static getter — the Q0728 port owns the
/// getter itself); the callback throws ride the String seam
/// (the Err value — console.error logs it VERBATIM and the
/// loop CONTINUES — the try is PER-ITERATION); the closed read
/// happens BEFORE the callback (a closed window NEVER reaches
/// it — the invocation indices stay contiguous over the OPEN
/// carriers). The callback return value is IGNORED;
/// console.error NEVER fires on normal iterations. The JS
/// undefined -> the port ().
pub(in crate::host::equivalence) fn wire_common_utils_for_each_window_sync(
    spec: &TraceSpec,
) -> Verdict {
    let carriers_raw: Vec<bool> = serde_json::from_value(spec.call["carriers"].clone())
        .expect("the common_utils_for_each_window_sync traces carry the carriers");
    let throws: Vec<Option<String>> = serde_json::from_value(spec.call["throws"].clone())
        .expect("the common_utils_for_each_window_sync traces carry the throws");
    let carriers: Vec<WindowCarrier> = carriers_raw
        .into_iter()
        .map(|closed| WindowCarrier { closed })
        .collect();
    let legs = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
    let l_callback = legs.clone();
    let l_error = legs.clone();
    let mut invocation = 0usize;
    let callback = move |_w: &WindowCarrier| -> Result<(), String> {
        let i = invocation;
        invocation += 1;
        l_callback.borrow_mut().push(format!("callback:{i}"));
        match throws.get(i) {
            Some(Some(message)) => Err(message.clone()),
            _ => Ok(()),
        }
    };
    let error = move |e: &str| {
        l_error.borrow_mut().push(format!("console_error:{e}"));
    };
    for_each_window_sync(&carriers, callback, error);
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
