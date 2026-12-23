// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The COMPACT-MODE family wirings — INTEGRATION-135 (the
//! ZenCompactMode.mjs singleton; slice 1 «state + sidebar»:
//! preference-getter Q0958 + shouldBeCompact Q0959 +
//! sidebarIsOnRight Q0961 + sidebar Q0962 +
//! _updateSidebarIsOnRight Q0980 + toggleSidebar Q0981 —
//! SIX DONE ports, the fifteen trace cells). The family
//! stays OPEN: the layout-visibility + observer slice
//! (hideSidebar Q0967 + hideToolbar Q0968 + hideBoth Q0969 +
//! _dispatchLayoutUpdate Q0971 + canHideSidebar Q0974 +
//! canHideToolbar Q0975 + addHasPolyfillObserver Q0963), the
//! mouse-actions slice (addMouseActions Q0988 — the
//! two-hundred-line JS region :729-929) and the hover-geometry
//! slice (_getCrossedEdge Q0991 + _positionInBounds Q0993 +
//! _collapseTrackedElement Q0996 + _onOutsideMouseTrackerExit
//! Q0997 + _clearAllHoverStates Q0998 + isSidebarPotentiallyOpen
//! Q0999) ride the NEXT batches.
//!
//! The mirror: src/zen/compact_mode/ carries the ports
//! (compact_state.rs + sidebar.rs of this slice).
//!
//! The legs of slice 1: preference rides attr_read:{name}:
//! {value} (the value null pin) + the result «true»/«false»;
//! should_be_compact rides hides_tabs_toolbar:{bool} + the
//! result «true»/«false» (the pure negation of the injected
//! operand); sidebar rides forward:{identity} + the result
//! toolbox:{identity} (the identity forwarder of gNavToolbox);
//! sidebar_is_on_right rides pref_read:{bool} on the MISS
//! only (the hit reads NOTHING — the absence is the pin) +
//! the result right:{bool}; update_sidebar_is_on_right rides
//! pref_read:{bool} + cache_after:{state} (the cache write);
//! toggle_sidebar rides toggle_attribute:{attr}:{identity}
//! (the VERBATIM literal zen-user-show).
//!
//! The QUIRK class (recorded, NOT fixed): preference — the
//! strict === comparison against «true» (case-sensitive; the
//! attribute literal carries DASHES, not underscores; the
//! MISSING attribute → false — absence is never presence;
//! «True»/«false»/«» all false); should_be_compact — the bool
//! carrier is total (the JS ! coerces; the operand domain is
//! pinned by the getter type — recorded, NOT fabricated);
//! sidebar — the identity tag is a model-level carrier (the
//! B013 GlanceNode precedent — no element member is read);
//! sidebar_is_on_right — the cached false is a HIT (the fold
//! is into the value, NOT the truthiness); the miss caches
//! the false pref as false; update — the cache write
//! OVERWRITES (the pref observer refresh) with no read-back;
//! toggle_sidebar — the attribute literal is shared with
//! OTHER positions (:188 removeAttribute — the NS
//! set-preference region; :1021 hasAttribute — the NS
//! isSidebarPotentiallyOpen region) — the const pins the one
//! source.
// ================================================================

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::common::NavToolbox;
use crate::zen::compact_mode::{
    preference, should_be_compact, sidebar, sidebar_is_on_right, toggle_sidebar,
    update_sidebar_is_on_right,
};
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

/// The bool fact read (the panic form — the trace carries it).
fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .unwrap_or_else(|| panic!("the trace carries the bool fact {key}"))
}

/// The u64 fact read (the panic form — the trace carries it).
fn f_u64(call: &Value, key: &str) -> u64 {
    call[key]
        .as_u64()
        .unwrap_or_else(|| panic!("the trace carries the u64 fact {key}"))
}

/// The Option<bool> read (null OR absent -> None; a bool ->
/// Some — the cache-state carrier of the sidebar side).
fn f_opt_bool(call: &Value, key: &str) -> Option<bool> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_bool()
                .unwrap_or_else(|| panic!("the trace carries the optional bool {key}")),
        ),
    }
}

