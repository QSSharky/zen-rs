// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The UI-MANAGER family wirings — slices 1-2 of the
//! ZenUIManager family (slice 1, the spring cluster:
//! `ZenUIManager.mjs` :201-222 /
//! :213-217 / :234-237 / :249-290; the Rust ports live in
//! `common/spring_ops.rs`). The FOUR wire-ports:
//! springProgress (the PURE unit-spring sampler — the FULL
//! sample shape {progress, duration} rides the result; every
//! f64 element rides the json_f64 integral-lexeme
//! normalization — the forced last sample 1 and progress[0] 0
//! serialize as INTEGERS), springVisualDuration (the
//! spring_progress seam — the leg carries the (1000, resolved
//! bounce) pair; the result is the ratio division duration /
//! (sample.duration / 1000)), map (the PURE lerp
//! `from + (to - from) * p` + the clamp branch — the
//! per-property `opacity` flag rides the call as the resolved
//! bool) and animateSpring (the elementAnimate seam — the
//! leg records the params tuple {settle, delay, fill, linear}
//! FIRST, then the sampled map per property, SORTED keys
//! (the deterministic serialization choice — the port's
//! HashMap is last-wins faithful per its doc; the values
//! ride the Rust Display lexical form); the element carrier
//! AnimatedElement is the OPAQUE unit — the forward is
//! witnessed by the seam call, not by value comparison (the
//! port doc records the limitation); the result null — the
//! JS promise rides host-side).
//!
//! The family holds TWENTY DONE ports in SIX Rust files
//! (spring_ops.rs 4 — slice 1; toast_delegates.rs 2;
//! tabs_toolbar.rs 1; popup_tracking.rs 2; urlbar_delegates.rs
//! 10 — slice 2; ui_text.rs 1) — slice 3 (the toast +
//! popup-tracking + toolbar + text remainder) follows; the
//! family closes at 20/20.
//!
//! Slice 2 (INTEGRATION-144) — the urlbar cluster (TEN
//! ports; the Rust ports live in `common/urlbar_delegates.rs`;
//! the JS units are the THIN delegations over the `#urlbar`
//! host state — `ZenUIManager.mjs` :576-578 / :618-644 /
//! :653-655 / :694-696): handleNewTab (Q0808 — the rest-args
//! forwarder; the carrier NewTabArgs is OPAQUE — the call
//! count IS the pin, the probe H1 degenerate-reference
//! lesson), matchesCloseToken (Q0811 — the TWO opaque
//! carriers ride as unit markers; the boolean answer rides
//! the result VERBATIM), _isOwner (Q0812 — the leading
//! underscore DROPPED by the port; the u32 closeSeq forwards
//! VERBATIM — the boundaries 0 and u32::MAX ride the cells —
//! probe I2), revertUrlbar (Q0813 — the leg carries the JS
//! TARGET name `revert` — the delegation calls
//! `this.#urlbar.revert()`, :627), onUrlbarOpen (Q0814) and
//! onUrlbarClose (Q0815 — the zero-argument dispatches; the
//! result null — the JS undefined), enableCommandsMode
//! (Q0816 — the opaque event carrier; the result null),
//! getOpenUILinkWhere (Q0817 — the url and the
//! openUILinkWhere ride the leg VERBATIM — the paren form of
//! the witness tag; the browser carrier is OPAQUE; the
//! answer string verbatim), generateUuidv4 (Q0819 — the
//! TWO-HOP Services.uuid chain: the leg order generateUUID
//! FIRST, toString SECOND — probe G1; the handle u64 marker
//! forwards EXACTLY — probe G2; the uuid string is HOST
//! behaviour — the port NEVER fabricates it, probe G3 — the
//! answer rides the result), and update (Q0823 — the
//! bookmark-collapse listener closure; the attribute literal
//! «zen-has-bookmarks» is PORT-OWNED VERBATIM — dashes NOT
//! underscores, probe U1; the visible bool forwards both
//! polarities — probe U2; the result null — probe U3; the
//! port is NOT re-exported at the common level — the
//! about-module collision, B167/B171 — the wire reaches it
//! via the FULL module path). Every leg tag follows the
//! witness convention (the binary log tags:
//! `urlbar:target(args)` / `uuid:hop(...)` /
//! `doc:toggleAttribute(attr,visible)`).
//!
//! Slice 1's f64 class (B091 — RECORDED, NOT fixed): the
//! spring math is transcendental (exp/log/cos/sin); the trace
//! generator replicates the JS semantics on python (the
//! double pin) mirroring the port's IEEE choices (`x * x` for
//! `** 2`, the ordered clamp); the harness run is the final
//! arbiter — a ULP delta would be RECORDED as a host
//! divergence and the expected pinned to the RUST value (the
//! B091 discipline — the witness tests pin the Rust values
//! too). The branch discontinuity at zeta = 1 (the probe P8
//! jump of over 2× — bounce 0 vs 4e-10) is NOT traced (the
//! 4e-10 bounce would ride a leg whose Display form the python
//! mirror cannot reproduce exactly — the witness bin pins
//! that quirk).

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::common::spring_ops::{
    animate_spring, map, spring_progress, spring_visual_duration, AnimatedElement,
    SpringProgressSample,
};
use crate::zen::common::urlbar_delegates::{
    enable_commands_mode, generate_uuidv4, get_open_uilink_where, handle_new_tab, is_owner,
    matches_close_token, on_urlbar_close, on_urlbar_open, revert_urlbar, update, CloseToken,
    CommandsModeEvent, MozBrowser, NewTabArgs, UrlbarClosedEvent,
};
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

