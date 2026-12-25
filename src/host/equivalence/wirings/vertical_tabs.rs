// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The VERTICAL-TABS family wirings — INTEGRATION-191
//! (the FOUR DONE queue rows over ZenVerticalTabsManager.mjs:
//! toggleExpand Q0830 :45-49 + navigatorToolbox Q0831 :51-53 +
//! actualWindowButtons Q0841 :226-235 + rebuildURLBarMenus
//! Q0850 :668-670 — vertical_tabs_manager.rs :44/:38/:65 +
//! actual_window_buttons.rs :32; the manager object units,
//! B005-B027 archive family).
//!
//! The TOGGLE cell: the getBoolPref read fires EXACTLY ONCE —
//! the flip rides "zen.view.sidebar-expanded" (VERBATIM key),
//! the STRICT literal false rides "zen.view.use-single-toolbar"
//! (VERBATIM key) — the pref keys are host FFI literals, never
//! fabricated. The NAVIGATOR cell: the IDENTITY forwarder of
//! the bare chrome global gNavToolbox (the host-injected
//! identity tag — never fabricated; no arithmetic on it). The
//! BUTTONS cell: the cache-first check — the isWindowsStyledButtons
//! ternary over the TWO VERBATIM selectors (the DOM queries are
//! host-side — both answers ride as pre-injected fixtures);
//! QUIRK (recorded NOT fixed): the TODO comment on the titlebar
//! selector line (:230) — observation only; the cache
//! write-back + setAttribute("overflows", "false") (:232) are
//! host-side mutations outside the port scope. The REBUILD
//! cell: the single delegation gURLBar.updatePlaceholder() (the
//! method name lives host-side at the seam boundary; the
//! receiver + call-count ride the legs/result). Witness: the
//! FOUR family bins zen_common_{toggle_expand,navigator_toolbox,
//! rebuild_urlbar_menus}_tests + zen_vertical_tabs_manager_
//! actual_window_buttons_tests (24 tests — the bins ARE the
//! contract table; the reference-model/purity/inert probes stay
//! witness-only).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::common::{
    actual_window_buttons, navigator_toolbox, rebuild_urlbar_menus, toggle_expand, NavToolbox,
    URLBar, WindowButtons,
};
use serde_json::Value;
use std::cell::RefCell;

/// The file-local bool reader (the house f_* pattern).
fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .expect("the vertical-tabs trace carries the bool field")
}

/// The file-local u64 reader (the identity tags; the house f_*
/// pattern).
fn f_u64(call: &Value, key: &str) -> u64 {
    call[key]
        .as_u64()
        .expect("the vertical-tabs trace carries the u64 field")
}

/// The file-local optional-string reader (null OR absent -> None —
/// the cache slot / the query answers; the house f_* pattern).
fn f_opt_str(call: &Value, key: &str) -> Option<String> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(value) => Some(
            value
                .as_str()
                .expect("the vertical-tabs trace carries the optional string field")
                .to_string(),
        ),
    }
}

// ================================================================
// The toggle cell (Q0830)
// ================================================================

/// The Q0830 toggle_expand wiring — the read-once flip — the two
/// VERBATIM pref writes (:45-49). The setter target records the
/// FULL call log (keys + values, IN ORDER); the read count rides
/// the result (the seam-fires-once pin).
pub(in crate::host::equivalence) fn wire_vertical_tabs_toggle_expand(spec: &TraceSpec) -> Verdict {
    let old_expanded = f_bool(&spec.call, "old_expanded");
    let legs = RefCell::new(Vec::<String>::new());
    let reads = RefCell::new(0u64);
    toggle_expand(
        || {
            *reads.borrow_mut() += 1;
            old_expanded
        },
        |key, value| {
            legs.borrow_mut().push(format!("set-pref:{key}:{value}"));
        },
    );
    let observed = legs.borrow().clone();
    let result = serde_json::json!({
        "reads": *reads.borrow(),
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ================================================================
// The navigator cell (Q0831)
// ================================================================

/// The Q0831 navigator_toolbox wiring — the identity forwarder
/// (:51-53): the injected gNavToolbox tag rides through unchanged
/// (no substitution, no arithmetic).
pub(in crate::host::equivalence) fn wire_vertical_tabs_navigator_toolbox(
    spec: &TraceSpec,
) -> Verdict {
    let identity = f_u64(&spec.call, "identity");
    let out = navigator_toolbox(NavToolbox { identity });
    let result = serde_json::json!({
        "identity": out.identity,
    });
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ================================================================
// The window-buttons cell (Q0841)
// ================================================================

/// The Q0841 actual_window_buttons wiring — the cache-first
/// check — the isWindowsStyledButtons ternary over the two
/// VERBATIM selectors (:226-235). The DOM queries are host-side:
/// both answers ride as pre-injected fixtures (the overflows
/// field is NOT an observable of the port — the fixture value
/// mirrors the bin).
pub(in crate::host::equivalence) fn wire_vertical_tabs_actual_window_buttons(
    spec: &TraceSpec,
) -> Verdict {
    let cached = f_opt_str(&spec.call, "cached");
    let is_windows_styled = f_bool(&spec.call, "is_windows_styled");
    let titlebar = f_opt_str(&spec.call, "titlebar");
    let navbar = f_opt_str(&spec.call, "navbar");
    let cached_handle = cached.map(|id| WindowButtons::new(id, true));
    let titlebar_handle = titlebar.map(|id| WindowButtons::new(id, true));
    let navbar_handle = navbar.map(|id| WindowButtons::new(id, true));
    let out = actual_window_buttons(
        cached_handle.as_ref(),
        is_windows_styled,
        titlebar_handle.as_ref(),
        navbar_handle.as_ref(),
    );
    let id = out.map(|w| w.id.clone());
    let result = serde_json::json!({
        "id": id,
    });
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ================================================================
// The rebuild cell (Q0850)
// ================================================================

/// The Q0850 rebuild_urlbar_menus wiring — the single delegation
/// gURLBar.updatePlaceholder() (:668-670): the receiver witness
/// rides the leg, the call count rides the result.
pub(in crate::host::equivalence) fn wire_vertical_tabs_rebuild_urlbar_menus(
    spec: &TraceSpec,
) -> Verdict {
    let identity = f_u64(&spec.call, "identity");
    let legs = RefCell::new(Vec::<String>::new());
    rebuild_urlbar_menus(URLBar { identity }, |received| {
        legs.borrow_mut()
            .push(format!("update-placeholder:{}", received.identity));
    });
    let observed = legs.borrow().clone();
    let fired = observed.len() as u64;
    let result = serde_json::json!({
        "fired": fired,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
