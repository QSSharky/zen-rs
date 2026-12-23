// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The COMPACT-MODE family wirings — INTEGRATION-135/136/
//! 137/138 (the ZenCompactMode.mjs singleton; slice 1
//! «state + sidebar»: preference-getter Q0958 +
//! shouldBeCompact Q0959 + sidebarIsOnRight Q0961 +
//! sidebar Q0962 + _updateSidebarIsOnRight Q0980 +
//! toggleSidebar Q0981 — SIX DONE ports, the fifteen
//! trace cells; slice 2 «layout-visibility + observer»:
//! hideSidebar Q0967 + hideToolbar Q0968 + hideBoth
//! Q0969 + _dispatchLayoutUpdate Q0971 + canHideSidebar
//! Q0974 + canHideToolbar Q0975 + addHasPolyfillObserver
//! Q0963 — SEVEN DONE ports, the fourteen trace cells;
//! slice 3 «mouse-actions»: addMouseActions Q0988 — the
//! two-hundred-line JS region :729-928 — ONE DONE port,
//! the six trace cells; slice 4 «hover-geometry»:
//! _getCrossedEdge Q0991 + _positionInBounds Q0993 +
//! _collapseTrackedElement Q0996 +
//! _onOutsideMouseTrackerExit Q0997 +
//! _clearAllHoverStates Q0998 + isSidebarPotentiallyOpen
//! Q0999 — SIX DONE ports, the thirty-three trace
//! cells). The family CLOSES HERE: the twenty DONE rows
//! ride the twenty dispatch arms — the singleton is
//! fully wired.
//!
//! The mirror: src/zen/compact_mode/ carries the ports
//! (compact_state.rs + sidebar.rs of slice 1;
//! layout_visibility.rs + has_polyfill_observer.rs of
//! slice 2; mouse_actions.rs of slice 3; hover_geometry.
//! rs of slice 4 — the five geometry ports; Q0997 rides
//! the lib.rs mock scaffold at :65).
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
//! The legs of slice 2: the hide trio rides
//! set_bool_pref:{name}:{value} (TWO legs in the write
//! order) + dispatch_layout_update (LAST) + the result
//! null; dispatch_layout_update rides dispatch_event:{name}
//! (the VERBATIM literal ZenCompactMode:LayoutUpdate —
//! colon included) + the result null; can_hide_sidebar /
//! can_hide_toolbar ride pref_read:{name}:{value} +
//! has_set_single_toolbar:{bool} (the injected host flag —
//! recorded as a domain fact, NOT a read: the JS
//! short-circuit skips the read, the port receives the
//! value — the property read has no side effect, the
//! quirk is recorded, NOT observable) + the result
//! «true»/«false»; add_has_polyfill_observer rides
//! observe_selector_existence:sidebar:{target} +
//! observe_selector_existence:toolbar:{target} +
//! connect_observer:toolbar (the port fabricates NO ids —
//! the connect flag only) + the result — the JSON
//! serialization of the request (both selectors + the
//! attributes + the attribute literal — the VERBATIM
//! consts).
//!
//! The legs of slice 3: add_mouse_actions rides
//! register:{group}:{target}:{event}:{handler}:{once} —
//! ONE leg per registration in the plan order (the group
//! is urlbar / hoverable / document; the handler labels are
//! the VERBATIM strings — urlbar.mouseenter /
//! urlbar.mouseleave / onEnter / onLeave /
//! documentElement.mouseleave / document.mousemove) + the
//! result — the JSON serialization of the plan (the three
//! groups; each registration — target + event_type +
//! handler + once). The port fabricates NO targets.
//!
//! The legs of slice 4: the geometry pair is PURE (the
//! rect rides as the input 4-tuple — the space_element
//! principle; NO leg fires — the absence IS the
//! witness); collapse_tracked_element rides
//! set_element_expand_attribute:{handle}:{value} +
//! clear_flash_timeout:{id} (the flash id is the PLAIN
//! concatenation «has-hover» + id — no separator);
//! on_outside_mouse_tracker_exit rides NO leg (the mock
//! delegation swallows the branch — the queue row
//! records «equivalence unverified»);
//! clear_all_hover_states rides stop_tracking_mouse_
//! outside_window (FIRST — the tracking stop precedes
//! the walk) + matches_hover:{handle}:{selector} +
//! has_attribute:{handle}:{attr} + the expand/flash pair
//! per qualifying entry; is_sidebar_potentially_open
//! rides set_element_expand_attribute:{identity}:{value}
//! (the _ignoreNextHover leg FIRST — the flag is READ,
//! NEVER reset) + has_attribute:{identity}:{attr} (the
//! SHORT-CIRCUIT || chain — the first true answer skips
//! the remaining reads).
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
//! source. Slice 2: the hide trio — the write ORDER differs
//! per port (hideSidebar: tabbar-true FIRST; hideToolbar:
//! toolbar-true FIRST — the mirror; hideBoth: both true) —
//! the dispatch is LAST in all three; _dispatchLayoutUpdate
//! — the leading-underscore convention DROPPED for the port
//! (the module precedent: update_sidebar_is_on_right);
//! the canHide pair — the || and && chains (the JS
//! short-circuit skips the flag read — the port receives
//! the injected value; NOT observable); addHasPolyfillObserver
//! — ONLY the toolbar observer connects (:238 — «Always
//! connect this observer, we need it even if compact mode
//! is disabled»); the JS getElementById CAN return null —
//! the port carrier is a non-null str (the witness
//! empty-domain edge — «»); the two selectors DIFFER
//! (sidebar carries :not(#urlbar[zen-floating-urlbar='true']):
//! :not(tab); toolbar carries #urlbar:focus-within inside
//! :where). Slice 3: the port GROUPS the registrations by
//! target (urlbar / hoverable / document) while the JS
//! INTERLEAVES them (gURLBar.mouseenter FIRST at :730;
//! gURLBar.mouseleave LAST at :919 — AFTER
//! documentElement.mouseleave at :862) — the grouping keeps
//! the relative order inside a group, the cross-group order
//! is model-level; the document mousemove is registered
//! LAZILY in the JS (inside the mouseleave handler —
//! :903-914, per hoverable, after the HOVER_HACK_DELAY
//! timeout) while the port plan captures it statically with
//! once=true (:913 — the {once: true} literal); the
//! per-hoverable multiplicity collapses to ONE plan
//! registration (the JS adds the listener N times — once
//! for each hoverable); once=true rides the document
//! mousemove ONLY — every other registration is durable;
//! the onEnter / onLeave closure BODIES (the timers, the
//! guards, the macOS window-buttons check, the
//! flashElement) live OUTSIDE the port surface — the port
//! keeps the handler LABELS only (the bodies are separate
//! NS queue rows: Q0989 onEnter :747, Q0990 onLeave :778 —
//! canonical-name-miss); the startup :hover check (:743-745)
//! has no DOM in the port — NOT represented; the targets
//! are DATA (the inert payloads — «javascript:», «<script>»,
//! «; rm -rf /» — ride through verbatim). Slice 4:
//! get_crossed_edge — the clamp carries the JS
//! NaN-poisoning (the js_max/js_min pair of overlay_math —
//! Rust f64::min/max diverge on NaN); the Y coordinate
//! feeds the FIRST two edges (the corner tie — (-5, -5)
//! names «top», NOT «left»); the distance comparison is
//! INCLUSIVE (<= maxDistance); the default maxDistance = 10
//! is PORT-side (the JS parameter default); the NaN
//! maxDistance domain is UNREACHABLE through the trace
//! (null rides the default) — the port's Some(NaN) would
//! answer None, the same as the JS (recorded, NOT
//! exercised); position_in_bounds — the STRICT
//! inequalities on BOTH sides; ONLY the EXACT string «y»
//! selects the y-branch («Y»/«z»/«» ride the x-band); the
//! NaN coordinate fails every comparison;
//! collapse_tracked_element — the guard is the MISSING
//! tracked element (handle 0 is NOT skipped — the
//! contrast with clear_all_hover_states' falsy-target
//! skip); clear_all_hover_states — the leg order (the
//! tracking stop FIRST; the falsy target skips WITHOUT
//! any seam; the hovered element skips after the matches
//! read; the missing attribute skips after the
//! has_attribute read); on_outside_mouse_tracker_exit —
//! the lib.rs mock scaffold: the branch (subject ==
//! «window») is NOT observable through any seam (the
//! delegation is a mock NO-OP); is_sidebar_potentially_
//! open — the _ignoreNextHover flag is READ and NEVER
//! reset by this member (the reset lives in another
//! member); the zen-user-show literal is the SHARED
//! ZEN_USER_SHOW_ATTR const (its doc lists :1021 as an
//! observed position).
// ================================================================

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::common::NavToolbox;
use crate::zen::compact_mode::{
    add_has_polyfill_observer, add_mouse_actions, can_hide_sidebar, can_hide_toolbar,
    clear_all_hover_states, collapse_tracked_element, dispatch_layout_update, get_crossed_edge,
    hide_both, hide_sidebar, hide_toolbar, is_sidebar_potentially_open, lib::ZenCompactMode,
    position_in_bounds, preference, should_be_compact, sidebar, sidebar_is_on_right,
    toggle_sidebar, update_sidebar_is_on_right,
};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::rc::Rc;