/// The Q0792 springProgress wiring — the PURE unit-spring
/// sampler (:249-290): the FULL sample {progress, duration}
/// rides the result (the json_f64 normalization per element —
/// the forced last sample and progress[0] are INTEGERS); the
/// damping clamp + the zeta=1 branch discontinuity + the 60-
/// iteration bisection + the 120Hz floor all ride the port
/// (the QUIRKS class — the port doc records them); the
/// result is the sample object.
pub(in crate::host::equivalence) fn wire_ui_manager_spring_progress(spec: &TraceSpec) -> Verdict {
    let duration: f64 = serde_json::from_value(spec.call["duration"].clone())
        .expect("the spring_progress trace carries the duration");
    let bounce: f64 = serde_json::from_value(spec.call["bounce"].clone())
        .expect("the spring_progress trace carries the bounce");
    let full = spring_progress(duration, bounce);
    let actual = serde_json::json!({
        "progress": full.progress.iter().map(|v| json_f64(*v)).collect::<Vec<Value>>(),
        "duration": json_f64(full.duration),
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0791 springVisualDuration wiring — the visual-duration
/// ratio (:234-237): the spring_progress seam leg carries the
/// (1000, resolved-bounce) pair (the JS default bounce = 0 —
/// the None rides the port-side unwrap_or); the result is
/// duration / (sample.duration / 1000) — the single division
/// (IEEE-exact — the generator's python mirror is
/// bit-identical).
pub(in crate::host::equivalence) fn wire_ui_manager_spring_visual_duration(
    spec: &TraceSpec,
) -> Verdict {
    let duration: f64 = serde_json::from_value(spec.call["duration"].clone())
        .expect("the spring_visual_duration trace carries the duration");
    let bounce: Option<f64> = serde_json::from_value(spec.call["bounce"].clone())
        .expect("the spring_visual_duration trace carries the bounce");
    let answer: f64 = serde_json::from_value(spec.call["spring_progress_answer"].clone())
        .expect("the spring_visual_duration trace carries the sample answer");
    let legs = RefCell::new(Vec::<String>::new());
    let result = spring_visual_duration(duration, bounce, |d, b| {
        legs.borrow_mut()
            .push(format!("spring_progress:{}:{}", d, b));
        SpringProgressSample { duration: answer }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0790 map wiring — the PURE progress-sample lerp
/// (:213-217 — the arrow NESTED inside animateSpring, lifted
/// as the free function): value = from + (to - from) * p
/// (VERBATIM) -> the clamp branch (the flag `property ===
/// "opacity"` resolved host-side; the clamp bounds 0/1 are
/// VERBATIM — they do NOT scale with from/to — RECORDED).
/// The arithmetic is IEEE-exact (the python mirror is
/// bit-identical).
pub(in crate::host::equivalence) fn wire_ui_manager_map(spec: &TraceSpec) -> Verdict {
    let p: f64 = serde_json::from_value(spec.call["p"].clone())
        .expect("the map trace carries the progress sample");
    let from: f64 = serde_json::from_value(spec.call["from"].clone())
        .expect("the map trace carries the from value");
    let to: f64 = serde_json::from_value(spec.call["to"].clone())
        .expect("the map trace carries the to value");
    let clamp: bool = serde_json::from_value(spec.call["clamp"].clone())
        .expect("the map trace carries the clamp flag");
    let result = map(p, from, to, clamp);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(result)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0789 animateSpring wiring — the spring animation
/// sampler (:201-222): the INTERNAL delegation to the DONE
/// spring_progress port (the settle leg rides the elementAnimate
/// seam call); the keyframes pairs ride the call as
/// [property, [from, to]] lists (the host-extracted shape —
/// the JS object maps to the port's HashMap last-wins
/// faithful); the clamp flag per property (`opacity` —
/// VERBATIM); the elementAnimate seam (Q0788 NOT_STARTED —
/// the closure-injection precedent) records the params tuple
/// FIRST ({settle, delay, fill, easing "linear" — the easing
/// literal VERBATIM, fixed by the call site}) then the
/// sampled map per property, SORTED keys (the deterministic
/// serialization — the HashMap iteration order is NOT
/// observable); the AnimatedElement carrier is the OPAQUE
/// unit (no identity rides the leg — the port doc records
/// the limitation); the result null (the JS promise rides
/// host-side — the B366 settle precedent).
pub(in crate::host::equivalence) fn wire_ui_manager_animate_spring(spec: &TraceSpec) -> Verdict {
    let keyframes: Vec<(String, (f64, f64))> =
        serde_json::from_value(spec.call["keyframes"].clone())
            .expect("the animate_spring trace carries the keyframes");
    let duration: f64 = serde_json::from_value(spec.call["duration"].clone())
        .expect("the animate_spring trace carries the duration");
    let bounce: f64 = serde_json::from_value(spec.call["bounce"].clone())
        .expect("the animate_spring trace carries the bounce");
    let delay: f64 = serde_json::from_value(spec.call["delay"].clone())
        .expect("the animate_spring trace carries the delay");
    let fill: String = serde_json::from_value(spec.call["fill"].clone())
        .expect("the animate_spring trace carries the fill");
    let legs = RefCell::new(Vec::<String>::new());
    animate_spring(
        AnimatedElement,
        &keyframes,
        duration,
        bounce,
        delay,
        &fill,
        |_element, sampled, params| {
            let mut keys: Vec<&String> = sampled.keys().collect();
            keys.sort();
            let mut parts = vec![format!(
                "element_animate:{}:{}:{}:{}",
                params.duration, params.delay, params.fill, params.easing
            )];
            for key in keys {
                let values = sampled[key]
                    .iter()
                    .map(|value| value.to_string())
                    .collect::<Vec<String>>()
                    .join(",");
                parts.push(format!("{key}:{values}"));
            }
            legs.borrow_mut().push(parts.join(":"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ------------------------------------------------------------- slice 2
// The urlbar cluster — the TEN thin delegations over the
// `#urlbar` host state (the carriers are the OPAQUE unit
// markers; the legs follow the witness tag convention —
// `urlbar:target(args)` / `uuid:hop(...)` /
// `doc:toggleAttribute(attr,visible)`; the answers ride the
// result VERBATIM — the host-injected values).

/// The Q0808 handleNewTab wiring — the rest-args forwarder
/// (:576-578): the carrier NewTabArgs is OPAQUE (the rest-args
/// shape is not modelled — the probe H1 degenerate-reference
/// lesson: the call count IS the pin); the boolean answer
/// passes back VERBATIM both polarities (probe H2 — the
/// delegation never coerces); ONE hop per call (probe H4);
/// the leg records the single dispatch (the witness tag
/// `urlbar:handleNewTab`).
pub(in crate::host::equivalence) fn wire_ui_manager_handle_new_tab(spec: &TraceSpec) -> Verdict {
    let answer: bool = serde_json::from_value(spec.call["answer"].clone())
        .expect("the handle_new_tab trace carries the answer");
    let legs = RefCell::new(Vec::<String>::new());
    let result = handle_new_tab(&NewTabArgs, |_| {
        legs.borrow_mut().push("urlbar:handleNewTab".to_string());
        answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0811 matchesCloseToken wiring — the two-carrier
/// delegation (:618-620): the closeToken and event carriers
/// are OPAQUE (no members observed at this position — unit
/// markers only); the leg records the single dispatch (the
/// witness tag `urlbar:matchesCloseToken`); the boolean
/// answer passes back VERBATIM both polarities.
pub(in crate::host::equivalence) fn wire_ui_manager_matches_close_token(
    spec: &TraceSpec,
) -> Verdict {
    let answer: bool = serde_json::from_value(spec.call["answer"].clone())
        .expect("the matches_close_token trace carries the answer");
    let legs = RefCell::new(Vec::<String>::new());
    let result = matches_close_token(&CloseToken, &UrlbarClosedEvent, |_, _| {
        legs.borrow_mut()
            .push("urlbar:matchesCloseToken".to_string());
        answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0812 _isOwner wiring — the ownership delegation
/// (:622-624 — the leading underscore DROPPED by the port;
/// the target method is `isOwner`): the u32 closeSeq
/// forwards VERBATIM — no coercion, boundary values 0 and
/// u32::MAX included (probe I2); the answer passes back
/// VERBATIM both polarities (probe I2); ONE hop per call,
/// nothing cached (probe I3); the leg tag carries the seq
/// (the witness form `urlbar:isOwner(seq)`).
pub(in crate::host::equivalence) fn wire_ui_manager_is_owner(spec: &TraceSpec) -> Verdict {
    let close_seq: u32 = serde_json::from_value(spec.call["close_seq"].clone())
        .expect("the is_owner trace carries the close_seq");
    let answer: bool = serde_json::from_value(spec.call["answer"].clone())
        .expect("the is_owner trace carries the answer");
    let legs = RefCell::new(Vec::<String>::new());
    let result = is_owner(close_seq, |seq| {
        legs.borrow_mut().push(format!("urlbar:isOwner({seq})"));
        answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0813 revertUrlbar wiring — the zero-argument
/// delegation (:626-628): the JS target method is `revert`
/// (NOT `revertUrlbar` — the leg carries the TARGET name,
/// `this.#urlbar.revert()`, :627); the result null — the JS
/// undefined (no `return`, probe U3 form).
pub(in crate::host::equivalence) fn wire_ui_manager_revert_urlbar(spec: &TraceSpec) -> Verdict {
    let legs = RefCell::new(Vec::<String>::new());
    revert_urlbar(|| {
        legs.borrow_mut().push("urlbar:revert".to_string());
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0814 onUrlbarOpen wiring — the zero-argument
/// delegation (:630-632 — the target name rides the leg
/// verbatim, :631); the result null — the JS undefined. The
/// controller's own `#openedOnTab` WeakRef write
/// (ZenUrlbarController.mjs:305) is a separate position, not
/// modelled here.
pub(in crate::host::equivalence) fn wire_ui_manager_on_urlbar_open(spec: &TraceSpec) -> Verdict {
    let legs = RefCell::new(Vec::<String>::new());
    on_urlbar_open(|| {
        legs.borrow_mut().push("urlbar:onUrlbarOpen".to_string());
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0815 onUrlbarClose wiring — the zero-argument
/// delegation (:634-636 — the target name rides the leg
/// verbatim, :635); the result null — the JS undefined. The
/// controller's own proxystate read (ZenUrlbarController.
/// mjs:314) is a separate position, not modelled here.
pub(in crate::host::equivalence) fn wire_ui_manager_on_urlbar_close(spec: &TraceSpec) -> Verdict {
    let legs = RefCell::new(Vec::<String>::new());
    on_urlbar_close(|| {
        legs.borrow_mut().push("urlbar:onUrlbarClose".to_string());
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0816 enableCommandsMode wiring — the event forwarder
/// (:638-640): the event carrier is OPAQUE (no members
/// observed at this position — the controller's
/// `event.preventDefault()` first statement
/// (ZenUrlbarController.mjs:353) is a separate position);
/// the leg records the single dispatch (the witness tag
/// `urlbar:enableCommandsMode` — the carrier carries NO
/// observable value); the result null — the JS undefined.
pub(in crate::host::equivalence) fn wire_ui_manager_enable_commands_mode(
    spec: &TraceSpec,
) -> Verdict {
    let legs = RefCell::new(Vec::<String>::new());
    enable_commands_mode(&CommandsModeEvent, |_| {
        legs.borrow_mut()
            .push("urlbar:enableCommandsMode".to_string());
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0817 getOpenUILinkWhere wiring — the three-argument
/// delegation (:642-644): the url and the openUILinkWhere
/// ride the leg VERBATIM (the paren form of the witness tag
/// — the fixture values carry NO parens and NO commas, so
/// the leg stays unambiguous); the browser carrier is OPAQUE
/// (members not observed at this position); the answer
/// string passes back VERBATIM (the delegation never
/// inspects — the inert payloads are plain data, the
/// controller's own parsing ZenUrlbarController.mjs:420-435
/// is a separate position).
pub(in crate::host::equivalence) fn wire_ui_manager_get_open_uilink_where(
    spec: &TraceSpec,
) -> Verdict {
    let url: String = serde_json::from_value(spec.call["url"].clone())
        .expect("the get_open_uilink_where trace carries the url");
    let open_uilink_where: String = serde_json::from_value(spec.call["open_uilink_where"].clone())
        .expect("the get_open_uilink_where trace carries the open_uilink_where");
    let answer: String = serde_json::from_value(spec.call["answer"].clone())
        .expect("the get_open_uilink_where trace carries the answer");
    let legs = RefCell::new(Vec::<String>::new());
    let result = get_open_uilink_where(&url, &MozBrowser, &open_uilink_where, |u, _browser, w| {
        legs.borrow_mut()
            .push(format!("urlbar:getOpenUILinkWhere({u},{w})"));
        answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0819 generateUuidv4 wiring — the TWO-HOP
/// Services.uuid chain (:653-655): hop 1 `generateUUID()`
/// yields the NSUUID handle (the opaque u64 marker — the
/// uuid string format is HOST behaviour, NOT modelled); hop
/// 2 `.toString()` renders it. The leg order pins hop 1
/// BEFORE hop 2 (probe G1); the handle forwards EXACTLY —
/// toString receives the hop-1 handle, no second generation
/// (probe G2); the answer string passes back AS-IS — the
/// port NEVER fabricates its own uuid text (probe G3 — the
/// canonical literal AND the empty string ride the cells);
/// ZERO input surface (probe G4 — the seams are called with
/// NOTHING caller-controlled; the handle and the answer are
/// injected host state).
pub(in crate::host::equivalence) fn wire_ui_manager_generate_uuidv4(spec: &TraceSpec) -> Verdict {
    let handle: u64 = serde_json::from_value(spec.call["handle"].clone())
        .expect("the generate_uuidv4 trace carries the handle");
    let answer: String = serde_json::from_value(spec.call["answer"].clone())
        .expect("the generate_uuidv4 trace carries the answer");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = generate_uuidv4(
        {
            let l = Rc::clone(&legs);
            move || {
                l.borrow_mut().push("uuid:generateUUID()".to_string());
                handle
            }
        },
        {
            let l = Rc::clone(&legs);
            move |h| {
                l.borrow_mut().push(format!("uuid:toString({h})"));
                answer
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0823 update wiring — the bookmark-collapse listener
/// closure (:694-696): the attribute literal
/// «zen-has-bookmarks» is PORT-OWNED VERBATIM (dashes NOT
/// underscores — probe U1; the leg records the literal AS
/// RECEIVED from the port, so the pin rides the trace); the
/// visible bool forwards VERBATIM both polarities (probe U2
/// — the closure never coerces, never negates); ONE hop, NO
/// return — the JS undefined rides the null result (probe
/// U3); the seam kind is pinned — toggleAttribute ONLY,
/// never a getter/setter-shaped hop (probe U4). The port is
/// NOT re-exported at the common level (the about-module
/// collision, B167/B171) — the wire reaches it via the FULL
/// module path, exactly as the witness binary uses.
pub(in crate::host::equivalence) fn wire_ui_manager_update(spec: &TraceSpec) -> Verdict {
    let visible: bool = serde_json::from_value(spec.call["visible"].clone())
        .expect("the update trace carries the visible flag");
    let legs = RefCell::new(Vec::<String>::new());
    update(visible, |attr, v| {
        legs.borrow_mut()
            .push(format!("doc:toggleAttribute({attr},{v})"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