/// The Option<String> read (null OR absent -> None — the
/// attribute-value carrier of the preference getter).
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

/// The Q0958 preference-getter wiring — the strict === domain
/// (:158-160; the result «true»/«false»).
pub(in crate::host::equivalence) fn wire_compact_mode_preference(spec: &TraceSpec) -> Verdict {
    let attribute_value = f_opt_str(&spec.call, "attribute_value");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = preference({
        let l = legs.clone();
        let value = attribute_value.clone();
        move |name: &str| {
            let desc = value.clone().unwrap_or_else(|| "null".to_string());
            l.borrow_mut().push(format!("attr_read:{name}:{desc}"));
            value
        }
    });
    let observed = legs.borrow().clone();
    let result = Value::from(if answer { "true" } else { "false" });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0959 shouldBeCompact wiring — the pure negation of the
/// injected operand (:162-164; the result «true»/«false»).
pub(in crate::host::equivalence) fn wire_compact_mode_should_be_compact(
    spec: &TraceSpec,
) -> Verdict {
    let hides = f_bool(&spec.call, "hides_tabs_toolbar");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = should_be_compact(hides);
    legs.borrow_mut()
        .push(format!("hides_tabs_toolbar:{hides}"));
    let observed = legs.borrow().clone();
    let result = Value::from(if answer { "true" } else { "false" });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0962 sidebar wiring — the identity forwarder of
/// gNavToolbox (:202-204; the result toolbox:{identity}).
pub(in crate::host::equivalence) fn wire_compact_mode_sidebar(spec: &TraceSpec) -> Verdict {
    let identity = f_u64(&spec.call, "identity");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let forwarded = sidebar(NavToolbox { identity });
    legs.borrow_mut()
        .push(format!("forward:{}", forwarded.identity));
    let observed = legs.borrow().clone();
    let result = Value::from(format!("toolbox:{}", forwarded.identity));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0961 sidebarIsOnRight wiring — the cache-first getter
/// (:192-200; the pref read rides the MISS only — the hit's
/// absence of the read is the pin; the result right:{bool}).
pub(in crate::host::equivalence) fn wire_compact_mode_sidebar_is_on_right(
    spec: &TraceSpec,
) -> Verdict {
    let mut cache = f_opt_bool(&spec.call, "cache_state");
    let pref_value = f_bool(&spec.call, "pref_value");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = sidebar_is_on_right(&mut cache, {
        let l = legs.clone();
        move || {
            l.borrow_mut().push(format!("pref_read:{pref_value}"));
            pref_value
        }
    });
    let observed = legs.borrow().clone();
    let result = Value::from(format!("right:{answer}"));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0980 _updateSidebarIsOnRight wiring — the cache write
/// (:596-600; the pref observer refresh OVERWRITES, no
/// read-back; the result null).
pub(in crate::host::equivalence) fn wire_compact_mode_update_sidebar_is_on_right(
    spec: &TraceSpec,
) -> Verdict {
    let mut cache = f_opt_bool(&spec.call, "cache_state");
    let pref_value = f_bool(&spec.call, "pref_value");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    update_sidebar_is_on_right(&mut cache, {
        let l = legs.clone();
        move || {
            l.borrow_mut().push(format!("pref_read:{pref_value}"));
            pref_value
        }
    });
    let cache_desc = match cache {
        Some(value) => format!("cache_after:{value}"),
        None => "cache_after:none".to_string(),
    };
    legs.borrow_mut().push(cache_desc);
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0981 toggleSidebar wiring — the VERBATIM attribute
/// literal (:602-604; the result null).
pub(in crate::host::equivalence) fn wire_compact_mode_toggle_sidebar(spec: &TraceSpec) -> Verdict {
    let identity = f_u64(&spec.call, "identity");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    toggle_sidebar(NavToolbox { identity }, {
        let l = legs.clone();
        move |toolbox: NavToolbox, attr: &str| {
            l.borrow_mut()
                .push(format!("toggle_attribute:{attr}:{}", toolbox.identity));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