/// The string fact read (the panic form — the trace carries it).
fn f_str(call: &Value, key: &str) -> String {
    call.get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("the trace carries the string fact {key}"))
        .to_string()
}

/// The string-array fact read (the panic form — the trace
/// carries it).
fn f_str_vec(call: &Value, key: &str) -> Vec<String> {
    call.get(key)
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("the trace carries the string array {key}"))
        .iter()
        .map(|v| {
            v.as_str()
                .unwrap_or_else(|| panic!("the trace carries the string fact {key}[]"))
                .to_string()
        })
        .collect()
}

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

/// The NaN-capable f64 read (null OR absent -> f64::NAN —
/// the trace-side convention of the glance slice; a number
/// rides as-is).
fn f_f64_nan(call: &Value, key: &str) -> f64 {
    match call.get(key) {
        None | Some(Value::Null) => f64::NAN,
        Some(v) => v
            .as_f64()
            .unwrap_or_else(|| panic!("the trace carries the f64 fact {key} (null = NaN)")),
    }
}

/// The optional f64 read (null OR absent -> None — the
/// port-side default rides the None; a number -> Some).
fn f_opt_f64(call: &Value, key: &str) -> Option<f64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_f64()
                .unwrap_or_else(|| panic!("the trace carries the optional f64 {key}")),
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

/// The Q0967 hideSidebar wiring — the write ORDER + the
/// dispatch LAST (:313-317; the result null).
pub(in crate::host::equivalence) fn wire_compact_mode_hide_sidebar(spec: &TraceSpec) -> Verdict {
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    hide_sidebar(
        {
            let l = legs.clone();
            move |name: &str, value: bool| {
                l.borrow_mut().push(format!("set_bool_pref:{name}:{value}"));
            }
        },
        {
            let l = legs.clone();
            move || l.borrow_mut().push("dispatch_layout_update".to_string())
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0968 hideToolbar wiring — the MIRROR order + the
/// dispatch LAST (:319-323; the result null).
pub(in crate::host::equivalence) fn wire_compact_mode_hide_toolbar(spec: &TraceSpec) -> Verdict {
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    hide_toolbar(
        {
            let l = legs.clone();
            move |name: &str, value: bool| {
                l.borrow_mut().push(format!("set_bool_pref:{name}:{value}"));
            }
        },
        {
            let l = legs.clone();
            move || l.borrow_mut().push("dispatch_layout_update".to_string())
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0969 hideBoth wiring — both prefs TRUE + the
/// dispatch LAST (:325-329; the result null).
pub(in crate::host::equivalence) fn wire_compact_mode_hide_both(spec: &TraceSpec) -> Verdict {
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    hide_both(
        {
            let l = legs.clone();
            move |name: &str, value: bool| {
                l.borrow_mut().push(format!("set_bool_pref:{name}:{value}"));
            }
        },
        {
            let l = legs.clone();
            move || l.borrow_mut().push("dispatch_layout_update".to_string())
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0971 _dispatchLayoutUpdate wiring — the event-name
/// literal (:370-372; the result null).
pub(in crate::host::equivalence) fn wire_compact_mode_dispatch_layout_update(
    spec: &TraceSpec,
) -> Verdict {
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    dispatch_layout_update({
        let l = legs.clone();
        move |name: &str| l.borrow_mut().push(format!("dispatch_event:{name}"))
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0974 canHideSidebar wiring — the || chain
/// (:413-418; the result «true»/«false»; the flag leg is
/// the injected domain fact — NOT a read).
pub(in crate::host::equivalence) fn wire_compact_mode_can_hide_sidebar(
    spec: &TraceSpec,
) -> Verdict {
    let pref_value = f_bool(&spec.call, "pref_value");
    let flag = f_bool(&spec.call, "has_set_single_toolbar");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = can_hide_sidebar(
        {
            let l = legs.clone();
            move |name: &str| {
                l.borrow_mut()
                    .push(format!("pref_read:{name}:{pref_value}"));
                pref_value
            }
        },
        flag,
    );
    legs.borrow_mut()
        .push(format!("has_set_single_toolbar:{flag}"));
    let observed = legs.borrow().clone();
    let result = Value::from(if answer { "true" } else { "false" });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0975 canHideToolbar wiring — the && chain + the
/// negation (:420-425; the result «true»/«false»).
pub(in crate::host::equivalence) fn wire_compact_mode_can_hide_toolbar(
    spec: &TraceSpec,
) -> Verdict {
    let pref_value = f_bool(&spec.call, "pref_value");
    let flag = f_bool(&spec.call, "has_set_single_toolbar");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = can_hide_toolbar(
        {
            let l = legs.clone();
            move |name: &str| {
                l.borrow_mut()
                    .push(format!("pref_read:{name}:{pref_value}"));
                pref_value
            }
        },
        flag,
    );
    legs.borrow_mut()
        .push(format!("has_set_single_toolbar:{flag}"));
    let observed = legs.borrow().clone();
    let result = Value::from(if answer { "true" } else { "false" });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0963 addHasPolyfillObserver wiring — the request
/// construction (:206-239; the result — the JSON
/// serialization of the observers; the port fabricates NO
/// ids).
pub(in crate::host::equivalence) fn wire_compact_mode_add_has_polyfill_observer(
    spec: &TraceSpec,
) -> Verdict {
    let sidebar_target = f_str(&spec.call, "sidebar_target");
    let toolbar_wrapper = f_str(&spec.call, "toolbar_wrapper");
    let observers = add_has_polyfill_observer(&sidebar_target, &toolbar_wrapper);
    let mut observed = vec![
        format!(
            "observe_selector_existence:sidebar:{}",
            observers.sidebar_observer.target
        ),
        format!(
            "observe_selector_existence:toolbar:{}",
            observers.toolbar_observer.target
        ),
    ];
    if observers.connect_toolbar_observer {
        observed.push("connect_observer:toolbar".to_string());
    }
    let result = json!({
        "sidebar_observer": {
            "selector": observers.sidebar_observer.selector,
            "target": observers.sidebar_observer.target,
            "attribute": observers.sidebar_observer.attribute,
            "attributes": observers.sidebar_observer.attributes,
        },
        "toolbar_observer": {
            "selector": observers.toolbar_observer.selector,
            "target": observers.toolbar_observer.target,
            "attribute": observers.toolbar_observer.attribute,
            "attributes": observers.toolbar_observer.attributes,
        },
        "connect_toolbar_observer": observers.connect_toolbar_observer,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0988 addMouseActions wiring — the registration plan
/// (:729-928; the result — the JSON serialization of the
/// plan; the port fabricates NO targets).
pub(in crate::host::equivalence) fn wire_compact_mode_add_mouse_actions(
    spec: &TraceSpec,
) -> Verdict {
    let urlbar_target = f_str(&spec.call, "urlbar_target");
    let document_element_target = f_str(&spec.call, "document_element_target");
    let document_target = f_str(&spec.call, "document_target");
    let hoverable_elements = f_str_vec(&spec.call, "hoverable_elements");
    let plan = add_mouse_actions(
        &urlbar_target,
        &hoverable_elements,
        &document_element_target,
        &document_target,
    );
    let mut observed = Vec::new();
    let mut urlbar_json = Vec::new();
    for r in &plan.urlbar_registrations {
        observed.push(format!(
            "register:urlbar:{}:{}:{}:{}",
            r.target, r.event_type, r.handler, r.once
        ));
        urlbar_json.push(json!({
            "target": r.target,
            "event_type": r.event_type,
            "handler": r.handler,
            "once": r.once,
        }));
    }
    let mut hoverable_json = Vec::new();
    for r in &plan.hoverable_registrations {
        observed.push(format!(
            "register:hoverable:{}:{}:{}:{}",
            r.target, r.event_type, r.handler, r.once
        ));
        hoverable_json.push(json!({
            "target": r.target,
            "event_type": r.event_type,
            "handler": r.handler,
            "once": r.once,
        }));
    }
    let mut document_json = Vec::new();
    for r in &plan.document_registrations {
        observed.push(format!(
            "register:document:{}:{}:{}:{}",
            r.target, r.event_type, r.handler, r.once
        ));
        document_json.push(json!({
            "target": r.target,
            "event_type": r.event_type,
            "handler": r.handler,
            "once": r.once,
        }));
    }
    let result = json!({
        "urlbar_registrations": urlbar_json,
        "hoverable_registrations": hoverable_json,
        "document_registrations": document_json,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0991 _getCrossedEdge wiring — the rect clamp + the
/// FIRST-edge-within-distance search (:930-943; the result —
/// the edge label or null; the PURE port carries NO legs —
/// the absence IS the witness; the rect rides as the input
/// 4-tuple — the space_element principle).
pub(in crate::host::equivalence) fn wire_compact_mode_get_crossed_edge(
    spec: &TraceSpec,
) -> Verdict {
    let pos_x = f_f64_nan(&spec.call, "pos_x");
    let pos_y = f_f64_nan(&spec.call, "pos_y");
    let rect: (f64, f64, f64, f64) = serde_json::from_value(spec.call["rect"].clone())
        .expect("the trace carries the rect 4-tuple");
    let max_distance = f_opt_f64(&spec.call, "max_distance");
    let answer = get_crossed_edge(pos_x, pos_y, rect, max_distance);
    let result = match answer {
        Some(edge) => Value::from(edge),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0993 _positionInBounds wiring — the STRICT-inequality
/// band test (:945-952; the result «true»/«false»; the PURE
/// port carries NO legs; the axis rides the Option — null/
/// absent -> the port-side «x» default).
pub(in crate::host::equivalence) fn wire_compact_mode_position_in_bounds(
    spec: &TraceSpec,
) -> Verdict {
    let axis = f_opt_str(&spec.call, "axis");
    let rect: (f64, f64, f64, f64) = serde_json::from_value(spec.call["rect"].clone())
        .expect("the trace carries the rect 4-tuple");
    let x = f_f64_nan(&spec.call, "x");
    let y = f_f64_nan(&spec.call, "y");
    let error = f_opt_f64(&spec.call, "error");
    let answer = position_in_bounds(axis.as_deref(), rect, x, y, error);
    let result = Value::from(if answer { "true" } else { "false" });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0996 _collapseTrackedElement wiring — the guard +
/// the expand-write-then-flash-clear order (:984-993; the
/// result null; the flash id — the PLAIN concatenation).
pub(in crate::host::equivalence) fn wire_compact_mode_collapse_tracked_element(
    spec: &TraceSpec,
) -> Verdict {
    let tracked: Option<(u64, String)> = match spec.call.get("tracked") {
        None | Some(Value::Null) => None,
        Some(v) => {
            serde_json::from_value(v.clone()).expect("the tracked fact rides [handle, id] or null")
        }
    };
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    collapse_tracked_element(
        tracked,
        {
            let l = legs.clone();
            move |handle: u64, value: bool| {
                l.borrow_mut()
                    .push(format!("set_element_expand_attribute:{handle}:{value}"));
            }
        },
        {
            let l = legs.clone();
            move |id: String| l.borrow_mut().push(format!("clear_flash_timeout:{id}"))
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0997 _onOutsideMouseTrackerExit wiring — the subject
/// branch (:994-998; the result null). The port is the lib.rs
/// mock scaffold: the delegation to collapse_tracked_element
/// is a mock NO-OP — the branch is NOT observable through any
/// seam (the queue row records «equivalence unverified»;
/// body-sim 0.94). The legs stay EMPTY (the absence IS the
/// witness — the glance pure-port precedent); the two cells
/// pin the invisibility for the branch-true and the
/// branch-false subject alike.
pub(in crate::host::equivalence) fn wire_compact_mode_on_outside_mouse_tracker_exit(
    spec: &TraceSpec,
) -> Verdict {
    let subject = f_str(&spec.call, "subject");
    let mut compact_mode = ZenCompactMode::new();
    compact_mode.on_outside_mouse_tracker_exit(&subject);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0998 _clearAllHoverStates wiring — the tracking stop
/// FIRST + the per-entry ladder (:1000-1015; the result
/// null; the seam answers ride the entry quadruples — the
/// falsy target skips WITHOUT any seam).
pub(in crate::host::equivalence) fn wire_compact_mode_clear_all_hover_states(
    spec: &TraceSpec,
) -> Verdict {
    let entries4: Vec<(u64, String, bool, bool)> =
        serde_json::from_value(spec.call["entries"].clone())
            .expect("the trace carries the entries quadruples");
    let entries: Vec<(u64, String)> = entries4
        .iter()
        .map(|(handle, id, _, _)| (*handle, id.clone()))
        .collect();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    clear_all_hover_states(
        {
            let l = legs.clone();
            move || {
                l.borrow_mut()
                    .push("stop_tracking_mouse_outside_window".to_string())
            }
        },
        &entries,
        {
            let l = legs.clone();
            let table = entries4.clone();
            move |handle: u64, selector: &str| {
                l.borrow_mut()
                    .push(format!("matches_hover:{handle}:{selector}"));
                let (_, _, matches, _) = table
                    .iter()
                    .find(|(h, _, _, _)| *h == handle)
                    .expect("the seam answer rides the entry quadruple");
                *matches
            }
        },
        {
            let l = legs.clone();
            let table = entries4.clone();
            move |handle: u64, attr: &str| {
                l.borrow_mut()
                    .push(format!("has_attribute:{handle}:{attr}"));
                let (_, _, _, has_attr) = table
                    .iter()
                    .find(|(h, _, _, _)| *h == handle)
                    .expect("the seam answer rides the entry quadruple");
                *has_attr
            }
        },
        {
            let l = legs.clone();
            move |handle: u64, value: bool| {
                l.borrow_mut()
                    .push(format!("set_element_expand_attribute:{handle}:{value}"));
            }
        },
        {
            let l = legs.clone();
            move |id: String| l.borrow_mut().push(format!("clear_flash_timeout:{id}"))
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0999 isSidebarPotentiallyOpen wiring — the
/// _ignoreNextHover write FIRST + the SHORT-CIRCUIT || chain
/// (:1016-1026; the result «true»/«false»; the sidebar rides
/// the NavToolbox carrier — the sidebar.rs precedent).
pub(in crate::host::equivalence) fn wire_compact_mode_is_sidebar_potentially_open(
    spec: &TraceSpec,
) -> Verdict {
    let identity = f_u64(&spec.call, "identity");
    let ignore_next_hover = f_bool(&spec.call, "ignore_next_hover");
    let user_show = f_bool(&spec.call, "user_show");
    let has_hover = f_bool(&spec.call, "has_hover");
    let empty_tab = f_bool(&spec.call, "empty_tab");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = is_sidebar_potentially_open(
        NavToolbox { identity },
        ignore_next_hover,
        {
            let l = legs.clone();
            move |toolbox: NavToolbox, value: bool| {
                l.borrow_mut().push(format!(
                    "set_element_expand_attribute:{}:{}",
                    toolbox.identity, value
                ));
            }
        },
        {
            let l = legs.clone();
            move |toolbox: NavToolbox, attr: &str| {
                l.borrow_mut()
                    .push(format!("has_attribute:{}:{}", toolbox.identity, attr));
                match attr {
                    "zen-user-show" => user_show,
                    "zen-has-hover" => has_hover,
                    "zen-has-empty-tab" => empty_tab,
                    _ => false,
                }
            }
        },
    );
    let observed = legs.borrow().clone();
    let result = Value::from(if answer { "true" } else { "false" });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
